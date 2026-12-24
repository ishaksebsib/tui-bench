//! Writes the charts, the tables of README.md and BENCHMARKS.md, and the data of the website from a results file, so that no
//! number is copied by hand. The text around them is written by people.

use std::collections::BTreeSet;
use std::fmt::Write;
use std::path::Path;

use serde_json::json;

use crate::report::{Comparison, Results, compare, number, show};
use crate::stats::{Estimate, Verdict};
use crate::workload::Workload;

const SPEED: [&str; 3] = ["latency p50", "first frame, median", "time until"];
const SLOW: [&str; 2] = ["latency p95", "first frame, p95"];

/// Updates all three files and the charts in `docs/charts`.
pub fn update(root: &Path, results: &Results, size: (u16, u16), source: &str) -> Result<(), String> {
    let get = |prefixes: &[&str]| compare(results, size, prefixes);
    let (speed, memory) = (get(&SPEED), get(&["peak memory, private", "peak memory, resident"]));
    let (cpu, output) = (get(&["CPU"]), get(&["output"]));
    let charts = [
        ("speed", "Time needed: OpenTUI for Rust compared with ratatui", "faster", &speed),
        ("memory", "Peak memory: OpenTUI for Rust compared with ratatui", "uses less", &memory),
    ];
    std::fs::create_dir_all(root.join("docs/charts")).map_err(|error| error.to_string())?;
    for (name, title, word, rows) in charts {
        for theme in [&LIGHT, &DARK] {
            let path = root.join(format!("docs/charts/{name}-{}.svg", theme.name));
            std::fs::write(&path, chart(title, word, rows, theme)).map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }

    let blocks = [
        ("status", status(results, size)),
        ("count", count(&speed)),
        ("speed", table(&speed, "Faster", false)),
        ("speed-detail", table(&speed, "Faster", true)),
        ("sizes", sizes(results)),
        ("slow", table(&get(&SLOW), "Faster", true)),
        ("cpu", table(&cpu, "Less CPU", true)),
        ("memory", table(&memory, "Less memory", true)),
        ("output", table(&output, "Less output", true)),
        ("setup", setup(results, size, source)),
        ("site", site(&[("speed", &speed), ("cpu", &cpu), ("memory", &memory), ("output", &output)])),
    ];
    for file in ["README.md", "BENCHMARKS.md", "site/index.html"] {
        let path = root.join(file);
        let mut text = std::fs::read_to_string(&path).map_err(|error| format!("{file}: {error}"))?;
        for (name, block) in &blocks {
            text = replace(&text, name, block).map_err(|error| format!("{file}: {error}"))?;
        }
        std::fs::write(&path, text).map_err(|error| format!("{file}: {error}"))?;
    }
    Ok(())
}

/// Replaces the text between `<!-- begin:name -->` and `<!-- end:name -->`, if it is there.
fn replace(text: &str, name: &str, block: &str) -> Result<String, String> {
    let (begin, end) = (format!("<!-- begin:{name} -->"), format!("<!-- end:{name} -->"));
    let Some((before, rest)) = text.split_once(&begin) else { return Ok(text.to_owned()) };
    let (_, after) = rest.split_once(&end).ok_or(format!("{end} is missing"))?;
    Ok(format!("{before}{begin}\n{}\n{end}{after}", block.trim_end()))
}

/// The data of the website, with the same rounding as the tables.
fn site(metrics: &[(&str, &[Comparison])]) -> String {
    let round = |value: f64| number(value).parse::<f64>().unwrap_or(value);
    let estimate = |e: &Estimate| {
        let (low, high) = e.interval.unwrap_or((e.value, e.value));
        json!({ "value": round(e.value), "low": round(low), "high": round(high) })
    };
    let one = |workload: Workload| {
        let measured = metrics.iter().filter_map(|(name, rows)| {
            let row = rows.iter().find(|row| row.workload == workload)?;
            let winner = match row.verdict {
                Verdict::FirstLower => "opentui",
                Verdict::SecondLower => "ratatui",
                Verdict::Tie => "tie",
                Verdict::Unknown => "unknown",
            };
            let [opentui, ratatui] = row.values.each_ref().map(estimate);
            let value = json!({ "unit": row.unit, "winner": winner, "opentui": opentui, "ratatui": ratatui });
            Some((name.to_string(), value))
        });
        json!({ "id": workload.name(), "metrics": measured.collect::<serde_json::Map<_, _>>() })
    };
    let tests: Vec<_> = Workload::ALL.into_iter().map(one).collect();
    format!("<script type=\"application/json\" id=\"data\">{}</script>", json!(tests))
}

fn status(results: &Results, (cols, rows): (u16, u16)) -> String {
    let m = &results.machine;
    let trial = match results.mode.as_str() {
        "full" => "",
        _ => "**Early trial, not an official result:** only a few launches per test. ",
    };
    format!("{trial}Measured on {}, {}, in a {cols}×{rows} terminal.", m.cpu, m.os)
}

fn count(speed: &[Comparison]) -> String {
    let wins = |verdict| speed.iter().filter(|row| row.verdict == verdict).count();
    let open = wins(Verdict::Tie) + wins(Verdict::Unknown);
    let rest = if open > 0 { format!(" {open} had no clear winner.") } else { String::new() };
    format!(
        "Of {} speed tests, OpenTUI for Rust was faster in **{}** and ratatui in **{}**.{rest}",
        speed.len(),
        wins(Verdict::FirstLower),
        wins(Verdict::SecondLower),
    )
}

fn table(rows: &[Comparison], heading: &str, intervals: bool) -> String {
    let mut out = format!("| Test | ratatui | OpenTUI | {heading} |\n|---|--:|--:|---|\n");
    for row in rows {
        let value = |i: usize| {
            let text = if intervals { show(&row.values[i]) } else { number(row.values[i].value) };
            let winner = matches!((i, row.verdict), (0, Verdict::FirstLower) | (1, Verdict::SecondLower));
            if winner { format!("**{text} {}**", row.unit) } else { format!("{text} {}", row.unit) }
        };
        writeln!(out, "| {} | {} | {} | {} |", row.workload.label(), value(1), value(0), winner(row)).unwrap();
    }
    out
}

/// Whether the winners stay the same in smaller and larger terminals.
fn sizes(results: &Results) -> String {
    let sizes: BTreeSet<(u16, u16)> = results.runs.iter().map(|run| (run.cols, run.rows)).collect();
    if sizes.len() < 2 {
        return "This run used only one terminal size.".into();
    }
    let columns: Vec<_> = sizes.iter().map(|&size| compare(results, size, &SPEED)).collect();
    let mut out = "| Test".to_owned();
    for (cols, rows) in &sizes {
        write!(out, " | {cols}×{rows}").unwrap();
    }
    writeln!(out, " |\n|---{}|", "|---".repeat(sizes.len())).unwrap();
    for workload in Workload::ALL {
        let cells: Vec<_> =
            columns.iter().filter_map(|rows| rows.iter().find(|row| row.workload == workload)).map(winner).collect();
        if cells.len() == sizes.len() {
            writeln!(out, "| {} | {} |", workload.label(), cells.join(" | ")).unwrap();
        }
    }
    out
}

fn winner(row: &Comparison) -> String {
    let name = match row.verdict {
        Verdict::FirstLower => "OpenTUI",
        Verdict::SecondLower => "ratatui",
        Verdict::Tie => return "tie".into(),
        Verdict::Unknown => return "–".into(),
    };
    factor(row).map_or(name.into(), |factor| format!("{name}, {factor}"))
}

/// How many times lower the better value is.
fn factor(row: &Comparison) -> Option<String> {
    let ratio = row.ratio?.value;
    let factor = ratio.max(1.0 / ratio);
    Some(if factor < 10.0 { format!("{factor:.1}×") } else { format!("{factor:.0}×") })
}

fn setup(results: &Results, (cols, rows): (u16, u16), source: &str) -> String {
    let m = &results.machine;
    let failed = results.runs.iter().filter(|run| run.sample.error.is_some()).count();
    let changes = if m.uncommitted_changes { ", with uncommitted changes" } else { "" };
    let mut out = "| | |\n|---|---|\n".to_owned();
    for (name, value) in [
        ("Libraries", "ratatui 0.30.2 with crossterm 0.29.0, OpenTUI for Rust 0.9.19".to_owned()),
        ("Machine", format!("{} ({}), {} cores, {} GB", m.cpu, m.model, m.cores, m.memory_gb)),
        ("System", format!("{}, {}", m.os, m.rustc)),
        ("Build", m.build.clone()),
        ("OpenTUI native library", format!("official prebuilt release, {}", m.opentui_native)),
        ("Terminal", format!("{cols}×{rows} unless a table says otherwise, emulated by Alacritty's core")),
        ("Launches", format!("{} in total, {failed} failed ({} mode)", results.runs.len(), results.mode)),
        ("Benchmark", format!("spec {}, commit {}{changes}, seed {}", results.spec, m.commit, results.seed)),
        ("Raw data", format!("[{source}]({source})")),
    ] {
        writeln!(out, "| {name} | {value} |").unwrap();
    }
    out
}

struct Theme {
    name: &'static str,
    /// GitHub's page colour. Keeps grid lines out of the numbers.
    page: &'static str,
    text: &'static str,
    muted: &'static str,
    grid: &'static str,
    ratatui: &'static str,
    opentui: &'static str,
}

/// The two series colours are told apart with colour vision deficiencies too, in both themes.
const LIGHT: Theme = Theme {
    name: "light",
    page: "#ffffff",
    text: "#191919",
    muted: "#666666",
    grid: "#dddddd",
    ratatui: "#d9500b",
    opentui: "#0068d6",
};
const DARK: Theme = Theme {
    name: "dark",
    page: "#0d1117",
    text: "#efefef",
    muted: "#9c9c9c",
    grid: "#3a3a3a",
    ratatui: "#ff7a33",
    opentui: "#3d94ff",
};

const WIDTH: f64 = 840.0;
const LEFT: f64 = 250.0;
const RIGHT: f64 = 60.0;
const TOP: f64 = 92.0;
const ROW: f64 = 28.0;

/// One row per test: a dot for the ratio, and a line for its 95% confidence interval. The scale is
/// logarithmic, so that twice as fast and half as fast are equally far from the middle.
fn chart(title: &str, word: &str, rows: &[Comparison], theme: &Theme) -> String {
    // Turned around, so that ratatui is on the left, as in the tables and on the website.
    let turn = |e: Estimate| Estimate {
        value: 1.0 / e.value,
        interval: e.interval.map(|(low, high)| (1.0 / high, 1.0 / low)),
    };
    let rows: Vec<_> = rows.iter().filter_map(|row| Some((row, turn(row.ratio?)))).collect();
    let ends = |(_, ratio): &(&Comparison, Estimate)| {
        let (low, high) = ratio.interval.unwrap_or((ratio.value, ratio.value));
        [low.min(ratio.value), high.max(ratio.value)]
    };
    let all: Vec<f64> = rows.iter().flat_map(ends).map(f64::log2).collect();
    // Whole powers of two, and at least 4 times in both directions.
    let low = all.iter().copied().fold(-2.0, f64::min).floor();
    let high = all.iter().copied().fold(2.0, f64::max).ceil();
    let x = |ratio: f64| LEFT + (ratio.log2() - low) / (high - low) * (WIDTH - LEFT - RIGHT);
    let bottom = TOP + ROW * rows.len() as f64;
    let height = bottom + 34.0;

    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {WIDTH} {height}\" width=\"{WIDTH}\" height=\"{height}\" \
         role=\"img\" font-family=\"-apple-system, 'Segoe UI', Helvetica, Arial, sans-serif\" font-size=\"13\">\n\
         <title>{title}</title>\n\
         <text x=\"0\" y=\"18\" font-size=\"16\" font-weight=\"600\" fill=\"{}\">{title}</text>\n",
        theme.text
    );
    let middle = x(1.0);
    for (anchor, at, name, color, text_at) in [
        ("end", middle - 18.0, "ratatui", theme.ratatui, middle - 30.0),
        ("start", middle + 18.0, "OpenTUI", theme.opentui, middle + 30.0),
    ] {
        writeln!(out, "<circle cx=\"{at:.1}\" cy=\"48\" r=\"5\" fill=\"{color}\"/>").unwrap();
        writeln!(
            out,
            "<text x=\"{text_at:.1}\" y=\"52.5\" text-anchor=\"{anchor}\" fill=\"{}\">{name} {word}</text>",
            theme.text
        )
        .unwrap();
    }
    for power in low as i32..=high as i32 {
        let at = x(2f64.powi(power));
        let label = if power == 0 { "same".into() } else { format!("{}×", 1 << power.unsigned_abs()) };
        let color = if power == 0 { theme.muted } else { theme.grid };
        writeln!(out, "<line x1=\"{at:.1}\" x2=\"{at:.1}\" y1=\"{TOP}\" y2=\"{bottom}\" stroke=\"{color}\"/>").unwrap();
        writeln!(
            out,
            "<text x=\"{at:.1}\" y=\"{}\" text-anchor=\"middle\" font-size=\"12\" fill=\"{}\">{label}</text>",
            TOP - 10.0,
            theme.muted
        )
        .unwrap();
    }
    for (i, (row, ratio)) in rows.iter().enumerate() {
        let y = TOP + ROW * (i as f64 + 0.5);
        let (color, clear) = match row.verdict {
            Verdict::FirstLower => (theme.opentui, true),
            Verdict::SecondLower => (theme.ratatui, true),
            Verdict::Tie | Verdict::Unknown => (theme.muted, false),
        };
        let [from, to] = ends(&(*row, *ratio)).map(x);
        writeln!(out, "<text x=\"0\" y=\"{:.1}\" fill=\"{}\">{}</text>", y + 4.5, theme.text, row.workload.label())
            .unwrap();
        writeln!(
            out,
            "<line x1=\"{from:.1}\" x2=\"{to:.1}\" y1=\"{y}\" y2=\"{y}\" stroke=\"{color}\" stroke-width=\"2\"/>"
        )
        .unwrap();
        writeln!(out, "<circle cx=\"{:.1}\" cy=\"{y}\" r=\"5\" fill=\"{color}\"/>", x(ratio.value)).unwrap();
        let label = if clear { factor(row).unwrap_or_default() } else { "tie".into() };
        // On the outer side of the dot, away from the middle line.
        let (at, anchor) = if ratio.value < 1.0 { (from - 10.0, "end") } else { (to + 10.0, "start") };
        writeln!(
            out,
            "<text x=\"{at:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\" font-size=\"12\" fill=\"{}\" stroke=\"{}\" stroke-width=\"5\" paint-order=\"stroke\">{label}</text>",
            y + 4.0,
            theme.muted, theme.page
        )
        .unwrap();
    }
    writeln!(
        out,
        "<text x=\"0\" y=\"{:.1}\" font-size=\"12\" fill=\"{}\">Dot: measured ratio. Line: 95% confidence interval. \
         Each step to the side doubles the difference.</text>\n</svg>",
        height - 8.0,
        theme.muted
    )
    .unwrap();
    out
}

#[cfg(test)]
mod tests {
    use super::replace;

    #[test]
    fn replaces_only_between_the_markers() {
        let text = "a <!-- begin:x -->old<!-- end:x --> b";
        assert_eq!(replace(text, "x", "new\n").unwrap(), "a <!-- begin:x -->\nnew\n<!-- end:x --> b");
        assert_eq!(replace(text, "y", "new").unwrap(), text);
        assert!(replace("<!-- begin:x -->", "x", "new").is_err());
    }
}
