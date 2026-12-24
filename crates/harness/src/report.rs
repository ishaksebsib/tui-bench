//! Turns raw results into tables. See SPEC.md section 11.

use std::fmt::{self, Write};

use serde::{Deserialize, Serialize};

use crate::machine::Machine;
use crate::run::{Pace, Sample};
use crate::stats::{Estimate, Groups, Verdict, estimate, ratio, verdict};
use crate::workload::{Kind, Workload};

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

pub const BASELINE: &str = "raw-ansi";

const FRAME_CAP: &str = "OpenTUI draws at most 60 times per second, so it may wait up to 16.7 ms for its next frame slot. \
     macOS then wakes it up to about 8 ms late. Both are part of its numbers here.";
/// Marks the second copy of an entry in a noise check.
pub const AGAIN: &str = "-again";

struct Metric {
    name: String,
    unit: &'static str,
    /// Which percentile to show.
    p: f64,
    /// Differences up to this size do not matter to anyone.
    negligible: f64,
    read: fn(&Sample) -> Vec<f64>,
}

fn metrics(kind: Kind) -> Vec<Metric> {
    let metric = |name: &str, unit, p, read| Metric { name: name.into(), unit, p, negligible: 0.0, read };
    let latency = || {
        [("p50", 50.0), ("p95", 95.0), ("p99", 99.0)]
            .map(|(name, p)| metric(&format!("latency {name}"), "ms", p, |s| s.latency_ms.clone()))
    };
    let per = match kind {
        Kind::Resize => "resize",
        Kind::Burst => "key",
        _ => "update",
    };
    let costs = || {
        [
            metric(&format!("CPU per {per}"), "µs", 50.0, |s| s.cpu_per_update_us.into_iter().collect()),
            metric(&format!("instructions per {per}"), "thousand", 50.0, |s| {
                s.instructions_per_update_k.into_iter().collect()
            }),
            metric(&format!("output per {per}"), "bytes", 50.0, |s| s.bytes_per_update.into_iter().collect()),
        ]
    };
    let memory = || {
        [
            metric("peak memory, private", "MB", 50.0, |s| s.peak_footprint_mb.into_iter().collect()),
            metric("peak memory, resident", "MB", 50.0, |s| s.peak_rss_mb.into_iter().collect()),
        ]
    };
    let mut metrics = Vec::new();
    match kind {
        Kind::Startup => {
            for (name, p) in [("median", 50.0), ("p95", 95.0)] {
                metrics
                    .push(metric(&format!("first frame, {name}"), "ms", p, |s| s.first_frame_ms.into_iter().collect()));
            }
            for (name, p) in [("median", 50.0), ("p95", 95.0)] {
                metrics
                    .push(metric(&format!("input ready, {name}"), "ms", p, |s| s.input_ready_ms.into_iter().collect()));
            }
            metrics.push(metric("CPU, launch to exit", "ms", 50.0, |s| s.cpu_total_ms.into_iter().collect()));
        }
        Kind::Idle => {
            let cpu = metric("CPU while idle", "ms", 50.0, |s| s.idle_cpu_ms.into_iter().collect());
            metrics.push(Metric { negligible: 1.0, ..cpu });
            metrics.push(metric("output while idle", "bytes", 50.0, |s| s.idle_bytes.into_iter().collect()));
        }
        Kind::Burst => {
            metrics.push(metric("time until the final screen", "ms", 50.0, |s| s.burst_ms.into_iter().collect()));
            metrics.extend(costs());
        }
        Kind::Paced | Kind::Resize => {
            metrics.extend(latency());
            metrics.extend(costs());
        }
    }
    metrics.extend(memory());
    metrics
}

/// The baseline first, then the others by name.
fn entries(results: &Results) -> Vec<&str> {
    let mut names: Vec<&str> = results.runs.iter().map(|run| run.entry.as_str()).collect();
    names.sort_by_key(|name| (*name != BASELINE, *name));
    names.dedup();
    names
}

/// Which entries to compare: the two contestants, or in a noise check each one with its copy.
fn pairs<'a>(names: &[&'a str]) -> Vec<(&'a str, &'a str)> {
    let copies: Vec<_> =
        names.iter().filter_map(|a| names.iter().find(|b| **b == format!("{a}{AGAIN}")).map(|b| (*a, *b))).collect();
    if !copies.is_empty() {
        return copies;
    }
    match names.iter().copied().filter(|name| *name != BASELINE).collect::<Vec<_>>()[..] {
        [a, b] => vec![(a, b)],
        _ => vec![],
    }
}

/// One measurement of both contestants, for the README.
pub struct Comparison {
    pub workload: Workload,
    pub unit: &'static str,
    /// OpenTUI and ratatui, in this order.
    pub values: [Estimate; 2],
    /// OpenTUI ÷ ratatui. `None` when there is nothing to divide, as in an idle app.
    pub ratio: Option<Estimate>,
    /// `Unknown` also when a launch failed.
    pub verdict: Verdict,
}

pub const CONTESTANTS: [&str; 2] = ["opentui", "ratatui"];

/// Compares the contestants at one size, by the first metric whose name starts with one of the prefixes.
pub fn compare(results: &Results, size: (u16, u16), prefixes: &[&str]) -> Vec<Comparison> {
    let one = |workload: Workload| {
        let table = Table { results, workload, size };
        let metric = metrics(workload.kind()).into_iter().find(|m| prefixes.iter().any(|p| m.name.starts_with(p)))?;
        let [a, b] = CONTESTANTS.map(|name| table.groups(name, metric.read));
        if a.is_empty() || b.is_empty() {
            return None;
        }
        let failed = CONTESTANTS.iter().any(|name| table.failures(name) > 0);
        Some(Comparison {
            workload,
            unit: metric.unit,
            values: [estimate(&a, metric.p), estimate(&b, metric.p)],
            ratio: ratio(&a, &b, metric.p),
            verdict: if failed { Verdict::Unknown } else { verdict(&a, &b, metric.p, metric.negligible) },
        })
    };
    Workload::ALL.into_iter().filter_map(one).collect()
}

/// The runs of one table.
struct Table<'a> {
    results: &'a Results,
    workload: Workload,
    size: (u16, u16),
}

impl<'a> Table<'a> {
    fn runs(&self, entry: &str) -> impl Iterator<Item = &'a Sample> {
        let (results, workload, size) = (self.results, self.workload, self.size);
        let matches = move |run: &&Run| run.workload == workload && (run.cols, run.rows) == size;
        results.runs.iter().filter(matches).filter(move |run| run.entry == entry).map(|run| &run.sample)
    }

    /// Only valid runs count towards the numbers.
    fn groups(&self, entry: &str, read: fn(&Sample) -> Vec<f64>) -> Groups {
        let valid = self.runs(entry).filter(|sample| sample.error.is_none());
        valid.map(read).filter(|values| !values.is_empty()).collect()
    }

    fn failures(&self, entry: &str) -> usize {
        self.runs(entry).filter(|sample| sample.error.is_some()).count()
    }

    fn write(&self, out: &mut String, names: &[&str]) -> fmt::Result {
        let pairs = pairs(names);
        write!(out, "| |")?;
        names.iter().try_for_each(|name| write!(out, " {name} |"))?;
        pairs.iter().try_for_each(|(a, b)| write!(out, " {a} ÷ {b} | lower |"))?;
        writeln!(out, "\n|---|{}", "---|".repeat(names.len() + 2 * pairs.len()))?;
        for metric in metrics(self.workload.kind()) {
            // Some metrics exist on one system only.
            if names.iter().all(|name| self.groups(name, metric.read).is_empty() && self.failures(name) == 0) {
                continue;
            }
            write!(out, "| {} ({}) |", metric.name, metric.unit)?;
            for name in names {
                let groups = self.groups(name, metric.read);
                let text = if groups.is_empty() { "–".into() } else { show(&estimate(&groups, metric.p)) };
                write!(out, " {text} |")?;
            }
            for (a, b) in &pairs {
                let (left, right) = (self.groups(a, metric.read), self.groups(b, metric.read));
                if left.is_empty() || right.is_empty() {
                    write!(out, " – | – |")?;
                    continue;
                }
                let lower = match verdict(&left, &right, metric.p, metric.negligible) {
                    // The runs that failed may have been the slow ones.
                    _ if self.failures(a) + self.failures(b) > 0 => "–",
                    Verdict::FirstLower => a,
                    Verdict::SecondLower => b,
                    Verdict::Tie => "tie",
                    Verdict::Unknown => "–",
                };
                let ratio = ratio(&left, &right, metric.p).map_or("–".into(), |ratio| show(&ratio));
                write!(out, " {ratio} | {lower} |")?;
            }
            writeln!(out)?;
        }
        self.notes(out, names)
    }

    fn notes(&self, out: &mut String, names: &[&str]) -> fmt::Result {
        let failed: Vec<String> = names
            .iter()
            .filter(|name| self.failures(name) > 0)
            .map(|name| format!("{name} {} of {}", self.failures(name), self.runs(name).count()))
            .collect();
        if !failed.is_empty() {
            writeln!(
                out,
                "\n**Failed launches: {}.** They are not in the numbers, so no winner is named.",
                failed.join(", ")
            )?;
        }
        let late: Vec<String> = names
            .iter()
            .map(|name| (name, self.runs(name).map(|sample| sample.late).sum::<usize>()))
            .filter(|(_, late)| *late > 0)
            .map(|(name, late)| format!("{name} {late}"))
            .collect();
        if !late.is_empty() {
            writeln!(out, "\nUpdates that were not finished when the next one was due: {}.", late.join(", "))?;
        }
        let clocks: Vec<(&str, f64)> = names
            .iter()
            .map(|name| (*name, self.groups(name, |sample| sample.clock_ghz.into_iter().collect())))
            .filter(|(_, groups)| !groups.is_empty())
            .map(|(name, groups)| (name, estimate(&groups, 50.0).value))
            .collect();
        if !clocks.is_empty() {
            let list: Vec<String> = clocks.iter().map(|(name, ghz)| format!("{name} {}", number(*ghz))).collect();
            write!(out, "\nMedian clock speed in GHz: {}.", list.join(", "))?;
            let contestants = || clocks.iter().filter(|(name, _)| *name != BASELINE).map(|(_, ghz)| *ghz);
            let (low, high) = (contestants().fold(f64::MAX, f64::min), contestants().fold(0.0, f64::max));
            if high > low * 1.2 {
                write!(
                    out,
                    " **The speeds differ by {:.0}%**, which affects latency and CPU time.",
                    (high / low - 1.0) * 100.0
                )?;
            }
            writeln!(out)?;
        }
        Ok(())
    }
}

pub fn markdown(results: &Results) -> String {
    let mut out = String::new();
    write_report(&mut out, results).expect("writing to a string cannot fail");
    out
}

fn write_report(out: &mut String, results: &Results) -> fmt::Result {
    let m = &results.machine;
    let changes = if m.uncommitted_changes { " with uncommitted changes" } else { "" };
    writeln!(out, "# tui-bench results ({})\n", results.mode)?;
    writeln!(out, "- **Machine:** {} ({}), {} cores, {} GB", m.cpu, m.model, m.cores, m.memory_gb)?;
    writeln!(out, "- **System:** {}, {}", m.os, m.rustc)?;
    writeln!(out, "- **Spec:** {}, commit {}{changes}, seed {}", results.spec, m.commit, results.seed)?;
    writeln!(out, "- **Build:** {}, Cargo.lock {}", m.build, m.lockfile)?;
    writeln!(
        out,
        "- **OpenTUI's native code** is the official prebuilt release, not compiled here: {}",
        m.opentui_native
    )?;
    for warning in &results.warnings {
        writeln!(out, "- **Warning:** {warning}")?;
    }
    if results.mode != "full" {
        writeln!(out, "\n**This is a trial, not an official result.**")?;
    }
    writeln!(
        out,
        "\nLower is better everywhere. Brackets hold the 95% confidence interval. `{BASELINE}` is a hand-written baseline, \
         not a contestant.\n\nLatency and CPU time depend on the clock speed that the system chose. Under this light load it is \
         often far below the maximum, for every entry. Instructions do not depend on it, but some take longer than others."
    )?;

    let names = entries(results);
    for workload in Workload::ALL {
        let mut sizes: Vec<(u16, u16)> =
            results.runs.iter().filter(|run| run.workload == workload).map(|run| (run.cols, run.rows)).collect();
        sizes.sort();
        sizes.dedup();
        for (cols, rows) in sizes {
            let (id, name, summary) = workload.describe();
            writeln!(out, "\n## {id} {name} at {cols}×{rows}\n\n{summary}")?;
            if workload.kind() == Kind::Startup {
                writeln!(out, "{FRAME_CAP}")?;
            }
            writeln!(out)?;
            Table { results, workload, size: (cols, rows) }.write(out, &names)?;
        }
    }

    writeln!(out, "\n## Failed runs\n")?;
    let mut failed = results.runs.iter().filter_map(|run| Some((run, run.sample.error.as_ref()?))).peekable();
    if failed.peek().is_none() {
        writeln!(out, "None of {}.", results.runs.len())?;
    }
    failed.try_for_each(|(run, error)| {
        writeln!(out, "- {} {} {}×{}: {error}", run.entry, run.workload.name(), run.cols, run.rows)
    })
}

/// Three significant digits: more would overstate the precision.
pub fn number(value: f64) -> String {
    let digits = if value == 0.0 { 0 } else { (2 - value.abs().log10().floor() as i32).clamp(0, 3) };
    format!("{value:.*}", digits as usize)
}

pub fn show(e: &Estimate) -> String {
    match e.interval {
        Some((low, high)) => format!("{} [{}, {}]", number(e.value), number(low), number(high)),
        None => number(e.value),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_keep_three_digits() {
        assert_eq!(number(0.0), "0");
        assert_eq!(number(0.12345), "0.123");
        assert_eq!(number(12.345), "12.3");
        assert_eq!(number(1234.5), "1234");
    }

    #[test]
    fn pairs_contestants_or_copies() {
        assert_eq!(pairs(&["raw-ansi", "opentui", "ratatui"]), [("opentui", "ratatui")]);
        let copies = pairs(&["opentui", "opentui-again", "ratatui", "ratatui-again"]);
        assert_eq!(copies, [("opentui", "opentui-again"), ("ratatui", "ratatui-again")]);
    }
}
