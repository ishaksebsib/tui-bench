# Entries

An entry is a normal terminal program that shows the benchmark's apps. The harness runs it in a pseudo-terminal and measures it from outside. The rules come from [SPEC.md](../SPEC.md), sections 3 and 10.

## The contract

`entry-<name> <app>` draws the app at the terminal's own size. `shared::App::from_args()` reads the command line. The module docs in `crates/shared/src` describe each screen, and `expected()` there is the exact answer: same characters, same colours.

| App | Command line | Keys |
|---|---|---|
| dashboard | `dashboard` | space: the counter goes up by one |
| full | `full` | space: every cell changes |
| list | `list <items> ascii\|unicode` | `j`: select the next item, `k`: the previous one |
| stream | `stream ascii\|unicode` | space: append the next chunk |
| diff | `diff` | space: scroll down one line |
| chat | `chat` | none; it only reacts to a new terminal size |

- **Ctrl+Q** leaves every app, restores the terminal and exits with code 0.
- While nothing happens, do nothing: no timers and no polling.
- The terminal's cursor is hidden, except in the chat, where it stands at the start of the input box.
- **Frames.** In dashboard, full and diff, each key gets its own frame. In list and stream, whatever is already waiting may be merged into one frame, but never wait for more.

Take all text and colours from `shared`. Do not use `expected()` or `text::wrap` in the app itself. They are the answer key, for tests only. The baseline is an exception: it has no library that could wrap text.

## What counts as fair

- Write the code the way the library's documentation and official examples do. Its maintainers should call it normal use.
- Use the library's own layout, border, list, text and scrolling widgets where it has them.
- Keep the library's default settings and features. Explain any exception in a comment.
- Do not carry invisible work: for example, create only the rows of a dashboard panel that fit. A review found that hidden rows cost one library up to 44% more work per update.
- No precomputed frames, no skipped updates, no writing around the library.
- Do not print anything or measure anything. That is the harness's job.

How each library is meant to be used: [docs/ratatui.md](../docs/ratatui.md), [docs/opentui.md](../docs/opentui.md).

## Checks

Each entry has tests that draw every app without a terminal and compare it with `expected()` at 80x24, 120x40 and 200x60. The harness then checks characters, colours and the cursor in a real pseudo-terminal:

```sh
cargo tui-bench check
```
