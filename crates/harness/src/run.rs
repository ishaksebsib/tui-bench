//! Launches an entry once and measures one workload.

use std::path::Path;
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use shared::{App, KEY_QUIT, KEY_STEP, Screen, dashboard};

use crate::pty::Pty;
use crate::sys;
use crate::terminal::Terminal;

/// A frozen entry fails after this long instead of hanging the benchmark.
const TIMEOUT: Duration = Duration::from_secs(10);
/// Lets startup work finish, such as repaints after terminal replies, before measuring updates.
const SETTLE: Duration = Duration::from_millis(500);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Workload {
    Startup,
    Idle,
    Sparse,
}

impl Workload {
    pub const ALL: [Workload; 3] = [Workload::Startup, Workload::Idle, Workload::Sparse];

    pub const fn name(self) -> &'static str {
        match self {
            Workload::Startup => "startup",
            Workload::Idle => "idle",
            Workload::Sparse => "sparse",
        }
    }

    const fn app(self) -> App {
        match self {
            Workload::Startup | Workload::Idle | Workload::Sparse => App::Dashboard,
        }
    }
}

/// How long and how often to measure. See SPEC.md section 9.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Pace {
    pub warmup: u32,
    pub measured: u32,
    pub interval_ms: u64,
    pub idle_wait_ms: u64,
    pub idle_ms: u64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Sample {
    /// Why the run is invalid. Failed runs are kept and reported.
    pub error: Option<String>,
    pub first_frame_ms: Option<f64>,
    pub input_ready_ms: Option<f64>,
    pub peak_rss_mb: Option<f64>,
    /// CPU time from launch to exit.
    pub cpu_total_ms: Option<f64>,
    /// One value per measured update, in order.
    pub latency_ms: Vec<f64>,
    pub cpu_per_update_us: Option<f64>,
    /// Steadier than time, because it does not depend on the clock speed. macOS only.
    pub instructions_per_update_k: Option<f64>,
    /// Average clock speed while the process ran. Explains differences in time. macOS only.
    pub clock_ghz: Option<f64>,
    pub bytes_per_update: Option<f64>,
    pub idle_cpu_ms: Option<f64>,
    pub idle_bytes: Option<f64>,
}

/// Runs the workload once. Never panics or hangs because of the entry.
pub fn measure(program: &Path, workload: Workload, (cols, rows): (u16, u16), pace: &Pace) -> Sample {
    let mut sample = Sample::default();
    let mut session = match Session::start(program, workload.app(), cols, rows) {
        Ok(session) => session,
        Err(error) => return Sample { error: Some(format!("could not start: {error}")), ..sample },
    };
    let result = session.workload(workload, pace, &mut sample).and_then(|()| session.quit(&mut sample));
    sample.error = result.err();
    sample
}

struct Session {
    pty: Pty,
    terminal: Terminal,
    cols: u16,
    rows: u16,
    bytes: u64,
    exited: bool,
}

/// The entry did something wrong; the text says what.
type Outcome<T> = Result<T, String>;

impl Session {
    fn start(program: &Path, app: App, cols: u16, rows: u16) -> std::io::Result<Session> {
        let pty = Pty::spawn(program, &[app.name()], cols, rows)?;
        Ok(Session { pty, terminal: Terminal::new(cols, rows), cols, rows, bytes: 0, exited: false })
    }

    fn expected(&self, count: u64) -> Screen {
        dashboard::expected(self.cols, self.rows, count)
    }

    fn workload(&mut self, workload: Workload, pace: &Pace, sample: &mut Sample) -> Outcome<()> {
        let first = self.wait_for(&self.expected(0), "first screen")?;
        sample.first_frame_ms = Some(ms(first - self.pty.spawned));
        if self.terminal.cursor_visible() {
            return Err("the cursor is visible".into());
        }
        match workload {
            Workload::Startup => {
                self.press(KEY_STEP)?;
                let ready = self.wait_for(&self.expected(1), "screen after one key")?;
                sample.input_ready_ms = Some(ms(ready - self.pty.spawned));
            }
            Workload::Idle => {
                self.pump_until(Instant::now() + Duration::from_millis(pace.idle_wait_ms))?;
                let (before, bytes) = (self.usage()?, self.bytes);
                self.pump_until(Instant::now() + Duration::from_millis(pace.idle_ms))?;
                sample.idle_cpu_ms = Some(ms(self.usage()?.cpu - before.cpu));
                sample.idle_bytes = Some((self.bytes - bytes) as f64);
                self.still_shows(0)?;
            }
            Workload::Sparse => self.paced(pace, sample)?,
        }
        Ok(())
    }

    /// One key per interval, whether or not the entry keeps up. Every step must appear on screen.
    fn paced(&mut self, pace: &Pace, sample: &mut Sample) -> Outcome<()> {
        self.pump_until(Instant::now() + SETTLE)?;
        self.still_shows(0)?;
        let interval = Duration::from_millis(pace.interval_ms);
        let begin = Instant::now();
        let (mut before, mut bytes) = (self.usage()?, self.bytes);
        for step in 0..pace.warmup + pace.measured {
            if step == pace.warmup {
                (before, bytes) = (self.usage()?, self.bytes);
            }
            let expected = self.expected(u64::from(step) + 1);
            let pressed = self.press(KEY_STEP)?;
            let due = begin + interval * (step + 1);
            let shown = self.pump(due, Some(&expected))?.ok_or_else(|| {
                let difference = self.terminal.first_difference(&expected).unwrap_or_default();
                format!("step {} not on screen within {interval:?}: {difference}", step + 1)
            })?;
            if step >= pace.warmup {
                sample.latency_ms.push(ms(shown - pressed));
            }
            // Later output still belongs to this step.
            self.pump_until(due)?;
        }
        let updates = f64::from(pace.measured);
        let after = self.usage()?;
        let cpu = (after.cpu - before.cpu).as_secs_f64();
        sample.cpu_per_update_us = Some(cpu * 1e6 / updates);
        if let (Some(before), Some(after)) = (before.counters, after.counters) {
            sample.instructions_per_update_k = Some((after.0 - before.0) as f64 / 1e3 / updates);
            sample.clock_ghz = Some((after.1 - before.1) as f64 / cpu / 1e9);
        }
        sample.bytes_per_update = Some((self.bytes - bytes) as f64 / updates);
        self.still_shows(u64::from(pace.warmup + pace.measured))
    }

    fn quit(&mut self, sample: &mut Sample) -> Outcome<()> {
        self.press(KEY_QUIT)?;
        let deadline = Instant::now() + TIMEOUT;
        // Keep reading: an entry that restores the terminal needs someone to take its output.
        while self.pump_step(deadline, None)?.is_continue() {}
        let exit = loop {
            match sys::try_wait(self.pty.pid).map_err(|error| error.to_string())? {
                Some(exit) => break exit,
                None if Instant::now() > deadline => return Err("did not exit after the quit key".into()),
                None => std::thread::sleep(Duration::from_millis(1)),
            }
        };
        self.exited = true;
        sample.peak_rss_mb = Some(exit.peak_rss as f64 / 1e6);
        sample.cpu_total_ms = Some(ms(exit.cpu));
        if exit.code != Some(0) {
            return Err(format!("exit code {:?}", exit.code));
        }
        if self.terminal.in_alternate_screen() || !self.terminal.cursor_visible() {
            return Err("did not restore the terminal".into());
        }
        Ok(())
    }

    fn press(&mut self, key: char) -> Outcome<Instant> {
        self.pty.write(key.to_string().as_bytes()).map_err(|error| format!("could not send a key: {error}"))
    }

    fn usage(&self) -> Outcome<sys::Usage> {
        sys::usage(self.pty.pid).map_err(|error| format!("could not read CPU time: {error}"))
    }

    fn still_shows(&self, count: u64) -> Outcome<()> {
        self.terminal.first_difference(&self.expected(count)).map_or(Ok(()), Err)
    }

    /// When the expected screen was complete, or an error after [`TIMEOUT`].
    fn wait_for(&mut self, expected: &Screen, what: &str) -> Outcome<Instant> {
        self.pump(Instant::now() + TIMEOUT, Some(expected))?.ok_or_else(|| {
            let difference = self.terminal.first_difference(expected).unwrap_or_default();
            format!("{what} did not appear: {difference}")
        })
    }

    fn pump_until(&mut self, deadline: Instant) -> Outcome<()> {
        self.pump(deadline, None).map(drop)
    }

    /// Handles output until the deadline. With an expected screen, stops as soon as it is
    /// complete and returns when its last byte was read.
    fn pump(&mut self, deadline: Instant, expected: Option<&Screen>) -> Outcome<Option<Instant>> {
        loop {
            match self.pump_step(deadline, expected)? {
                Step::Continue => {}
                Step::Shown(at) => return Ok(Some(at)),
                Step::Deadline => return Ok(None),
                Step::Closed => return Err("exited early".into()),
            }
        }
    }

    fn pump_step(&mut self, deadline: Instant, expected: Option<&Screen>) -> Outcome<Step> {
        let chunk = match self.pty.output.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(chunk) => chunk,
            Err(RecvTimeoutError::Timeout) => return Ok(Step::Deadline),
            Err(RecvTimeoutError::Disconnected) => return Ok(Step::Closed),
        };
        self.bytes += chunk.bytes.len() as u64;
        let replies = self.terminal.feed(&chunk.bytes);
        if !replies.is_empty() {
            self.pty.write(&replies).map_err(|error| format!("could not answer a query: {error}"))?;
        }
        Ok(match expected {
            Some(expected) if self.terminal.shows(expected) => Step::Shown(chunk.at),
            _ => Step::Continue,
        })
    }
}

enum Step {
    Continue,
    Shown(Instant),
    Deadline,
    Closed,
}

impl Step {
    fn is_continue(&self) -> bool {
        matches!(self, Step::Continue)
    }
}

/// Never leaves a process behind.
impl Drop for Session {
    fn drop(&mut self) {
        if !self.exited {
            sys::kill(self.pty.pid);
            while let Ok(None) = sys::try_wait(self.pty.pid) {
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    }
}

fn ms(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1e3
}
