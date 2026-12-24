//! Builds every entry, checks that they draw the right screens, and measures them.

mod machine;
mod pty;
mod readme;
mod report;
mod run;
mod stats;
mod sys;
mod terminal;
mod workload;

use std::error::Error;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use report::{AGAIN, BASELINE, Results, Run};
use run::{Pace, measure};
use stats::Rng;
use workload::{Kind, Workload};

const SPEC: &str = "draft 1.0";
const ENTRIES: [&str; 3] = [BASELINE, "ratatui", "opentui"];
const SIZES: [(u16, u16); 3] = [(80, 24), (120, 40), (200, 60)];
const PRIMARY: (u16, u16) = (120, 40);

const FULL: Pace = Pace {
    warmup: 50,
    measured: 300,
    interval_ms: 33,
    idle_wait_ms: 6000,
    idle_ms: 10_000,
    burst: 2000,
    resize_warmup: 10,
    resize_measured: 100,
    resize_interval_ms: 250,
};
const QUICK: Pace = Pace { warmup: 20, measured: 100, idle_ms: 3000, resize_warmup: 4, resize_measured: 20, ..FULL };
/// Only to see whether the screens are right.
const CHECK: Pace = Pace {
    warmup: 0,
    // Enough for the short list to turn around at its end.
    measured: 120,
    interval_ms: 20,
    idle_wait_ms: 200,
    idle_ms: 200,
    resize_warmup: 0,
    resize_measured: 6,
    ..FULL
};

const USAGE: &str = "\
usage: cargo tui-bench <command>

  check [entry]         check that every entry, or one, draws the right screens
  run [options]         measure and write a report
      --quick           a short trial at 120x40
      --only <names>    only these workloads, comma separated
      --noise-check     run each entry twice under two names; a difference means too much noise
      --launches <n>    launches per combination, instead of the defaults
      --seed <number>   repeat the order of an earlier run
      --out <folder>    where to write results.json and report.md
  report <results.json> print the report of an earlier run
  readme <results.json> update README.md, BENCHMARKS.md, the charts and the website
  list                  list the workloads";

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("check") => check(args.next()),
        Some("run") => run(Options::parse(args)?),
        Some("report") => {
            let path = args.next().ok_or(USAGE)?;
            let results: Results = serde_json::from_reader(BufReader::new(std::fs::File::open(path)?))?;
            print!("{}", report::markdown(&results));
            Ok(())
        }
        Some("readme") => {
            let path = args.next().ok_or(USAGE)?;
            let results: Results = serde_json::from_reader(BufReader::new(std::fs::File::open(&path)?))?;
            let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
            Ok(readme::update(root, &results, PRIMARY, &path)?)
        }
        Some("list") => {
            for workload in Workload::ALL {
                let (id, name, summary) = workload.describe();
                println!("{id:<4} {name:<15} {summary}");
            }
            Ok(())
        }
        _ => {
            eprintln!("{USAGE}");
            std::process::exit(2);
        }
    }
}

struct Options {
    quick: bool,
    noise_check: bool,
    only: Vec<Workload>,
    launches: Option<usize>,
    seed: u64,
    out: Option<PathBuf>,
}

impl Options {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Options> {
        let mut options = Options {
            quick: false,
            noise_check: false,
            only: Workload::ALL.to_vec(),
            launches: None,
            seed: now_unix() % 1_000_000,
            out: None,
        };
        while let Some(arg) = args.next() {
            let mut value = || args.next().ok_or(format!("{arg} needs a value"));
            match arg.as_str() {
                "--quick" => options.quick = true,
                "--noise-check" => options.noise_check = true,
                "--launches" => options.launches = Some(value()?.parse()?),
                "--seed" => options.seed = value()?.parse()?,
                "--out" => options.out = Some(value()?.into()),
                "--only" => {
                    let find = |name: &str| Workload::ALL.into_iter().find(|w| w.name() == name);
                    options.only = value()?
                        .split(',')
                        .map(|name| find(name).ok_or(format!("unknown workload {name:?}; see `cargo tui-bench list`")))
                        .collect::<std::result::Result<_, _>>()?;
                }
                _ => return Err(format!("unknown option {arg:?}\n\n{USAGE}").into()),
            }
        }
        Ok(options)
    }

    /// SPEC.md section 9: how many fresh processes each combination gets.
    fn launches(&self, workload: Workload, size: (u16, u16)) -> usize {
        let primary = size == PRIMARY;
        if !primary && (self.quick || !workload.every_size()) {
            return 0;
        }
        self.launches.unwrap_or(match (workload.kind(), self.quick, primary) {
            (Kind::Startup, true, _) => 10,
            (_, true, _) => 3,
            (Kind::Startup, false, true) => 100,
            (Kind::Startup, false, false) => 50,
            (_, false, true) => 10,
            (_, false, false) => 5,
        })
    }
}

fn now_unix() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_secs())
}

/// Builds one entry the way a user would, on its own, and returns its program.
fn build(entry: &str) -> Result<PathBuf> {
    let package = format!("entry-{entry}");
    eprintln!("building {package}");
    let mut cargo = Command::new("cargo")
        .args(["build", "--release", "--quiet", "--locked", "--message-format=json", "--package", &package])
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .stdout(Stdio::piped())
        .spawn()?;
    let mut program = None;
    for line in BufReader::new(cargo.stdout.take().ok_or("no output from cargo")?).lines() {
        let message: serde_json::Value = serde_json::from_str(&line?)?;
        if message["target"]["name"] == package.as_str() {
            program = message["executable"].as_str().map(PathBuf::from).or(program);
        }
    }
    if !cargo.wait()?.success() {
        return Err(format!("{package} does not build").into());
    }
    program.ok_or_else(|| format!("cargo built no program for {package}").into())
}

fn build_all() -> Result<Vec<(String, PathBuf)>> {
    ENTRIES.iter().map(|entry| Ok((entry.to_string(), build(entry)?))).collect()
}

struct Job<'a> {
    entry: &'a str,
    program: &'a Path,
    workload: Workload,
    size: (u16, u16),
}

/// Runs every workload once, briefly. Nothing is timed, so several run side by side.
fn check(only: Option<String>) -> Result<()> {
    let programs = match only {
        Some(entry) => vec![(entry.clone(), build(&entry)?)],
        None => build_all()?,
    };
    let mut jobs = Vec::new();
    for (entry, program) in &programs {
        for workload in Workload::ALL {
            let sizes = SIZES.into_iter().filter(|size| *size == PRIMARY || workload.every_size());
            jobs.extend(sizes.map(|size| Job { entry, program, workload, size }));
        }
    }
    let next = Mutex::new(jobs.iter());
    let failures = Mutex::new(0);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                while let Some(job) = { next.lock().unwrap().next() } {
                    let sample = measure(job.program, job.workload, job.size, &CHECK);
                    let verdict = sample.error.as_deref().unwrap_or("ok");
                    let (cols, rows) = job.size;
                    println!("{:<8} {:<14} {cols}x{rows}: {verdict}", job.entry, job.workload.name());
                    *failures.lock().unwrap() += u32::from(sample.error.is_some());
                }
            });
        }
    });
    match failures.into_inner()? {
        0 => {
            println!("all {} checks passed", jobs.len());
            Ok(())
        }
        failures => Err(format!("{failures} of {} checks failed", jobs.len()).into()),
    }
}

fn run(options: Options) -> Result<()> {
    let mut programs = build_all()?;
    if options.noise_check {
        programs.retain(|(entry, _)| entry != BASELINE);
        let copies: Vec<_> =
            programs.iter().map(|(entry, program)| (format!("{entry}{AGAIN}"), program.clone())).collect();
        programs.extend(copies);
    }
    let pace = if options.quick { QUICK } else { FULL };
    let warnings = machine::warnings();
    warnings.iter().for_each(|warning| eprintln!("warning: {warning}"));

    // Loads each program from disk once, so that no entry pays for being first.
    for (_, program) in &programs {
        measure(program, Workload::Startup, PRIMARY, &pace);
    }

    let mut rng = Rng(options.seed);
    let mut jobs: Vec<Job> = Vec::new();
    let most = options.only.iter().map(|&workload| options.launches(workload, PRIMARY)).max().unwrap_or(0);
    // Each round holds every remaining combination once, in random order, so that slow changes in
    // the machine's speed hit all entries alike.
    for round in 0..most {
        let start = jobs.len();
        for &workload in &options.only {
            for size in SIZES.into_iter().filter(|&size| round < options.launches(workload, size)) {
                jobs.extend(programs.iter().map(|(entry, program)| Job { entry, program, workload, size }));
            }
        }
        rng.shuffle(&mut jobs[start..]);
    }

    let mode = match () {
        () if options.noise_check => "noise check",
        () if options.launches.is_some() => "custom",
        () if options.quick => "quick",
        () => "full",
    };
    let mut results = Results {
        spec: SPEC.to_owned(),
        started_unix: now_unix(),
        mode: mode.to_owned(),
        machine: machine::Machine::detect(),
        warnings,
        seed: options.seed,
        pace,
        runs: Vec::with_capacity(jobs.len()),
    };
    let begin = Instant::now();
    for (done, job) in jobs.iter().enumerate() {
        eprint!("\r{done}/{} runs, {} s ", jobs.len(), begin.elapsed().as_secs());
        std::io::stderr().flush()?;
        results.runs.push(Run {
            entry: job.entry.to_owned(),
            workload: job.workload,
            cols: job.size.0,
            rows: job.size.1,
            sample: measure(job.program, job.workload, job.size, &pace),
        });
    }
    eprintln!("\r{} runs in {} s      ", jobs.len(), begin.elapsed().as_secs());

    let out = options.out.unwrap_or_else(|| format!("target/tui-bench/{}", results.started_unix).into());
    std::fs::create_dir_all(&out)?;
    std::fs::write(out.join("results.json"), serde_json::to_vec(&results)?)?;
    let report = report::markdown(&results);
    std::fs::write(out.join("report.md"), &report)?;
    println!("{report}");
    eprintln!("written to {}", out.display());
    Ok(())
}
