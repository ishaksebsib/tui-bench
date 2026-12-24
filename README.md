# tui-bench

How fast are Rust's terminal UI libraries? This benchmark builds the same apps with [ratatui](https://ratatui.rs) and [OpenTUI](https://opentui.com/docs/bindings/rust/), checks that they draw exactly the same screen, and measures speed, CPU time, memory and output.

## Results

<!-- begin:status -->
Measured on Apple M4 Pro, macOS 27.2.1, in a 120×40 terminal. Lower is better.
<!-- end:status -->

The maintainers of ratatui and OpenTUI have not reviewed the entries yet, so results may still change.

<!-- begin:count -->
Of 13 speed tests, OpenTUI was faster in **10** and ratatui in **3**.
<!-- end:count -->

The winners were the same in a small (80×24) and a large (200×60) terminal, where the main tests also ran.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/charts/speed-dark.svg">
  <img alt="Chart of the time OpenTUI needs compared with ratatui, one row per test. The table below has the same data." src="docs/charts/speed-light.svg">
</picture>

- **OpenTUI** responds faster and uses less CPU when the screen changes step by step: single values, lists, diffs, streaming text and resizing.
- **ratatui** starts faster, copes better with thousands of inputs at once, and usually needs less than half the memory.
- **Most differences are below one millisecond**, too small to see. Startup, bursts and memory are the ones you are most likely to notice.

<details>
<summary><b>Speed in numbers</b></summary>

<!-- begin:speed -->
| Test | ratatui | OpenTUI | Faster |
|---|--:|--:|---|
| Startup | **8.92 ms** | 14.3 ms | ratatui, 1.6× |
| One number changes | 0.724 ms | **0.257 ms** | OpenTUI, 2.8× |
| Every cell changes | 1.90 ms | **1.65 ms** | OpenTUI, 1.2× |
| List, 10,000 items | 0.731 ms | **0.485 ms** | OpenTUI, 1.5× |
| List, 100 items | 0.722 ms | **0.484 ms** | OpenTUI, 1.5× |
| List, 100,000 items | 0.729 ms | **0.488 ms** | OpenTUI, 1.5× |
| List with emoji and CJK | 0.731 ms | **0.611 ms** | OpenTUI, 1.2× |
| List, 2,000 keys at once | **2.05 ms** | 24.1 ms | ratatui, 12× |
| Streaming text | 0.609 ms | **0.357 ms** | OpenTUI, 1.7× |
| Streaming emoji and CJK | 0.748 ms | **0.465 ms** | OpenTUI, 1.6× |
| Streaming, 2,000 words at once | **3.39 ms** | 39.5 ms | ratatui, 12× |
| Code diff | 0.822 ms | **0.564 ms** | OpenTUI, 1.5× |
| Resize a long chat | 6.53 ms | **4.09 ms** | OpenTUI, 1.6× |
<!-- end:speed -->

Median time from a key press to the finished screen. Startup is the time to the first screen, and the "at once" tests are the time to the last one.

</details>

There is no overall score, because the winner would depend on how much weight speed, memory and output get.

**[Full report](BENCHMARKS.md)**: CPU, memory, slow cases, confidence intervals, explanations and limits.

## How it works

1. Every library has an [entry](entries): a normal program, written the way that library's documentation recommends.
2. The harness runs each entry in a pseudo-terminal and sends it real key presses.
3. A terminal emulator checks **every cell of every screen**. A wrong or missing screen fails the run.
4. Each test runs in several fresh processes, in random order. Differences within the noise count as ties.

`raw-ansi`, a small program without any library, serves as a baseline.

## Run it yourself

```sh
nix develop                      # or: install Rust 1.88+ and run scripts/fetch-opentui.sh
cargo tui-bench check            # does every entry draw the right screens?
cargo tui-bench run --quick      # a trial, about 10 minutes
cargo tui-bench run              # the full benchmark, about 2 hours
```

Plug the machine in and close other programs first. Results go to `target/tui-bench/`.

So far this has only run on macOS with Apple silicon. The Linux code is untested, and reports from Linux are welcome.

## Contributing

Is an entry not how you would write it? Maintainers and users of both libraries are invited to open an issue or a pull request. Start with the [rules for entries](entries/README.md).

- [SPEC.md](SPEC.md): the question, workloads, fairness rules and statistics
- [docs/ratatui.md](docs/ratatui.md) and [docs/opentui.md](docs/opentui.md): how each library works and is meant to be used
- [results](results): raw data of every published run

The author has no affiliation with either library.

## License

[MIT](LICENSE). The benchmarked libraries have their own licenses.
