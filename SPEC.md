# tui-bench specification

Status: **draft 1.0**, 2026-12-24. First full run: [results](results/README.md).

## 1. Question

> For the same terminal UI at the same size, how much time, CPU, memory and terminal output does each Rust TUI library need to start, react to input and redraw?

**Reader's decision:** which library to choose when performance matters.

**Out of scope:** API quality, features, documentation, and the speed of terminal emulators. These never enter a performance score.

## 2. Contestants

| Entry | Version | Role |
|---|---|---|
| `ratatui` with its crossterm backend | 0.30.2 | contestant |
| OpenTUI for Rust: `opentui` (official crate from anomalyco/opentui) | 0.9.19 | contestant |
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

What a coding agent's interface needs. The numbers are starting values.

| ID | Workload | What happens | Starting numbers |
|---|---|---|---|
| W7 | `diff` | A coloured code diff is scrolled one line per key | 2,000 lines, 30 keys/s |
| W8 | `resize-chat` | The width changes with a long conversation open | 500 messages, 120 ↔ 100 columns, 4 resizes/s |

- The agent suite runs at 120×40 only, apart from the width change in W8.
- No AI model is called. Every entry replays the same recorded messages.
- Colours for code and diffs are computed in advance and shared, so the result measures rendering, not a Markdown parser or syntax highlighter. Built-in Markdown and highlighting may be compared later in a separate table.
- Both entries avoid repeated work the way their library recommends for long transcripts. ratatui wraps finished messages once per width. OpenTUI uses its list layout mode, which does not lay out unchanged messages again.

### Sizes and text

**Screen sizes:** 80×24, 120×40 (primary) and 200×60.
**List lengths:** 10,000 (primary) everywhere; 100 and 100,000 at 120×40 only.
**Text:** ASCII is primary. A Unicode set (single CJK characters, emoji of one code point, combining accents) runs at 120×40 only and is reported separately.

### Shared app rules

- **Colours:** one fixed palette. Plain text and backgrounds use the terminal's default colours, accents use the same 24-bit values in every entry. `COLORTERM=truecolor` is set and `NO_COLOR` is unset.
- **Cursor** hidden, except in the chat (W8), where it stands at the start of the input box. **Mouse and keyboard modes** stay at each library's default.
- **W1 to W3** share one dashboard: 5 × 4 bordered panels with centred titles, up to 13 lines each. `crates/shared` defines its text, colours and exact screen. Each entry builds the dashboard from its library's normal widgets, not one hand-painted grid. Panels hold only the rows that fit. A review on 2026-12-24 found that hidden rows cost OpenTUI 24% to 44% more instructions per update and ratatui 1% to 5%.
- **W4:** a fixed pattern in which every cell gets a new character and a new colour each step, with colours in runs of four cells, drawn with each library's documented custom-widget API.
- **W5:** the selection stays centred, so once past the first half page every step scrolls the whole list. OpenTUI's `Select` always does this. The ratatui entry sets the public offset of `ListState`, because `scroll_padding` is one row off when scrolling up at even heights. Measured steps start past that point. The list is built once and kept.
- **W6:** greedy word wrap, no hyphenation, and no text ending in a newline, because the libraries show that last empty row differently. OpenTUI uses `Code` with `wrap`, `follow` and `append`. ratatui uses `textwrap` and passes visible rows to `Paragraph`, as a ratatui maintainer recommends for long text.

**Feasibility check, 2026-12-24:** the W5 and W6 designs above drew identical text in both libraries at all three sizes, for 300 list steps and 1,500 stream steps per size. It used in-memory test backends and ASCII text, and did not compare colours, trailing spaces, scrolling up or the end of the list. The harness now checks all of these.

## 4. Metrics

| Metric | Definition | Reported as |
|---|---|---|
| Input latency | key written to the PTY → last byte of the first correct frame read | p50, p95, p99 |
| CPU per update | user + system CPU time of the process ÷ updates | median |
| Instructions per update | CPU instructions of the process ÷ updates, where the system counts them (macOS) | median |
| Output | bytes read from the PTY per update | median |
| Peak memory, private | the most memory that ever belonged to the process alone (macOS: physical footprint) | median |
| Peak memory, resident | peak resident memory, which can include system pages shared with other programs | median |
| CPU, launch to exit | user + system CPU time of a whole `startup` run | median |
| First frame | process spawn → first correct screen | median, p95 |
| Input ready | process spawn → first key visibly handled | median, p95 |
| Burst completion | first key of a burst written → correct final screen | median |
| Idle CPU and output | CPU time and bytes over 10 s with no input, starting 6 s after launch | median |

**Input ready** includes OpenTUI's 60 FPS cap: the key is sent right after the first frame, so its effect waits for the next frame slot. The trials showed about 20 ms for this. It counts, and the report names it.

**macOS wakes waiting programs late.** In a separate test on 2026-12-24, `select` with a timeout of 16 ms returned about 8 ms late, and shorter timeouts about 50% late. A library that waits for a frame slot pays for this, and one that draws at once does not. Linux may behave differently.

**Latency and CPU time depend on clock speed.** In paced mode the trial Mac ran every entry at 1 to 1.7 GHz, because the load is light. That is realistic, but it varies: with one busy program in the background the same entries ran at about 4 GHz and responded five times faster. The report therefore shows the clock speed, warns when it differs between contestants, and adds instructions as a steadier second view. Instructions are not a replacement for time, because some take longer than others.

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
6. Every run has a timeout. A frozen, crashed or wrong run is published as failed, never dropped or silently retried. A table with failed launches says so and names no winner.

## 7. Environment

- **Official platform for version 1: macOS on Apple silicon.** Results are labelled with the exact Mac model and macOS version.
- **Linux is supported, and results are welcome from contributors.** The harness and entries must build and run on x86_64 Linux. Each contributed result names its machine and who ran it.
- **Results from different machines never share a table or a ranking.** Compare libraries within one machine only.
- **CI:** builds entries and checks correctness on macOS and Linux. It never publishes timings.
- **Recorded with every run:** CPU, RAM, OS and kernel, Rust version, lockfile hash, build flags, native library version and checksum, commit, date.

**Before a run on macOS:** plugged in, Low Power Mode off, other apps closed, display awake. macOS does not let us fix the CPU speed or reliably choose cores, so shuffled order and repeated processes carry more weight.

**Before a run on Linux:** bare metal, `performance` governor, boost off, reserved cores. Any setting that was not possible is reported.

**Noise check, every platform:** each contestant is also run as if it were two. With 95% intervals, a few false differences are expected by chance. If more than 5% of the comparisons show one, the run is too noisy to publish.

Trials on 2026-12-24 (W3, 120×40): with 3 launches this check failed for latency p95 and p99. With 10 launches it passed for every metric. After the correction for few launches, a check of both libraries on all workloads (3 launches, 196 runs) found 2 false differences in 206 comparisons, or 1%.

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
5. Processes, not updates, are the independent samples when computing confidence intervals. Percentiles come from resampling whole processes 2,000 times. The interval is then widened with the t distribution, because resampling few processes understates how much they vary.

**Paced mode** (W3 to W7, the main results). One key every 33 ms: 50 warm-up updates, then 300 measured. OpenTUI draws at most once per 16.7 ms by default and ratatui has no cap, so this spacing lets both draw every update without the cap entering the result. Every intermediate screen must appear. When a screen is late, the next key waits for it, and the slow update is measured and counted as late.

**Burst mode** (W5 and W6). 2,000 keys sent as fast as the PTY accepts them. Both entries may merge queued updates into fewer frames, and only the final screen is checked. The time until that screen, the CPU cost and the bytes written are reported. OpenTUI merges by design. The ratatui entry first handles every key that is already waiting, then draws.

**Resize mode** (W8). 10 warm-up resizes, then 100 measured, one every 250 ms, timed from the resize to the correct screen.

**Tie rule:** two entries tie if the 95% confidence interval of their ratio includes 1, or if they differ by less than 5%. For CPU while idle, differences up to 1 ms per 10 s are also a tie.

Run counts are starting values. A pilot may raise them, but only before official results are produced.

## 10. Fairness rules

1. Code follows each library's official docs and examples. Its maintainers should recognise it as normal use.
2. **Standard** entries use default settings and public APIs. **Tuned** entries may change settings, must explain each change, and are listed separately.
3. No detecting the benchmark, precomputed frames, skipped updates, or bypassing the library's own renderer.
4. Default frame scheduling stays on in Standard. OpenTUI keeps its 60 FPS cap, also because raising it can freeze the app ([opentui#2331](https://github.com/anomalyco/opentui/issues/2331)).
5. Each library's maintainers are invited to review their entry before the first publication.
6. Losing results are published like winning ones.
7. Affiliations with any contestant are disclosed. The author has none with ratatui or OpenTUI for Rust (stated 2026-12-24).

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
| Burst | OpenTUI draws fewer frames | it merges on a 60 FPS schedule; ratatui merges only what is already queued |

Known before writing this: one exploratory ratatui micro-benchmark (120×40) in which changing 1 row or all 40 rows took similar time.

## 14. Known limitations

- One machine and one operating system at first. Rankings on Linux may differ.
- macOS manages CPU speed and core choice itself, so small differences will often be ties.
- A macOS PTY accepted only about 1 KiB per write in our checks, so large frames include more operating system cost.
- Two libraries, chosen by the author, do not represent all Rust TUI libraries.
- Latency stops at the PTY. What a person sees also depends on their terminal and display.
- Synthetic apps are simpler than real ones.
- The `raw-ansi` baseline is simple, not optimal. A library can beat it where clever work pays off.

## 15. Publication checklist

"Designed" means this spec requires it but nothing has proved it yet.

| Question | Today | Still needed |
|---|---|---|
| Can I say in one sentence what question this answers? | **Yes** | See section 1 |
| Does every contestant do the same, verified work? | **Partly** | The harness checks every workload in a real terminal emulator. Maintainers have not confirmed that the code is normal use |
| Can a stranger reproduce it with one command? | **Yes, on macOS** | `cargo tui-bench run`. Linux is untested |
| Are raw data, versions and hardware public? | **Yes** | See [results](results/README.md) |
| Is variation shown, not just one number? | **Yes** | 95% intervals in every table |
| Are results that hurt my favourite included? | **Yes** | The report shows every test and metric |
| Did contestants get a chance to object? | **No** | Ask both maintainer teams to review their entry |
| Are the limitations easy to find? | **Yes** | See section 14; repeat them on the results page |

**Still missing before a release:** the maintainer reviews above.

## 16. Open decisions

1. CPU time and peak memory are read differently on macOS and Linux. The Linux code has not been run yet.
2. Would OpenTUI's maintainers accept `Code` for wrapped plain text, and a fixed theme? A fixed theme skips the colour query at startup.
3. In the W6 burst, each word reaches OpenTUI's text view as its own `append`, while the ratatui entry wraps all waiting words at once. Is there a better way that OpenTUI's maintainers would recommend?
4. Does [opentui#2331](https://github.com/anomalyco/opentui/issues/2331) occur on Linux at the default 60 FPS?
