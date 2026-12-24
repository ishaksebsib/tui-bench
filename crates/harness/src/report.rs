//! Turns raw results into tables. See SPEC.md section 11.

use std::fmt::Write;

use serde::{Deserialize, Serialize};

use crate::machine::Machine;
use crate::run::{Pace, Sample, Workload};
use crate::stats::{Estimate, Groups, estimate, is_tie, ratio};

/// Everything one benchmark run produced. This is the raw data file.
#[derive(Serialize, Deserialize)]
pub struct Results {
    pub spec: String,
    pub started_unix: u64,
    pub mode: String,
    pub machine: Machine,
    pub warnings: Vec<String>,
    pub seed: u64,
    pub pace: Pace,
    /// In the order they ran.
    pub runs: Vec<Run>,
}

#[derive(Serialize, Deserialize)]
pub struct Run {
    pub entry: String,
    pub workload: Workload,
    pub cols: u16,
    pub rows: u16,
    pub sample: Sample,
}

struct Metric {
    name: &'static str,
    unit: &'static str,
    /// Which percentile to show.
    p: f64,
    read: fn(&Sample) -> Vec<f64>,
}

fn metrics(workload: Workload) -> Vec<Metric> {
    let metric = |name, unit, p, read| Metric { name, unit, p, read };
    match workload {
        Workload::Startup => vec![
            metric("first frame, median", "ms", 50.0, |s| s.first_frame_ms.into_iter().collect()),
            metric("first frame, p95", "ms", 95.0, |s| s.first_frame_ms.into_iter().collect()),
            metric("input ready, median", "ms", 50.0, |s| s.input_ready_ms.into_iter().collect()),
            metric("CPU, launch to exit", "ms", 50.0, |s| s.cpu_total_ms.into_iter().collect()),
            metric("peak memory", "MB", 50.0, |s| s.peak_rss_mb.into_iter().collect()),
        ],
        Workload::Idle => vec![
            metric("CPU while idle", "ms", 50.0, |s| s.idle_cpu_ms.into_iter().collect()),
            metric("output while idle", "bytes", 50.0, |s| s.idle_bytes.into_iter().collect()),
        ],
        Workload::Sparse => vec![
            metric("latency p50", "ms", 50.0, |s| s.latency_ms.clone()),
            metric("latency p95", "ms", 95.0, |s| s.latency_ms.clone()),
            metric("latency p99", "ms", 99.0, |s| s.latency_ms.clone()),
            metric("CPU per update", "µs", 50.0, |s| s.cpu_per_update_us.into_iter().collect()),
            metric("instructions per update", "thousand", 50.0, |s| s.instructions_per_update_k.into_iter().collect()),
            metric("output per update", "bytes", 50.0, |s| s.bytes_per_update.into_iter().collect()),
            metric("peak memory", "MB", 50.0, |s| s.peak_rss_mb.into_iter().collect()),
        ],
    }
}

pub const BASELINE: &str = "raw-ansi";

/// Keeps the order of first appearance after sorting, with the baseline first.
fn entries(results: &Results) -> Vec<&str> {
    let mut names: Vec<&str> = results.runs.iter().map(|run| run.entry.as_str()).collect();
    names.sort_by_key(|name| (*name != BASELINE, *name));
    names.dedup();
    names
}

pub fn markdown(results: &Results) -> String {
    let mut out = String::new();
    let m = &results.machine;
    let changes = if m.uncommitted_changes { " with uncommitted changes" } else { "" };
    writeln!(out, "# tui-bench results ({})\n", results.mode).unwrap();
    writeln!(out, "- **Machine:** {} ({}), {} cores, {} GB", m.cpu, m.model, m.cores, m.memory_gb).unwrap();
    writeln!(out, "- **System:** {}, {}", m.os, m.rustc).unwrap();
    writeln!(out, "- **Spec:** {}, commit {}{changes}, seed {}", results.spec, m.commit, results.seed).unwrap();
    for warning in &results.warnings {
        writeln!(out, "- **Warning:** {warning}").unwrap();
    }
    if results.runs.iter().any(|run| run.workload == Workload::Startup) {
        writeln!(out, "- **Note:** input ready includes a wait for the next frame slot in OpenTUI (60 FPS cap).")
            .unwrap();
    }
    if results.mode != "full" {
        writeln!(out, "\n**This is a trial, not an official result.** It has too few runs to publish.").unwrap();
    }
    writeln!(out, "\nLower is better everywhere. Brackets hold the 95% confidence interval.").unwrap();
    writeln!(out, "`{BASELINE}` is a hand-written baseline, not a contestant.").unwrap();

    let names = entries(results);
    for workload in Workload::ALL {
        let mut sizes: Vec<(u16, u16)> =
            results.runs.iter().filter(|run| run.workload == workload).map(|run| (run.cols, run.rows)).collect();
        sizes.sort();
        sizes.dedup();
        for (cols, rows) in sizes {
            writeln!(out, "\n## {} at {cols}×{rows}\n", workload.name()).unwrap();
            table(&mut out, results, &names, workload, (cols, rows));
        }
    }

    let failed: Vec<&Run> = results.runs.iter().filter(|run| run.sample.error.is_some()).collect();
    writeln!(out, "\n## Failed runs\n").unwrap();
    if failed.is_empty() {
        writeln!(out, "None of {}.", results.runs.len()).unwrap();
    }
    for run in failed {
        let error = run.sample.error.as_deref().unwrap_or_default();
        writeln!(out, "- {} {} {}×{}: {error}", run.entry, run.workload.name(), run.cols, run.rows).unwrap();
    }
    out
}

fn table(out: &mut String, results: &Results, names: &[&str], workload: Workload, size: (u16, u16)) {
    let contestants: Vec<&str> = names.iter().copied().filter(|name| *name != BASELINE).collect();
    let pair = match contestants[..] {
        [a, b] => Some((a, b)),
        _ => None,
    };
    write!(out, "| |").unwrap();
    names.iter().for_each(|name| write!(out, " {name} |").unwrap());
    if let Some((a, b)) = pair {
        write!(out, " {a} ÷ {b} | lower |").unwrap();
    }
    writeln!(out, "\n|---|{}", "---|".repeat(names.len() + if pair.is_some() { 2 } else { 0 })).unwrap();

    for metric in metrics(workload) {
        // Only valid runs count. The others are listed at the end of the report.
        let groups = |name: &str| -> Groups {
            let matching = results
                .runs
                .iter()
                .filter(|run| run.entry == name && run.workload == workload && (run.cols, run.rows) == size);
            let valid = matching.filter(|run| run.sample.error.is_none());
            valid.map(|run| (metric.read)(&run.sample)).filter(|values| !values.is_empty()).collect()
        };
        write!(out, "| {} ({}) |", metric.name, metric.unit).unwrap();
        for name in names {
            let groups = groups(name);
            let text = if groups.is_empty() { "–".into() } else { show(&estimate(&groups, metric.p)) };
            write!(out, " {text} |").unwrap();
        }
        if let Some((a, b)) = pair {
            let (left, right) = (groups(a), groups(b));
            if left.is_empty() || right.is_empty() {
                write!(out, " | |").unwrap();
            } else {
                let ratio = ratio(&left, &right, metric.p);
                let lower = match () {
                    () if is_tie(&ratio) => "tie",
                    () if ratio.value < 1.0 => a,
                    () => b,
                };
                let text = if ratio.value.is_finite() { show(&ratio) } else { "–".into() };
                write!(out, " {text} | {lower} |").unwrap();
            }
        }
        writeln!(out).unwrap();
    }
    clock_speeds(out, results, names, workload, size);
}

/// Explains differences in time: the system may run one entry at a lower clock speed.
fn clock_speeds(out: &mut String, results: &Results, names: &[&str], workload: Workload, size: (u16, u16)) {
    let speeds = names.iter().filter_map(|name| {
        let runs =
            results.runs.iter().filter(|r| r.entry == *name && r.workload == workload && (r.cols, r.rows) == size);
        let groups: Groups = runs.filter_map(|run| run.sample.clock_ghz).map(|ghz| vec![ghz]).collect();
        (!groups.is_empty()).then(|| format!("{name} {}", show(&estimate(&groups, 50.0))))
    });
    let speeds: Vec<String> = speeds.collect();
    if !speeds.is_empty() {
        writeln!(out, "\nAverage clock speed in GHz: {}.", speeds.join(", ")).unwrap();
    }
}

/// Three significant digits: more would overstate the precision.
fn number(value: f64) -> String {
    let digits = if value == 0.0 { 0 } else { (2 - value.abs().log10().floor() as i32).clamp(0, 3) };
    format!("{value:.*}", digits as usize)
}

fn show(e: &Estimate) -> String {
    format!("{} [{}, {}]", number(e.value), number(e.low), number(e.high))
}

#[cfg(test)]
mod tests {
    use super::number;

    #[test]
    fn numbers_keep_three_digits() {
        assert_eq!(number(0.0), "0");
        assert_eq!(number(0.12345), "0.123");
        assert_eq!(number(12.345), "12.3");
        assert_eq!(number(1234.5), "1234");
    }
}
