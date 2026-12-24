//! Builds every entry, checks that they draw the right screens, and measures them.

mod machine;
mod pty;
mod report;
mod run;
mod stats;
mod sys;
mod terminal;

use std::error::Error;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use report::{BASELINE, Results, Run};
use run::{Pace, Workload, measure};
use stats::Rng;

const SPEC: &str = "draft 0.7";
const ENTRIES: [&str; 3] = [BASELINE, "ratatui", "opentui"];
const SIZES: [(u16, u16); 3] = [(80, 24), (120, 40), (200, 60)];
const PRIMARY: (u16, u16) = (120, 40);

const FULL: Pace = Pace { warmup: 50, measured: 300, interval_ms: 33, idle_wait_ms: 6000, idle_ms: 10_000 };
const QUICK: Pace = Pace { warmup: 20, measured: 100, interval_ms: 33, idle_wait_ms: 6000, idle_ms: 3000 };

const USAGE: &str = "\
usage: cargo tui-bench <command>

  check                 check that every entry draws the right screens
  run [options]         measure and write a report
      --quick           a short trial at 120x40
      --only <names>    only these workloads: startup, idle, sparse (comma separated)
      --noise-check     run one entry twice under two names; a difference means too much noise
      --launches <n>    launches per combination, instead of the defaults
      --interval <ms>   time between keys, instead of 33 (to investigate, not to publish)
      --seed <number>   repeat the order of an earlier run
      --out <folder>    where to write results.json and report.md
  report <results.json> print the report of an earlier run";

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("check") => check(),
        Some("run") => run(Options::parse(args)?),
        Some("report") => {
            let path = args.next().ok_or(USAGE)?;
            let results: Results = serde_json::from_reader(BufReader::new(std::fs::File::open(path)?))?;
            print!("{}", report::markdown(&results));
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
    interval_ms: Option<u64>,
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
            interval_ms: None,
            seed: now_unix() % 1_000_000,
            out: None,
        };
        while let Some(arg) = args.next() {
            let mut value = || args.next().ok_or(format!("{arg} needs a value"));
            match arg.as_str() {
                "--quick" => options.quick = true,
                "--noise-check" => options.noise_check = true,
                "--launches" => options.launches = Some(value()?.parse()?),
                "--interval" => options.interval_ms = Some(value()?.parse()?),
                "--seed" => options.seed = value()?.parse()?,
                "--out" => options.out = Some(value()?.into()),
                "--only" => {
                    let find = |name: &str| Workload::ALL.into_iter().find(|w| w.name() == name);
                    options.only = value()?
                        .split(',')
                        .map(|name| find(name).ok_or(format!("unknown workload {name:?}")))
                        .collect::<std::result::Result<_, _>>()?;
                }
                _ => return Err(format!("unknown option {arg:?}\n\n{USAGE}").into()),
            }
        }
        Ok(options)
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

/// Runs every workload once, briefly, at every size.
fn check() -> Result<()> {
    let pace = Pace { warmup: 0, measured: 12, interval_ms: 50, idle_wait_ms: 200, idle_ms: 200 };
    let mut failures = 0;
    for (entry, program) in build_all()? {
        for workload in Workload::ALL {
            for (cols, rows) in SIZES {
                let sample = measure(&program, workload, (cols, rows), &pace);
                let verdict = sample.error.as_deref().unwrap_or("ok");
                failures += u32::from(sample.error.is_some());
                println!("{entry:<10} {:<8} {cols}x{rows}: {verdict}", workload.name());
            }
        }
    }
    if failures > 0 { Err(format!("{failures} checks failed").into()) } else { Ok(()) }
}

struct Job<'a> {
    entry: &'a str,
    program: &'a Path,
    workload: Workload,
    size: (u16, u16),
}

/// SPEC.md section 9: how many fresh processes each combination gets.
fn launches(workload: Workload, size: (u16, u16), quick: bool) -> usize {
    match (workload, quick, size == PRIMARY) {
        (_, true, false) => 0,
        (Workload::Startup, true, true) => 10,
        (_, true, true) => 3,
        (Workload::Startup, false, true) => 100,
        (Workload::Startup, false, false) => 50,
        (_, false, true) => 10,
        (_, false, false) => 5,
    }
}

fn run(options: Options) -> Result<()> {
    let mut programs = build_all()?;
    if options.noise_check {
        programs.retain(|(entry, _)| entry == "ratatui");
        let again = ("ratatui-again".to_owned(), programs[0].1.clone());
        programs.push(again);
    }
    let mut pace = if options.quick { QUICK } else { FULL };
    pace.interval_ms = options.interval_ms.unwrap_or(pace.interval_ms);
    let launches = |workload, size| match launches(workload, size, options.quick) {
        0 => 0,
        default => options.launches.unwrap_or(default),
    };
    let warnings = machine::warnings();
    warnings.iter().for_each(|warning| eprintln!("warning: {warning}"));

    // Loads each program from disk once, so that no entry pays for being first.
    for (_, program) in &programs {
        measure(program, Workload::Startup, PRIMARY, &pace);
    }

    let mut rng = Rng(options.seed);
    let mut jobs: Vec<Job> = Vec::new();
    let most = options.only.iter().map(|&w| launches(w, PRIMARY)).max().unwrap_or(0);
    // Each round holds every remaining combination once, in random order, so that slow changes in
    // the machine's speed hit all entries alike.
    for round in 0..most {
        let start = jobs.len();
        for &workload in &options.only {
            for size in SIZES {
                if round < launches(workload, size) {
                    jobs.extend(programs.iter().map(|(entry, program)| Job { entry, program, workload, size }));
                }
            }
        }
        rng.shuffle(&mut jobs[start..]);
    }

    let mut results = Results {
        spec: SPEC.to_owned(),
        started_unix: now_unix(),
        mode: match (options.noise_check, options.quick) {
            (true, _) => "noise check".to_owned(),
            _ if options.launches.is_some() || options.interval_ms.is_some() => "custom".to_owned(),
            (_, true) => "quick".to_owned(),
            _ => "full".to_owned(),
        },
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
