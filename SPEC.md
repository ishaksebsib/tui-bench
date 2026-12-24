# tui-bench specification

Status: **draft 0.7**, 2026-12-24. No results exist yet. Rules and expectations are written before measuring on purpose.

## 1. Question

> For the same terminal UI at the same size, how much time, CPU, memory and terminal output does each Rust TUI library need to start, react to input and redraw?

**Reader's decision:** which library to choose when performance matters.

**Out of scope:** API quality, features, documentation, and the speed of terminal emulators. These never enter a performance score.

## 2. Contestants

| Entry | Version | Role |
|---|---|---|
| `ratatui` with its crossterm backend | 0.30.2 | contestant |
| `opentui` (official crate from anomalyco/opentui) | 0.9.19 | contestant |
| `raw-ansi`, hand-written escape codes | this repo | baseline, not ranked |

`opentui_rust` is an unrelated crate and is not tested.

How each library works, and what counts as normal use, is in [docs/ratatui.md](docs/ratatui.md) and [docs/opentui.md](docs/opentui.md).

## 3. Workloads

All entries build the same app from the same shared data. In the basic suite, each keypress causes exactly one state change.

### Basic suite

| ID | Workload | What happens | Real-world example |
|---|---|---|---|
| W1 | `startup` | Launch, draw the dashboard, accept a key, exit | opening a CLI tool |
| W2 | `idle` | The dashboard is left alone for 10 s | a tool left open all day |
| W3 | `sparse` | One counter changes on a full dashboard | clock, status line |
| W4 | `full` | Every cell changes text and colour | switching views |
| W5 | `list` | Selection moves through a long list | file picker, log browser |
| W6 | `stream` | Words are appended to wrapped text that follows the bottom | chat, build log |

### Agent suite

What a coding agent's interface needs. The numbers are starting values, and feasibility has not been checked yet.

| ID | Workload | What happens | Starting numbers |
|---|---|---|---|
| W7 | `diff` | A coloured code diff is scrolled one line per key | 2,000 lines, 30 keys/s |
| W8 | `resize-chat` | The width changes with a long conversation open | 500 messages, 120 ↔ 100 columns, 4 resizes/s |

- The agent suite runs at 120×40 only, apart from the width change in W8.
- No AI model is called. Every entry replays the same recorded messages.
- Colours for code and diffs are computed in advance and shared, so the result measures rendering, not a Markdown parser or syntax highlighter. Built-in Markdown and highlighting may be compared later in a separate table.

### Sizes and text

**Screen sizes:** 80×24, 120×40 (primary) and 200×60.
**List lengths:** 10,000 (primary) everywhere; 100 and 100,000 at 120×40 only.
**Text:** ASCII is primary. A Unicode set (CJK, emoji, combining marks) runs at 120×40 only and is reported separately.

### Shared app rules

- **Colours:** one fixed palette. Plain text and backgrounds use the terminal's default colours, accents use the same 24-bit values in every entry. `COLORTERM=truecolor` is set and `NO_COLOR` is unset.
- **Cursor** hidden. **Mouse and keyboard modes** stay at each library's default.
- **W1 to W3** share one dashboard: 5 × 4 bordered panels with centred titles, up to 13 lines each. `crates/shared` defines its text, colours and exact screen. Each entry builds the dashboard from its library's normal widgets, not one hand-painted grid.
- **W4:** a fixed character and colour pattern in which every cell changes each step, drawn with each library's documented custom-widget API.
- **W5:** the selection stays centred, so once past the first half page every step scrolls the whole list. OpenTUI's `Select` always does this; ratatui matches it with `scroll_padding`. Measured steps start past that point. The list is built once and kept.
- **W6:** greedy word wrap, no hyphenation, and no text ending in a newline, because the libraries show that last empty row differently. OpenTUI uses `Code` with `wrap`, `follow` and `append`. ratatui uses `textwrap` and passes visible rows to `Paragraph`, as a ratatui maintainer recommends for long text.

**Feasibility check, 2026-12-24:** the W5 and W6 designs above drew identical text in both libraries at all three sizes, for 300 list steps and 1,500 stream steps per size. It used in-memory test backends and ASCII text, and did not compare colours, trailing spaces or the end of the list.

## 4. Metrics

| Metric | Definition | Reported as |
|---|---|---|
| Input latency | key written to the PTY → last byte of the first correct frame read | p50, p95, p99 |
| CPU per update | user + system CPU time of the process ÷ updates | median |
| Instructions per update | CPU instructions of the process ÷ updates, where the system counts them (macOS) | median |
| Output | bytes read from the PTY per update | median |
| Peak memory | peak resident memory of the process | median |
| CPU, launch to exit | user + system CPU time of a whole `startup` run | median |
| First frame | process spawn → first correct screen | median, p95 |
| Input ready | process spawn → first key visibly handled | median, p95 |
| Burst completion | first key of a burst written → correct final screen | median |
| Idle CPU and output | CPU time and bytes over 10 s with no input, starting 6 s after launch | median |

**Input ready** includes OpenTUI's 60 FPS cap: the key is sent right after the first frame, so its effect waits for the next frame slot. The trials showed about 20 ms for this. It counts, and the report names it.

**CPU time depends on clock speed.** In paced mode the trial Mac ran every entry at about 1.6 GHz, because the load is light. That is realistic, but it varies. The report therefore shows the average clock speed, and instructions as a steadier second view. Instructions are not a replacement for time.

Binary size and clean build time are listed separately as information, not performance.

## 5. Two tracks

- **Track A, end to end (official).** Each entry is a normal program. The harness runs it in a PTY and measures from outside, the same way for everyone.
- **Track B, in process (diagnostic).** Times one frame without a PTY or frame scheduling. It explains Track A results and is never ranked.

Results from the two tracks never share a table.

## 6. Correctness

1. The harness replays each entry's output through a terminal emulator core into a virtual screen.
2. The screen must match the expected characters, colours and attributes for that step.
3. A frame is complete when the **screen** is correct. Counting reads or looking for synchronized-output markers is not allowed: a large ratatui frame arrives in many writes without markers.
4. A thread that does nothing else reads the output and timestamps it before it is parsed, so parsing cost does not affect timing.
5. The harness answers terminal queries identically for every entry, using the emulator core. Unanswered, OpenTUI's default startup can wait up to 250 ms.
6. Every run has a timeout. A frozen, crashed or wrong run is published as failed, never dropped or silently retried.

## 7. Environment

- **Official platform for version 1: macOS on Apple silicon.** Results are labelled with the exact Mac model and macOS version.
- **Linux is supported, and results are welcome from contributors.** The harness and entries must build and run on x86_64 Linux. Each contributed result names its machine and who ran it.
- **Results from different machines never share a table or a ranking.** Compare libraries within one machine only.
- **CI:** builds entries and checks correctness on macOS and Linux. It never publishes timings.
- **Recorded with every run:** CPU, RAM, OS and kernel, Rust version, lockfile hash, build flags, native library version and checksum, commit, date.

**Before a run on macOS:** plugged in, Low Power Mode off, other apps closed, display awake. macOS does not let us fix the CPU speed or reliably choose cores, so shuffled order and repeated processes carry more weight.

**Before a run on Linux:** bare metal, `performance` governor, boost off, reserved cores. Any setting that was not possible is reported.

**Noise check, every platform:** one entry is also run as if it were two contestants. If the harness finds a difference between them, the run is too noisy to publish.

Trials on 2026-12-24 (W3, 120×40): with 3 launches this check failed for latency p95 and p99. With 10 launches it passed for every metric.

## 8. Build

- Same pinned Rust toolchain, system allocator and target CPU for every entry.
- Same Cargo profile: `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`.
- Default crate features, unless a workload needs one that the library's docs recommend.
- Native code that Cargo does not compile keeps its official release build, and the results say so.

## 9. Measurement

1. Build everything first, launch each binary once to warm the disk cache, then measure.
2. Each entry × workload runs in **10 fresh processes** at 120×40 and **5** at the other sizes. `startup` uses 100 and 50.
3. Order is shuffled in blocks with a recorded seed, so slow drift hits every entry equally.
4. Every raw sample is stored. Outliers are reported, not removed.
5. Processes, not updates, are the independent samples when computing confidence intervals.

**Paced mode** (W3 to W7, the main results). One key every 33 ms: 50 warm-up updates, then 300 measured. OpenTUI draws at most once per 16.7 ms by default and ratatui has no cap, so this spacing lets both draw every update without the cap entering the result. Every intermediate screen must appear.

**Burst mode** (W5 and W6). 2,000 keys sent as fast as the PTY accepts them. Both entries may merge queued updates into fewer frames, and only the final screen is checked. The number of frames drawn is reported.

**Resize mode** (W8). 10 warm-up resizes, then 100 measured, timed from the resize to the correct screen.

**Tie rule:** two entries tie if the 95% confidence interval of their ratio includes 1, or if they differ by less than 5%.

Run counts are starting values. A pilot may raise them, but only before official results are produced.

## 10. Fairness rules

1. Code follows each library's official docs and examples. Its maintainers should recognise it as normal use.
2. **Standard** entries use default settings and public APIs. **Tuned** entries may change settings, must explain each change, and are listed separately.
3. No detecting the benchmark, precomputed frames, skipped updates, or bypassing the library's own renderer.
4. Default frame scheduling stays on in Standard. OpenTUI keeps its 60 FPS cap, also because raising it can freeze the app ([opentui#2331](https://github.com/anomalyco/opentui/issues/2331)).
5. Each library's maintainers are invited to review their entry before the first publication.
6. Losing results are published like winning ones.
7. Affiliations with any contestant are disclosed. The author has none with ratatui or OpenTUI (stated 2026-12-24).

## 11. Reporting

- Absolute values first, ratios second. Bars start at zero and show 95% intervals.
- One table per workload. **No overall score** in version 1, because weights would be our opinion.
- Every claim names the machine, versions and workload. "Up to N× faster" is not used.
- Raw JSON for every run is committed under `results/<date>/<machine>/`.

## 12. Versioning

Any change to a workload, metric or rule raises the spec version. Results from different spec versions are never compared.

## 13. Expectations before measuring

Written 2026-12-24, before any measurement for this spec. These are guesses to be tested, not claims.

| Workload | Expectation | Reason |
|---|---|---|
| W1 | ratatui uses less memory and starts faster | OpenTUI links a larger native library and exchanges more terminal setup |
| W3 | OpenTUI uses less CPU per update | it repaints only damaged rows; ratatui rebuilds and compares the whole screen |
| W4 | no clear prediction | both must touch every cell |
| W5 | similar CPU | both format only visible rows |
| W6 | no clear prediction | OpenTUI wraps natively; the ratatui entry wraps in app code |
| W7 and W8 | to be written before the first agent run | feasibility comes first |
| Burst | OpenTUI draws fewer frames | it merges on a 60 FPS schedule; ratatui merges only what is already queued |

Known before writing this: one exploratory ratatui micro-benchmark (120×40) in which changing 1 row or all 40 rows took similar time.

## 14. Known limitations

- One machine and one operating system at first. Rankings on Linux may differ.
- macOS manages CPU speed and core choice itself, so small differences will often be ties.
- A macOS PTY accepted only about 1 KiB per write in our checks, so large frames include more operating system cost.
- Two libraries, chosen by the author, do not represent all Rust TUI libraries.
- Latency stops at the PTY. What a person sees also depends on their terminal and display.
- Synthetic apps are simpler than real ones.

## 15. Publication checklist

"Designed" means this spec requires it but nothing has proved it yet.

| Question | Today | Still needed |
|---|---|---|
| Can I say in one sentence what question this answers? | **Yes** | See section 1 |
| Does every contestant do the same, verified work? | **Partly** | Text matches for W5 and W6. Check W1 to W4, the agent suite, colours and Unicode in the harness |
| Can a stranger reproduce it with one command? | **No** | Harness, pinned native library in the Nix flake, one run command |
| Are raw data, versions and hardware public? | **Designed** | Versions are pinned; no results yet |
| Is variation shown, not just one number? | **Designed** | Section 9, implemented in the report |
| Are results that hurt my favourite included? | **Designed** | Rule 10.6, applied at publication |
| Did contestants get a chance to object? | **No** | Ask both maintainer teams to review their entry |
| Are the limitations easy to find? | **Yes** | See section 14; repeat them on the results page |

**Not ready to publish.** Also missing: a repository license.

## 16. Open decisions

1. CPU time and peak memory are read differently on macOS and Linux. The Linux code has not been run yet.
2. Would OpenTUI's maintainers accept `Code` for wrapped plain text, and a fixed theme? A fixed theme skips the colour query at startup.
3. Does [opentui#2331](https://github.com/anomalyco/opentui/issues/2331) occur on Linux at the default 60 FPS?
