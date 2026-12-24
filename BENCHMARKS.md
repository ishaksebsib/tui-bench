# Benchmark report

**Question:** for the same terminal UI at the same size, how much time, CPU, memory and output do ratatui and OpenTUI need?

<!-- begin:status -->
**Early trial, not an official result:** only a few launches per test. Measured on Apple M4 Pro, macOS 27.2.1, in a 120×40 terminal. Lower is better.
<!-- end:status -->

- [Summary](#summary)
- [Setup](#setup)
- [Speed](#speed), [CPU time](#cpu-time), [memory](#memory), [output](#output)
- [Why the results look like this](#why-the-results-look-like-this)
- [How it was measured](#how-it-was-measured)
- [Can you trust it?](#can-you-trust-it)
- [Limits](#limits)
- [Reproduce it](#reproduce-it)

## Summary

<!-- begin:count -->
Of 13 speed tests, OpenTUI was faster in **10** and ratatui in **3**.
<!-- end:count -->

| If your app mostly… | Look at | Ahead in this run |
|---|---|---|
| starts, prints and exits | startup, memory | ratatui |
| shows a dashboard or monitor | one number changes, idle | OpenTUI in speed, ratatui in memory |
| browses files or logs | list, code diff | OpenTUI in speed |
| receives large bursts of input | the two "at once" tests | ratatui |
| holds very long lists in memory | list, 100,000 items | OpenTUI |

Most differences in speed are below one millisecond. A screen that refreshes 60 times per second shows a new picture every 16.7 ms, so nobody will see them. They still matter for battery life and slow machines.

## Setup

<!-- begin:setup -->
| | |
|---|---|
| Libraries | ratatui 0.30.2 with crossterm 0.29.0, OpenTUI 0.9.19 |
| Machine | Apple M4 Pro (Mac16,7), 14 cores, 48 GB |
| System | macOS 27.2.1, rustc 1.100.1 (20ddd0171 2026-11-25) |
| Build | opt-level 3, fat LTO, 1 codegen unit, default CPU, system allocator, default features |
| OpenTUI native library | official prebuilt release, version 0.9.19, libopentui.a git hash 6c91dbc7e5fc |
| Terminal | 120×40, emulated by Alacritty's core |
| Launches | 147 in total, 0 failed (quick mode) |
| Benchmark | spec draft 1.0, commit 5d9bde6, seed 20 |
| Raw data | [results/trials/2026-12-24-m4-pro/trial.json](results/trials/2026-12-24-m4-pro/trial.json) |
<!-- end:setup -->

### The tests

| Test | What happens |
|---|---|
| Startup | Launch, draw a dashboard of 20 panels, react to one key, exit |
| Idle | The dashboard is open and nothing happens |
| One number changes | A counter goes up, the rest of the dashboard stays the same |
| Every cell changes | Each cell gets a new character and a new colour |
| List | The selection moves down a long list, and every step scrolls all rows |
| Streaming text | One word per key is appended to wrapped text that follows its end |
| Code diff | A coloured diff of 2,000 lines scrolls by one line |
| Resize a long chat | A conversation of 500 messages changes between 120 and 100 columns |
| "At once" | 2,000 keys arrive together, and only the last screen counts |

## Speed

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/charts/speed-dark.svg">
  <img alt="Chart of the time OpenTUI needs compared with ratatui, one row per test. The table below has the same data." src="docs/charts/speed-light.svg">
</picture>

Median time from the key press to the last byte of the finished screen. Startup is the time from launch to the first screen. Brackets hold the 95% confidence interval.

<!-- begin:speed-detail -->
| Test | ratatui | OpenTUI | Faster |
|---|--:|--:|---|
| Startup | **10.7 [9.33, 15.2] ms** | 16.3 [14.8, 20.1] ms | ratatui, 1.5× |
| One number changes | 0.732 [0.715, 0.750] ms | **0.246 [0.235, 0.280] ms** | OpenTUI, 3.0× |
| Every cell changes | 1.90 [1.88, 1.94] ms | **1.64 [1.62, 1.65] ms** | OpenTUI, 1.2× |
| List, 10,000 items | 0.720 [0.709, 0.735] ms | **0.478 [0.469, 0.501] ms** | OpenTUI, 1.5× |
| List, 100 items | 0.719 [0.708, 0.728] ms | **0.484 [0.476, 0.489] ms** | OpenTUI, 1.5× |
| List, 100,000 items | 0.718 [0.706, 0.738] ms | **0.474 [0.463, 0.484] ms** | OpenTUI, 1.5× |
| List with emoji and CJK | 0.734 [0.720, 0.758] ms | **0.616 [0.601, 0.630] ms** | OpenTUI, 1.2× |
| List, 2,000 keys at once | **2.08 [1.96, 2.10] ms** | 22.3 [22.1, 32.5] ms | ratatui, 11× |
| Streaming text | 0.607 [0.605, 0.613] ms | **0.361 [0.358, 0.363] ms** | OpenTUI, 1.7× |
| Streaming emoji and CJK | 0.744 [0.731, 0.761] ms | **0.455 [0.450, 0.461] ms** | OpenTUI, 1.6× |
| Streaming, 2,000 words at once | **3.38 [2.87, 3.63] ms** | 39.2 [38.5, 42.3] ms | ratatui, 12× |
| Code diff | 0.828 [0.818, 0.889] ms | **0.560 [0.556, 0.563] ms** | OpenTUI, 1.5× |
| Resize a long chat | 6.51 [6.22, 6.73] ms | **4.13 [4.03, 4.17] ms** | OpenTUI, 1.6× |
<!-- end:speed-detail -->

**Slow cases (p95):** 95 of 100 updates were at least this fast.

<!-- begin:slow -->
| Test | ratatui | OpenTUI | Faster |
|---|--:|--:|---|
| Startup | **15.6 [12.0, 16.3] ms** | 23.1 [16.8, 26.2] ms | ratatui, 1.5× |
| One number changes | 0.820 [0.772, 0.850] ms | **0.360 [0.233, 0.429] ms** | OpenTUI, 2.3× |
| Every cell changes | 2.04 [1.85, 2.20] ms | **1.77 [1.73, 1.79] ms** | OpenTUI, 1.2× |
| List, 10,000 items | 0.788 [0.751, 0.838] ms | **0.578 [0.511, 0.701] ms** | OpenTUI, 1.4× |
| List, 100 items | 0.785 [0.742, 0.796] ms | **0.573 [0.485, 0.630] ms** | OpenTUI, 1.4× |
| List, 100,000 items | 0.816 [0.738, 0.838] ms | **0.535 [0.525, 0.573] ms** | OpenTUI, 1.5× |
| List with emoji and CJK | 0.796 [0.740, 0.824] ms | 0.719 [0.642, 0.834] ms | tie |
| Streaming text | 1.21 [1.16, 1.23] ms | **0.683 [0.464, 0.699] ms** | OpenTUI, 1.8× |
| Streaming emoji and CJK | 0.874 [0.838, 0.896] ms | **0.751 [0.370, 0.751] ms** | OpenTUI, 1.2× |
| Code diff | 0.947 [0.856, 1.03] ms | **0.641 [0.585, 0.715] ms** | OpenTUI, 1.5× |
| Resize a long chat | 6.90 [6.63, 7.42] ms | **4.52 [3.94, 5.17] ms** | OpenTUI, 1.5× |
<!-- end:slow -->

## CPU time

Per update, or per key in the "at once" tests. For startup, it is the whole run from launch to exit.

<!-- begin:cpu -->
| Test | ratatui | OpenTUI | Less CPU |
|---|--:|--:|---|
| Startup | **9.56 [8.22, 13.6] ms** | 17.1 [14.7, 19.2] ms | ratatui, 1.8× |
| Idle | 0 [0, 0] ms | 0 [0, 0] ms | tie |
| One number changes | 730 [695, 745] µs | **232 [213, 277] µs** | OpenTUI, 3.1× |
| Every cell changes | 1884 [1880, 1983] µs | **1606 [1573, 1619] µs** | OpenTUI, 1.2× |
| List, 10,000 items | 695 [686, 713] µs | **464 [443, 482] µs** | OpenTUI, 1.5× |
| List, 100 items | 693 [690, 723] µs | **466 [460, 503] µs** | OpenTUI, 1.5× |
| List, 100,000 items | 693 [674, 714] µs | **458 [451, 465] µs** | OpenTUI, 1.5× |
| List with emoji and CJK | 706 [698, 716] µs | **599 [599, 609] µs** | OpenTUI, 1.2× |
| List, 2,000 keys at once | **0.899 [0.848, 0.911] µs** | 1.44 [1.43, 1.47] µs | ratatui, 1.6× |
| Streaming text | 623 [597, 624] µs | **369 [358, 377] µs** | OpenTUI, 1.7× |
| Streaming emoji and CJK | 755 [713, 772] µs | **459 [453, 472] µs** | OpenTUI, 1.6× |
| Streaming, 2,000 words at once | **1.55 [1.26, 1.68] µs** | 16.9 [16.1, 17.6] µs | ratatui, 11× |
| Code diff | 816 [797, 878] µs | **545 [544, 550] µs** | OpenTUI, 1.5× |
| Resize a long chat | 6434 [6320, 6604] µs | **4422 [4335, 4617] µs** | OpenTUI, 1.5× |
<!-- end:cpu -->

## Memory

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/charts/memory-dark.svg">
  <img alt="Chart of OpenTUI's peak memory compared with ratatui's, one row per test. The table below has the same data." src="docs/charts/memory-light.svg">
</picture>

The most memory that belonged to the process alone.

<!-- begin:memory -->
| Test | ratatui | OpenTUI | Less memory |
|---|--:|--:|---|
| Startup | **2.31 [2.31, 2.33] MB** | 5.56 [5.45, 5.59] MB | ratatui, 2.4× |
| Idle | **2.29 [2.25, 2.34] MB** | 5.47 [5.47, 5.52] MB | ratatui, 2.4× |
| One number changes | **2.33 [2.28, 2.33] MB** | 5.54 [5.54, 5.58] MB | ratatui, 2.4× |
| Every cell changes | **1.85 [1.85, 1.85] MB** | 3.79 [3.70, 3.79] MB | ratatui, 2.0× |
| List, 10,000 items | 6.75 [6.66, 6.75] MB | **4.60 [4.47, 4.60] MB** | OpenTUI, 1.5× |
| List, 100 items | **2.08 [2.04, 2.13] MB** | 3.62 [3.58, 3.62] MB | ratatui, 1.7× |
| List, 100,000 items | 49.3 [49.3, 49.3] MB | **13.7 [13.7, 13.8] MB** | OpenTUI, 3.6× |
| List with emoji and CJK | 6.73 [6.65, 6.73] MB | **4.59 [4.59, 4.68] MB** | OpenTUI, 1.5× |
| List, 2,000 keys at once | 6.80 [6.71, 6.84] MB | **4.62 [4.49, 4.66] MB** | OpenTUI, 1.5× |
| Streaming text | **2.21 [2.17, 2.26] MB** | 4.33 [4.24, 4.33] MB | ratatui, 2.0× |
| Streaming emoji and CJK | **2.23 [2.23, 2.32] MB** | 4.29 [4.25, 4.43] MB | ratatui, 1.9× |
| Streaming, 2,000 words at once | **2.20 [2.20, 2.20] MB** | 7.62 [6.91, 11.1] MB | ratatui, 3.5× |
| Code diff | **2.52 [2.48, 2.52] MB** | 7.72 [7.63, 7.72] MB | ratatui, 3.1× |
| Resize a long chat | **3.23 [3.10, 3.32] MB** | 14.9 [14.9, 15.2] MB | ratatui, 4.6× |
<!-- end:memory -->

## Output

Bytes sent to the terminal per update, or per key in the "at once" tests. This matters most over slow connections such as SSH.

<!-- begin:output -->
| Test | ratatui | OpenTUI | Less output |
|---|--:|--:|---|
| Idle | 0 [0, 0] bytes | 0 [0, 0] bytes | tie |
| One number changes | **54.1 [54.1, 54.1] bytes** | 61.1 [61.1, 61.1] bytes | ratatui, 1.1× |
| Every cell changes | **31496 [31496, 31496] bytes** | 47676 [47676, 47676] bytes | ratatui, 1.5× |
| List, 10,000 items | **2739 [2739, 2739] bytes** | 4863 [4863, 4863] bytes | ratatui, 1.8× |
| List, 100 items | **2754 [2754, 2754] bytes** | 5101 [5101, 5101] bytes | ratatui, 1.9× |
| List, 100,000 items | **2739 [2739, 2739] bytes** | 4863 [4863, 4863] bytes | ratatui, 1.8× |
| List with emoji and CJK | **2883 [2883, 2883] bytes** | 5395 [5395, 5395] bytes | ratatui, 1.9× |
| List, 2,000 keys at once | **1.50 [1.50, 1.50] bytes** | 5.96 [5.96, 5.96] bytes | ratatui, 4.0× |
| Streaming text | **544 [544, 544] bytes** | 630 [630, 630] bytes | ratatui, 1.2× |
| Streaming emoji and CJK | **455 [455, 455] bytes** | 682 [682, 682] bytes | ratatui, 1.5× |
| Streaming, 2,000 words at once | **2.93 [2.93, 2.93] bytes** | 9.89 [9.89, 9.89] bytes | ratatui, 3.4× |
| Code diff | **6320 [6320, 6320] bytes** | 8554 [8554, 8554] bytes | ratatui, 1.4× |
| Resize a long chat | **4865 [4865, 4865] bytes** | 13458 [13458, 13458] bytes | ratatui, 2.8× |
<!-- end:output -->

## Why the results look like this

**Tested** means an experiment supports the explanation. **From the code** means we read it in the source but did not isolate it.

- **OpenTUI does less work for small changes** (from the code). It keeps a tree of widgets and repaints only the damaged rows. ratatui describes the whole screen again for every frame and compares it with the last one. The instruction counts in the raw report point the same way.
- **OpenTUI's startup and key bursts include waiting** (tested). It draws at most 60 times per second by default, so work can wait up to 16.7 ms for the next frame slot. macOS then wakes the program up to about 8 ms late, which we measured separately. ratatui draws whenever the app asks.
- **The burst of words is mostly real work for OpenTUI** (from the measured CPU time). Every word is its own `append` to the text view, while the ratatui entry adds all waiting words and wraps once. We do not know yet whether OpenTUI has a better way to do this.
- **ratatui needs more memory for very long lists** (from the code). Its `List` turns every item into styled text in advance. OpenTUI's `Select` formats only the visible rows.
- **OpenTUI's higher base memory** is not explained yet. Its native library also contains image, audio and video support, which may play a part.

## How it was measured

1. Each entry is a release build with the same compiler settings, and runs as a normal program in a pseudo-terminal.
2. One key is sent every 33 ms, about as fast as holding a key down. After some warm-up updates, every update is measured.
3. A separate thread timestamps the output as it arrives. A terminal emulator then checks characters, colours and cursor.
4. An update counts as finished when the **whole screen** is right, however many pieces it arrives in.
5. Every test runs in fresh processes. The order is shuffled in rounds, so that slow changes of the machine hit both libraries alike.
6. Confidence intervals come from resampling whole processes, widened for the small number of launches.
7. It is a **tie** when the interval includes "no difference", or the difference is below 5%.

The rules for fair entries are in [SPEC.md](SPEC.md#10-fairness-rules).

## Can you trust it?

- **Noise check:** both libraries were also compared with themselves. Of 206 comparisons, 2 showed a difference that cannot be real. With 95% intervals, up to 5% are expected. See the [noise check](results/trials/2026-12-24-m4-pro/noise-check.md).
- **Same screens:** every measured update was checked cell by cell.
- **Independent review:** before the measurements, a separate AI reviewer checked entries, harness and statistics. It found, for example, that hidden rows cost OpenTUI up to 44% extra work, which was fixed.
- **Not reviewed yet** by the maintainers of ratatui or OpenTUI.

## Limits

- One machine and one operating system. On Linux the gaps, and even the winners, may differ.
- One terminal size in this run, 120×40.
- The Mac chose its own clock speed, often far below the maximum under this light load. The raw report shows the speeds.
- Time ends at the pseudo-terminal. Your terminal emulator and display add their own delay.
- No test mixes key presses with other updates that happen at the same time.
- The apps are small and synthetic. Measure your own app before you choose a library for its speed.
- Versions matter: the results are only about the versions listed under [setup](#setup).

## Reproduce it

```sh
git clone https://github.com/ishaksebsib/tui-bench
cd tui-bench
nix develop                      # or: install Rust 1.88+ and run scripts/fetch-opentui.sh
cargo tui-bench check
cargo tui-bench run --quick
```

`cargo tui-bench readme <results.json>` writes the charts and tables of this page from a results file. The [raw report](results/trials/2026-12-24-m4-pro/trial.md) has every metric, including the baseline.

If you publish these numbers, please name the machine, the versions and the test, for example: "On an M4 Pro, OpenTUI 0.9.19 scrolled a list of 10,000 items faster than ratatui 0.30.2."
