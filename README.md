# tui-bench

A neutral performance benchmark for Rust terminal UI libraries. It compares [ratatui](https://ratatui.rs) 0.30.2 and [OpenTUI](https://opentui.com/docs/bindings/rust/) 0.9.19, with a hand-written baseline for scale.

**Status: early development. There are no official results yet.**

Every entry draws the same app. The harness runs it in a pseudo-terminal, checks every screen cell by cell, and measures it from outside.

## Run it

```sh
nix develop                      # or: install Rust 1.88+ and run scripts/fetch-opentui.sh
cargo tui-bench check            # does every entry draw the right screens?
cargo tui-bench list             # all workloads
cargo tui-bench run --quick      # a short trial of everything
cargo tui-bench run              # the full benchmark, several hours
```

Close other programs and plug the machine in first. Results go to `target/tui-bench/`. All options: `cargo tui-bench`.

Official results will come from macOS on Apple silicon. The harness has Linux code too, but nobody has run it there yet. Reports and results are welcome.

## What is measured

| | Workload | What happens |
|---|---|---|
| W1 | startup | launch, draw a dashboard, react to one key |
| W2 | idle | nothing |
| W3 | sparse | one number changes on a full dashboard |
| W4 | full | every character and colour changes |
| W5 | list | scroll through 10,000 items; also 100 and 100,000, Unicode, and a burst of keys |
| W6 | stream | words are appended to wrapped text; also Unicode, and a burst |
| W7 | diff | scroll through a coloured code diff |
| W8 | resize-chat | the window changes its width with a 500-message conversation open |

For each one: latency or time, CPU time, instructions, bytes written, and memory.

## Read more

- [SPEC.md](SPEC.md): the question, the rules, the statistics and the known limits
- [entries/README.md](entries/README.md): how to write or review an entry
- [docs/ratatui.md](docs/ratatui.md), [docs/opentui.md](docs/opentui.md): how each library is meant to be used

The author has no affiliation with either library.
