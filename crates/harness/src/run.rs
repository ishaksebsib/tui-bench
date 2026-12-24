//! Launches an entry once and measures one workload.

use std::path::Path;
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use shared::{App, Screen, chat};

use crate::pty::Pty;
use crate::sys::{self, Usage};
use crate::terminal::Terminal;
use crate::workload::{Kind, Workload, expected, key};

/// A frozen entry fails after this long instead of hanging the benchmark.
const TIMEOUT: Duration = Duration::from_secs(10);
/// Lets startup work finish, such as repaints after terminal replies, before measuring updates.
const SETTLE: Duration = Duration::from_millis(500);
const CTRL_Q: &[u8] = b"\x11";

/// How long and how often to measure. See SPEC.md section 9.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Pace {
    pub warmup: usize,
    pub measured: usize,
    pub interval_ms: u64,
    pub idle_wait_ms: u64,
    pub idle_ms: u64,
    pub burst: usize,
    pub resize_warmup: usize,
    pub resize_measured: usize,
    pub resize_interval_ms: u64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Sample {
    /// Why the run is invalid. Failed runs are kept and reported.
    pub error: Option<String>,
    pub first_frame_ms: Option<f64>,
    pub input_ready_ms: Option<f64>,
    /// Peak resident memory, which can include pages shared with other programs.
    pub peak_rss_mb: Option<f64>,
    /// Peak of the memory that belongs to this process alone. macOS only.
    pub peak_footprint_mb: Option<f64>,
    /// CPU time from launch to exit.
    pub cpu_total_ms: Option<f64>,
    /// One value per measured update, in order. Late updates are included.
    pub latency_ms: Vec<f64>,
    /// Updates that were not on screen when the next one was due.
    pub late: usize,
    /// From the first key of a burst until the final screen.
    pub burst_ms: Option<f64>,
    pub cpu_per_update_us: Option<f64>,
    pub bytes_per_update: Option<f64>,
    /// Steadier than time, because it does not depend on the clock speed. macOS only.
    pub instructions_per_update_k: Option<f64>,
    /// Average clock speed while the process ran. Explains differences in time. macOS only.
    pub clock_ghz: Option<f64>,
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
    let result = session.workload(workload.kind(), pace, &mut sample).and_then(|()| session.quit(&mut sample));
    sample.error = result.err();
    sample
}

struct Session {
    pty: Pty,
    terminal: Terminal,
    app: App,
    cols: u16,
    rows: u16,
    bytes: u64,
    exited: bool,
}

/// The entry did something wrong; the text says what.
type Outcome<T> = Result<T, String>;

/// What must be on screen, and where the cursor is, if visible.
struct Target<'a> {
    screen: &'a Screen,
    cursor: Option<(u16, u16)>,
}

impl<'a> Target<'a> {
    fn new(screen: &'a Screen, cursor: Option<(u16, u16)>) -> Target<'a> {
        Target { screen, cursor }
    }

    fn difference(&self, terminal: &Terminal) -> Option<String> {
        terminal.first_difference(self.screen).or_else(|| {
            let cursor = terminal.cursor();
            (cursor != self.cursor).then(|| format!("cursor: expected {:?}, got {cursor:?}", self.cursor))
        })
    }
}

/// Counters at the start of a measured stretch.
struct Before {
    usage: Usage,
    bytes: u64,
}

impl Session {
    fn start(program: &Path, app: App, cols: u16, rows: u16) -> std::io::Result<Session> {
        let pty = Pty::spawn(program, &app.args(), cols, rows)?;
        Ok(Session { pty, terminal: Terminal::new(cols, rows), app, cols, rows, bytes: 0, exited: false })
    }

    fn workload(&mut self, kind: Kind, pace: &Pace, sample: &mut Sample) -> Outcome<()> {
        if kind == Kind::Resize {
            return self.resize(pace, sample);
        }
        self.first_frame(&self.expected(0), None, sample)?;
        match kind {
            Kind::Startup => {
                let screen = self.expected(1);
                self.press(1)?;
                let ready = self.wait_for(&Target::new(&screen, None))?;
                sample.input_ready_ms = Some(ms(ready - self.pty.spawned));
                Ok(())
            }
            Kind::Idle => {
                self.pump_until(Instant::now() + Duration::from_millis(pace.idle_wait_ms))?;
                let before = self.before()?;
                self.pump_until(Instant::now() + Duration::from_millis(pace.idle_ms))?;
                sample.idle_cpu_ms = Some(ms(self.usage()?.cpu - before.usage.cpu));
                sample.idle_bytes = Some((self.bytes - before.bytes) as f64);
                self.still_shows(&Target::new(&self.expected(0), None))
            }
            Kind::Burst => self.burst(pace, sample),
            _ => self.paced(pace, sample),
        }
    }

    fn first_frame(&mut self, screen: &Screen, cursor: Option<(u16, u16)>, sample: &mut Sample) -> Outcome<()> {
        let first = self.wait_for(&Target::new(screen, cursor)).map_err(|error| format!("first screen: {error}"))?;
        sample.first_frame_ms = Some(ms(first - self.pty.spawned));
        Ok(())
    }

    /// One key per interval. The next key waits when a screen is late, so every step appears and
    /// slow steps are measured instead of lost.
    fn paced(&mut self, pace: &Pace, sample: &mut Sample) -> Outcome<()> {
        self.pump_until(Instant::now() + SETTLE)?;
        let interval = Duration::from_millis(pace.interval_ms);
        let mut before = self.before()?;
        for step in 1..=pace.warmup + pace.measured {
            if step == pace.warmup + 1 {
                before = self.before()?;
            }
            let screen = self.expected(step);
            let pressed = self.press(step)?;
            let shown = self
                .wait_for(&Target::new(&screen, None))
                .map_err(|error| format!("step {step} not on screen: {error}"))?;
            sample.record(shown - pressed, interval, step > pace.warmup);
            // Later output still belongs to this step.
            self.pump_until(pressed + interval)?;
        }
        self.finish(before, pace.measured, sample)?;
        self.still_shows(&Target::new(&self.expected(pace.warmup + pace.measured), None))
    }

    fn burst(&mut self, pace: &Pace, sample: &mut Sample) -> Outcome<()> {
        self.pump_until(Instant::now() + SETTLE)?;
        let screen = self.expected(pace.burst);
        let keys: String = (1..=pace.burst).map(|step| key(self.app, step, self.rows)).collect();
        let before = self.before()?;
        let pressed = self.write(keys.as_bytes())?;
        let shown = self.wait_for(&Target::new(&screen, None))?;
        sample.burst_ms = Some(ms(shown - pressed));
        self.pump_until(Instant::now() + SETTLE)?;
        self.finish(before, pace.burst, sample)?;
        self.still_shows(&Target::new(&screen, None))
    }

    /// W8: from the size change until the conversation is wrapped again.
    fn resize(&mut self, pace: &Pace, sample: &mut Sample) -> Outcome<()> {
        let interval = Duration::from_millis(pace.resize_interval_ms);
        let narrow_cols = self.cols * 5 / 6;
        let sizes = [narrow_cols, self.cols].map(|cols| (cols, chat::expected(cols, self.rows)));
        // The cursor stands at the start of the input box.
        let cursor = Some((1, self.rows - 2));
        self.first_frame(&sizes[1].1, cursor, sample)?;
        self.pump_until(Instant::now() + SETTLE)?;
        let mut before = self.before()?;
        for step in 0..pace.resize_warmup + pace.resize_measured {
            if step == pace.resize_warmup {
                before = self.before()?;
            }
            let (cols, screen) = &sizes[step % 2];
            self.terminal.resize(*cols, self.rows);
            let resized = self.pty.resize(*cols, self.rows).map_err(|error| format!("could not resize: {error}"))?;
            let shown = self
                .wait_for(&Target::new(screen, cursor))
                .map_err(|error| format!("resize {} not on screen: {error}", step + 1))?;
            sample.record(shown - resized, interval, step >= pace.resize_warmup);
            self.pump_until(resized + interval)?;
        }
        self.finish(before, pace.resize_measured, sample)
    }

    fn quit(&mut self, sample: &mut Sample) -> Outcome<()> {
        sample.peak_footprint_mb = self.usage()?.peak_footprint.map(|bytes| bytes as f64 / 1e6);
        self.write(CTRL_Q)?;
        let deadline = Instant::now() + TIMEOUT;
        // Keep reading: an entry that restores the terminal needs someone to take its output.
        while matches!(self.pump_step(deadline, None)?, Step::Continue) {}
        let exit = loop {
            match sys::try_wait(self.pty.pid).map_err(|error| error.to_string())? {
                Some(exit) => break exit,
                None if Instant::now() > deadline => return Err("did not exit after Ctrl+Q".into()),
                None => std::thread::sleep(Duration::from_millis(1)),
            }
        };
        self.exited = true;
        sample.peak_rss_mb = Some(exit.peak_rss as f64 / 1e6);
        sample.cpu_total_ms = Some(ms(exit.cpu));
        if exit.code != Some(0) {
            return Err(format!("exit code {:?}", exit.code));
        }
        if self.terminal.in_alternate_screen() || self.terminal.cursor().is_none() {
            return Err("did not restore the terminal".into());
        }
        Ok(())
    }

    fn expected(&self, step: usize) -> Screen {
        expected(self.app, self.cols, self.rows, step)
    }

    fn press(&mut self, step: usize) -> Outcome<Instant> {
        self.write(key(self.app, step, self.rows).to_string().as_bytes())
    }

    fn write(&mut self, bytes: &[u8]) -> Outcome<Instant> {
        self.pty.write(bytes).map_err(|error| format!("could not send input: {error}"))
    }

    fn usage(&self) -> Outcome<Usage> {
        sys::usage(self.pty.pid).map_err(|error| format!("could not read CPU time: {error}"))
    }

    fn before(&self) -> Outcome<Before> {
        Ok(Before { usage: self.usage()?, bytes: self.bytes })
    }

    /// Fills in the averages per update since `before`.
    fn finish(&self, before: Before, updates: usize, sample: &mut Sample) -> Outcome<()> {
        let (after, updates) = (self.usage()?, updates as f64);
        let cpu = (after.cpu - before.usage.cpu).as_secs_f64();
        sample.cpu_per_update_us = Some(cpu * 1e6 / updates);
        sample.bytes_per_update = Some((self.bytes - before.bytes) as f64 / updates);
        if let (Some(before), Some(after)) = (before.usage.counters, after.counters) {
            sample.instructions_per_update_k = Some((after.0 - before.0) as f64 / 1e3 / updates);
            sample.clock_ghz = Some((after.1 - before.1) as f64 / cpu / 1e9);
        }
        Ok(())
    }

    fn still_shows(&self, target: &Target) -> Outcome<()> {
        target.difference(&self.terminal).map_or(Ok(()), Err)
    }

    /// Handles output until the target is on screen and returns when its last byte was read.
    fn wait_for(&mut self, target: &Target) -> Outcome<Instant> {
        let deadline = Instant::now() + TIMEOUT;
        loop {
            match self.pump_step(deadline, Some(target))? {
                Step::Continue => {}
                Step::Shown(at) => return Ok(at),
                Step::Closed => return Err("exited early".into()),
                Step::Deadline => {
                    let difference = target.difference(&self.terminal).unwrap_or_default();
                    return Err(format!("still wrong after {TIMEOUT:?}: {difference}"));
                }
            }
        }
    }

    fn pump_until(&mut self, deadline: Instant) -> Outcome<()> {
        loop {
            match self.pump_step(deadline, None)? {
                Step::Closed => return Err("exited early".into()),
                Step::Deadline => return Ok(()),
                _ => {}
            }
        }
    }

    fn pump_step(&mut self, deadline: Instant, target: Option<&Target>) -> Outcome<Step> {
        let chunk = match self.pty.output.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(chunk) => chunk,
            Err(RecvTimeoutError::Timeout) => return Ok(Step::Deadline),
            Err(RecvTimeoutError::Disconnected) => return Ok(Step::Closed),
        };
        self.bytes += chunk.bytes.len() as u64;
        let replies = self.terminal.feed(&chunk.bytes);
        if !replies.is_empty() {
            self.write(&replies)?;
        }
        Ok(match target {
            Some(target) if target.difference(&self.terminal).is_none() => Step::Shown(chunk.at),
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

impl Sample {
    fn record(&mut self, latency: Duration, interval: Duration, measured: bool) {
        if measured {
            self.latency_ms.push(ms(latency));
            self.late += usize::from(latency > interval);
        }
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
