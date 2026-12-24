# Entries

An entry is a normal terminal program that shows one of the benchmark's apps. The harness runs it in a pseudo-terminal and measures it from outside. The rules come from [SPEC.md](../SPEC.md), sections 3 and 10.

## The contract

```text
entry-<name> dashboard
```

1. Draw the screen that `shared::dashboard::expected(cols, rows, 0)` describes, using the terminal's own size.
2. On each `shared::KEY_STEP`, advance one step and show it. After `n` steps the screen equals `expected(cols, rows, n)`: same characters, same colours.
3. On `shared::KEY_QUIT`, restore the terminal and exit with code 0.
4. While nothing happens, do nothing: no timers and no polling.

Take all text and colours from `shared`. Do not read `expected()` in the app itself. It is the answer key, for tests only.

## What counts as fair

- Write the code the way the library's documentation and official examples do. Its maintainers should call it normal use.
- Build the dashboard from the library's own layout, border and text widgets.
- Keep the library's default settings and features. Explain any exception in a comment.
- No precomputed frames, no skipped updates, no writing around the library.
- Do not print anything or measure anything. That is the harness's job.

How each library is meant to be used: [docs/ratatui.md](../docs/ratatui.md), [docs/opentui.md](../docs/opentui.md).

## Checks

Each entry has a test that draws the app without a terminal and compares its text with `expected()` at 80x24, 120x40 and 200x60. The harness then checks characters and colours in a real pseudo-terminal:

```sh
cargo tui-bench check
```
