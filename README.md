# tui-bench

A benchmark of Rust terminal UI libraries: [ratatui](https://ratatui.rs) against [OpenTUI for Rust](https://opentui.com/docs/bindings/rust/). Both build the same apps, and every screen is checked cell by cell.

<!-- begin:count -->
Of 13 speed tests, OpenTUI for Rust was faster in **10** and ratatui in **3**.
<!-- end:count -->

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/charts/speed-dark.svg">
  <img alt="Chart of the time OpenTUI for Rust needs compared with ratatui, one row per test. The full report has the same data as a table." src="docs/charts/speed-light.svg">
</picture>

- **OpenTUI** responds faster when the screen changes step by step.
- **ratatui** starts faster, handles bursts of input better, and usually needs less than half the memory.
- Most differences are below one millisecond, too small to see.

<!-- begin:status -->
Measured on Apple M4 Pro, macOS 27.2.1, in a 120×40 terminal.
<!-- end:status -->

The library maintainers have not reviewed the test apps yet.

**[Website](https://ishaksebsib.github.io/tui-bench/)** · [Full report](BENCHMARKS.md) · [Method](SPEC.md) · [Raw data](results)

## Run it

```sh
nix develop                      # or: install Rust 1.88+ and run scripts/fetch-opentui.sh
cargo tui-bench run --quick      # about 10 minutes, or 2 hours without --quick
```

Only tested on macOS with Apple silicon.

## Contribute

Would you write one of the apps differently? Open an issue or a pull request. The rules are in [entries](entries/README.md).
