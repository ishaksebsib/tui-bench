# tui-bench

A neutral performance benchmark for Rust terminal UI libraries. It compares [ratatui](https://ratatui.rs) 0.30.2 and [OpenTUI](https://opentui.com/docs/bindings/rust/) 0.9.19, with a hand-written baseline for scale.

**Status: early development. There are no official results yet.**

Every entry draws the same app. The harness runs it in a pseudo-terminal, checks every screen cell by cell, and measures it from outside.

## Run it

```sh
nix develop                      # or: install Rust 1.88+ and run scripts/fetch-opentui.sh
cargo tui-bench check            # does every entry draw the right screens?
cargo tui-bench run --quick      # a short trial, about 2 minutes
cargo tui-bench run              # the full benchmark
```

Close other programs and plug the machine in first. Results go to `target/tui-bench/`. All options: `cargo tui-bench`.

Official results will come from macOS on Apple silicon. The harness has Linux code too, but nobody has run it there yet. Reports and results are welcome.

## What is measured

| Workload | Status |
|---|---|
| startup, idle, sparse update | works |
| full update, long list, streaming text | planned |
| agent suite: diffs, resizing | planned |

## Read more

- [SPEC.md](SPEC.md): the question, the rules, the statistics and the known limits
- [entries/README.md](entries/README.md): how to write or review an entry
- [docs/ratatui.md](docs/ratatui.md), [docs/opentui.md](docs/opentui.md): how each library is meant to be used

The author has no affiliation with either library.
