# Benchmark report

**Question:** for the same terminal UI at the same size, how much time, CPU, memory and output do ratatui and OpenTUI for Rust need? Below, "OpenTUI" always means its Rust version.

<!-- begin:status -->
Measured on Apple M4 Pro, macOS 27.2.1, in a 120×40 terminal.
<!-- end:status -->

Lower is better in every table. The maintainers of ratatui and OpenTUI for Rust have not reviewed the entries yet, so results may still change.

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
Of 13 speed tests, OpenTUI for Rust was faster in **10** and ratatui in **3**.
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
| Libraries | ratatui 0.30.2 with crossterm 0.29.0, OpenTUI for Rust 0.9.19 |
| Machine | Apple M4 Pro (Mac16,7), 14 cores, 48 GB |
| System | macOS 27.2.1, rustc 1.100.1 (20ddd0171 2026-11-25) |
| Build | opt-level 3, fat LTO, 1 codegen unit, default CPU, system allocator, default features |
| OpenTUI native library | official prebuilt release, version 0.9.19, libopentui.a git hash 6c91dbc7e5fc |
| Terminal | 120×40 unless a table says otherwise, emulated by Alacritty's core |
| Launches | 1200 in total, 0 failed (full mode) |
| Benchmark | spec draft 1.0, commit 97803c9, seed 2026 |
| Raw data | [results/2026-12-24/m4-pro/results.json](results/2026-12-24/m4-pro/results.json) |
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
  <img alt="Chart of the time OpenTUI for Rust needs compared with ratatui, one row per test. The table below has the same data." src="docs/charts/speed-light.svg">
</picture>

Median time from the key press to the last byte of the finished screen. Startup is the time from launch to the first screen. Brackets hold the 95% confidence interval.

<!-- begin:speed-detail -->
| Test | ratatui | OpenTUI | Faster |
|---|--:|--:|---|
| Startup | **8.92 [8.58, 9.56] ms** | 14.3 [13.7, 15.2] ms | ratatui, 1.6× |
| One number changes | 0.724 [0.722, 0.726] ms | **0.257 [0.248, 0.275] ms** | OpenTUI, 2.8× |
| Every cell changes | 1.90 [1.90, 1.91] ms | **1.65 [1.65, 1.66] ms** | OpenTUI, 1.2× |
| List, 10,000 items | 0.731 [0.730, 0.732] ms | **0.485 [0.483, 0.487] ms** | OpenTUI, 1.5× |
| List, 100 items | 0.722 [0.720, 0.724] ms | **0.484 [0.483, 0.486] ms** | OpenTUI, 1.5× |
| List, 100,000 items | 0.729 [0.726, 0.733] ms | **0.488 [0.485, 0.495] ms** | OpenTUI, 1.5× |
| List with emoji and CJK | 0.731 [0.729, 0.734] ms | **0.611 [0.607, 0.614] ms** | OpenTUI, 1.2× |
| List, 2,000 keys at once | **2.05 [2.04, 2.08] ms** | 24.1 [20.2, 26.5] ms | ratatui, 12× |
| Streaming text | 0.609 [0.607, 0.612] ms | **0.357 [0.356, 0.359] ms** | OpenTUI, 1.7× |
| Streaming emoji and CJK | 0.748 [0.747, 0.750] ms | **0.465 [0.461, 0.474] ms** | OpenTUI, 1.6× |
| Streaming, 2,000 words at once | **3.39 [3.35, 3.44] ms** | 39.5 [38.8, 40.3] ms | ratatui, 12× |
| Code diff | 0.822 [0.820, 0.824] ms | **0.564 [0.562, 0.565] ms** | OpenTUI, 1.5× |
| Resize a long chat | 6.53 [6.48, 6.58] ms | **4.09 [4.06, 4.12] ms** | OpenTUI, 1.6× |
<!-- end:speed-detail -->

**Other terminal sizes:** the main tests also ran in a small and a large terminal. The winners stay the same. OpenTUI's lead in small updates grows with the size, and ratatui's lead in bursts shrinks.

<!-- begin:sizes -->
| Test | 80×24 | 120×40 | 200×60 |
|---|---|---|---|
| Startup | ratatui, 1.5× | ratatui, 1.6× | ratatui, 1.7× |
| One number changes | OpenTUI, 2.2× | OpenTUI, 2.8× | OpenTUI, 4.0× |
| Every cell changes | OpenTUI, 1.2× | OpenTUI, 1.2× | OpenTUI, 1.1× |
| List, 10,000 items | OpenTUI, 1.5× | OpenTUI, 1.5× | OpenTUI, 1.6× |
| List, 2,000 keys at once | ratatui, 15× | ratatui, 12× | ratatui, 8.9× |
| Streaming text | OpenTUI, 1.5× | OpenTUI, 1.7× | OpenTUI, 1.8× |
| Streaming, 2,000 words at once | ratatui, 14× | ratatui, 12× | ratatui, 8.0× |
<!-- end:sizes -->

**Slow cases (p95):** 95 of 100 updates were at least this fast.

<!-- begin:slow -->
| Test | ratatui | OpenTUI | Faster |
|---|--:|--:|---|
| Startup | **15.0 [13.5, 15.6] ms** | 24.5 [22.8, 25.1] ms | ratatui, 1.6× |
| One number changes | 0.805 [0.798, 0.814] ms | **0.543 [0.348, 0.636] ms** | OpenTUI, 1.5× |
| Every cell changes | 2.00 [1.99, 2.02] ms | **1.78 [1.77, 1.80] ms** | OpenTUI, 1.1× |
| List, 10,000 items | 0.797 [0.791, 0.808] ms | **0.570 [0.555, 0.586] ms** | OpenTUI, 1.4× |
| List, 100 items | 0.789 [0.782, 0.794] ms | **0.560 [0.553, 0.569] ms** | OpenTUI, 1.4× |
| List, 100,000 items | 0.808 [0.787, 0.847] ms | **0.595 [0.556, 0.676] ms** | OpenTUI, 1.4× |
| List with emoji and CJK | 0.814 [0.800, 0.831] ms | 0.719 [0.683, 0.843] ms | tie |
| Streaming text | 1.22 [1.21, 1.22] ms | **0.717 [0.711, 0.725] ms** | OpenTUI, 1.7× |
| Streaming emoji and CJK | 0.973 [0.919, 1.09] ms | 0.933 [0.918, 0.943] ms | tie |
| Code diff | 0.895 [0.888, 0.910] ms | **0.659 [0.649, 0.668] ms** | OpenTUI, 1.4× |
| Resize a long chat | 6.89 [6.87, 6.91] ms | **4.54 [4.39, 4.68] ms** | OpenTUI, 1.5× |
<!-- end:slow -->

## CPU time

Per update, or per key in the "at once" tests. For startup, it is the whole run from launch to exit.

<!-- begin:cpu -->
| Test | ratatui | OpenTUI | Less CPU |
|---|--:|--:|---|
| Startup | **7.85 [7.60, 8.15] ms** | 14.5 [13.6, 15.5] ms | ratatui, 1.9× |
| Idle | 0 [0, 0] ms | 0 [0, 0] ms | tie |
| One number changes | 717 [716, 720] µs | **242 [237, 278] µs** | OpenTUI, 3.0× |
| Every cell changes | 1888 [1881, 1896] µs | **1609 [1605, 1613] µs** | OpenTUI, 1.2× |
| List, 10,000 items | 708 [702, 711] µs | **469 [466, 471] µs** | OpenTUI, 1.5× |
| List, 100 items | 698 [693, 699] µs | **467 [466, 472] µs** | OpenTUI, 1.5× |
| List, 100,000 items | 703 [700, 712] µs | **469 [465, 474] µs** | OpenTUI, 1.5× |
| List with emoji and CJK | 709 [705, 713] µs | **594 [589, 599] µs** | OpenTUI, 1.2× |
| List, 2,000 keys at once | **0.887 [0.882, 0.900] µs** | 1.45 [1.42, 1.47] µs | ratatui, 1.6× |
| Streaming text | 625 [619, 629] µs | **371 [368, 374] µs** | OpenTUI, 1.7× |
| Streaming emoji and CJK | 755 [754, 762] µs | **483 [479, 491] µs** | OpenTUI, 1.6× |
| Streaming, 2,000 words at once | **1.55 [1.54, 1.58] µs** | 16.8 [16.5, 17.4] µs | ratatui, 11× |
| Code diff | 812 [809, 815] µs | **550 [548, 553] µs** | OpenTUI, 1.5× |
| Resize a long chat | 6471 [6422, 6504] µs | **4389 [4358, 4427] µs** | OpenTUI, 1.5× |
<!-- end:cpu -->

## Memory

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/charts/memory-dark.svg">
  <img alt="Chart of the peak memory of OpenTUI for Rust compared with ratatui's, one row per test. The table below has the same data." src="docs/charts/memory-light.svg">
</picture>

The most memory that belonged to the process alone.

<!-- begin:memory -->
| Test | ratatui | OpenTUI | Less memory |
|---|--:|--:|---|
| Startup | **2.31 [2.31, 2.32] MB** | 5.52 [5.51, 5.54] MB | ratatui, 2.4× |
| Idle | **2.31 [2.30, 2.33] MB** | 5.51 [5.46, 5.55] MB | ratatui, 2.4× |
| One number changes | **2.34 [2.32, 2.34] MB** | 5.54 [5.48, 5.66] MB | ratatui, 2.4× |
| Every cell changes | **1.87 [1.87, 1.87] MB** | 3.80 [3.78, 3.90] MB | ratatui, 2.0× |
| List, 10,000 items | 6.77 [6.75, 6.77] MB | **4.76 [4.71, 4.77] MB** | OpenTUI, 1.4× |
| List, 100 items | **2.08 [2.05, 2.10] MB** | 3.69 [3.66, 3.72] MB | ratatui, 1.8× |
| List, 100,000 items | 49.3 [49.3, 49.3] MB | **13.8 [13.8, 13.9] MB** | OpenTUI, 3.6× |
| List with emoji and CJK | 6.75 [6.69, 6.76] MB | **4.69 [4.63, 4.75] MB** | OpenTUI, 1.4× |
| List, 2,000 keys at once | 6.80 [6.77, 6.82] MB | **4.62 [4.58, 4.68] MB** | OpenTUI, 1.5× |
| Streaming text | **2.29 [2.27, 2.29] MB** | 4.84 [4.80, 4.91] MB | ratatui, 2.1× |
| Streaming emoji and CJK | **2.29 [2.28, 2.31] MB** | 4.81 [4.78, 4.88] MB | ratatui, 2.1× |
| Streaming, 2,000 words at once | **2.21 [2.19, 2.23] MB** | 8.09 [7.18, 8.63] MB | ratatui, 3.7× |
| Code diff | **2.51 [2.49, 2.53] MB** | 7.77 [7.74, 7.85] MB | ratatui, 3.1× |
| Resize a long chat | **3.23 [3.20, 3.35] MB** | 15.0 [14.9, 15.2] MB | ratatui, 4.7× |
<!-- end:memory -->

## Output

Bytes sent to the terminal per update, or per key in the "at once" tests. This matters most over slow connections such as SSH.

<!-- begin:output -->
| Test | ratatui | OpenTUI | Less output |
|---|--:|--:|---|
| Idle | 0 [0, 0] bytes | 0 [0, 0] bytes | tie |
| One number changes | **54.1 [54.1, 54.1] bytes** | 61.1 [61.1, 61.1] bytes | ratatui, 1.1× |
| Every cell changes | **31496 [31496, 31496] bytes** | 47676 [47676, 47676] bytes | ratatui, 1.5× |
| List, 10,000 items | **2800 [2800, 2800] bytes** | 4914 [4914, 4914] bytes | ratatui, 1.8× |
| List, 100 items | **2751 [2751, 2751] bytes** | 5161 [5161, 5161] bytes | ratatui, 1.9× |
| List, 100,000 items | **2800 [2800, 2800] bytes** | 4914 [4914, 4914] bytes | ratatui, 1.8× |
| List with emoji and CJK | **2931 [2931, 2931] bytes** | 5531 [5531, 5531] bytes | ratatui, 1.9× |
| List, 2,000 keys at once | **1.50 [1.50, 1.50] bytes** | 5.96 [5.96, 5.96] bytes | ratatui, 4.0× |
| Streaming text | **573 [573, 573] bytes** | 676 [676, 676] bytes | ratatui, 1.2× |
| Streaming emoji and CJK | **523 [523, 523] bytes** | 796 [796, 796] bytes | ratatui, 1.5× |
| Streaming, 2,000 words at once | **2.93 [2.93, 2.93] bytes** | 9.89 [9.89, 9.89] bytes | ratatui, 3.4× |
| Code diff | **6344 [6344, 6344] bytes** | 8583 [8583, 8583] bytes | ratatui, 1.4× |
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

- **Noise check:** in a separate, shorter run before this one, both libraries were also compared with themselves. Of 206 comparisons, 2 showed a difference that cannot be real. With 95% intervals, up to 5% are expected. See the [noise check](results/trials/2026-12-24-m4-pro/noise-check.md).
- **Same screens:** every measured update was checked cell by cell.
- **Independent review:** before the measurements, a separate AI reviewer checked entries, harness and statistics. It found, for example, that hidden rows cost OpenTUI up to 44% extra work, which was fixed.
- **Not reviewed yet** by the maintainers of ratatui or OpenTUI for Rust.
- **No affiliation:** the author has no ties to either library.

## Limits

- One machine and one operating system. On Linux the gaps, and even the winners, may differ.
- Six tests ran only at 120×40: the other list sizes, both emoji and CJK tests, the code diff and the resize.
- The Mac chose its own clock speed, often far below the maximum under this light load. The raw report shows the speeds. In the burst of words it ran OpenTUI at a clock speed about 80% higher than ratatui, so at equal speed OpenTUI would probably be further behind there.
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
cargo tui-bench run              # about 2 hours, or 10 minutes with --quick
```

`cargo tui-bench readme <results.json>` writes the charts and tables of this page, and the data of the website, from a results file. The [raw report](results/2026-12-24/m4-pro/report.md) has every metric, including the baseline.

If you publish these numbers, please name the machine, the versions and the test, for example: "On an M4 Pro, OpenTUI for Rust 0.9.19 scrolled a list of 10,000 items faster than ratatui 0.30.2."
