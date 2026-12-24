# Ratatui 0.30.2: how to benchmark it fairly

This guide is for someone new to Ratatui who has to write a benchmark app its maintainers would accept as fair. It covers correct use only: no timings, no ranking.

**How to read the claims.** Source links point at the `ratatui-v0.30.2` tag or the exact crate version. **Observed** means we ran it on macOS arm64 (see [What was compiled and run](#what-was-compiled-and-run)). **Unverified** means we could not confirm it.

## 1. At a glance

| | |
|---|---|
| Version | `ratatui` 0.30.2, the newest stable release on 2026-12-24 ([crates.io][cratesio]) |
| Released | 2026-06-19 ([changelog][changelog]) |
| License | MIT |
| Renderer language | Rust; the Ratatui crates set `unsafe_code = "forbid"` ([Cargo.toml][ws-cargo]) |
| Default backend | crossterm 0.29 |
| Minimum Rust | 1.88.0, edition 2024 ([crates.io][cratesio]) |

**Architecture.** Ratatui is a library, not a framework. Your code owns the event loop and calls `terminal.draw(...)` when it wants a frame. Each call rebuilds the whole UI in an in-memory grid of cells, compares it with the previous grid, and writes only the changed cells. Input does not go through Ratatui: you read it from the backend library, crossterm.

The project is split into crates: `ratatui-core` 0.1.2 (buffers, layout, terminal), `ratatui-widgets` 0.3.2 and `ratatui-crossterm` 0.1.2. The `ratatui` crate ties them together.

## 2. How it works: from state change to bytes

One `terminal.draw(|frame| ...)` call does this, all on the calling thread ([render.rs L189-L205][render-try], [L288-L320][render-apply]):

1. **Check the size.** `autoresize()` asks the OS for the terminal size on every draw ([resize.rs L64][resize]). crossterm opens `/dev/tty` for this each time and falls back to stdout ([crossterm unix.rs L86-L96][ct-size]).
2. **Run your closure.** Widgets write into the current `Buffer`. The buffer starts blank, so you must draw everything, not only what changed.
3. **Diff and encode.** Ratatui walks every cell of both buffers and passes only the changed ones to the backend ([buffers.rs L97][buffers-flush], [diff.rs L89][diff]). The backend writes cursor moves, colours and text ([ratatui-crossterm L232-L292][ct-draw]).
4. **Set the cursor.** Hidden, unless you called `frame.set_cursor_position`.
5. **Swap buffers** and blank the next one ([buffers.rs L121][buffers-swap]).
6. **Flush** the backend.

| Question | Answer |
|---|---|
| Who owns the event loop? | You do |
| Immediate or retained? | Immediate: the UI is described again every frame. The previous *cell grid* is kept, for the diff |
| Layout | A constraint solver. Results are cached per thread, 500 entries by default ([layout.rs L48][layout-cache], [L218][layout-size]) |
| Threads | One. Ratatui starts none, and crossterm's event reader uses OS polling. **Observed:** one thread in the minimal app |
| Synchronized output | **No** in 0.30.2. An open PR proposes it ([#3005][pr3005]) |

### Writes per frame

The default writer is Rust's `Stdout`, a line buffer that holds **1024 bytes** ([linewriter.rs L91][linewriter]). Hiding the cursor flushes it ([ratatui-crossterm L294][ct-hide]); the final flush then has nothing left to send.

**Observed** `write()` calls to the terminal, 80x24 unless noted:

| Frame | `write()` calls |
|---|---|
| Small change, cursor hidden | 1 |
| Small change, cursor shown with `set_cursor_position` | 2 |
| Every cell changes, a new colour per cell | 27 (144 at 200x50), each about 1 KB |
| `draw()` with nothing changed | 1, holding only resets and "hide cursor" |

So a large frame is **not** one atomic write. Never treat "one read from the PTY" as "one frame".

## 3. Setup

```toml
[dependencies]
ratatui = "=0.30.2"
crossterm = "=0.29.0"   # must be the same major version Ratatui uses

[profile.release]
opt-level = 3
lto = true
codegen-units = 1
```

The official app guide recommends `lto = true` and `codegen-units = 1`. It shows `opt-level = "s"` for small binaries and says to use `3` for speed ([release guide][release]). Ratatui's own benches use the same LTO and codegen settings ([Cargo.toml][ws-cargo]). Commit `Cargo.lock`.

**Default features** ([feature flags][features]):

| Feature | What it does | For a benchmark |
|---|---|---|
| `crossterm` | Default backend | Keep |
| `layout-cache` | Caches layout results | Keep. The changelog warns that losing it can hurt performance ([#1795][changelog]) |
| `underline-color` | Adds an underline colour per cell and one extra reset per frame | Keep, it is the default |
| `macros` | `line!`, `span!` and similar | No effect if unused |
| `all-widgets` | The calendar widget, adds the `time` crate | Only affects build time |

**Trap:** `default-features = false` silently turns off `layout-cache`.

Useful extras, all off by default: `unstable-rendered-line-info` (`Paragraph::line_count`), `unstable-backend-writer` (access to the writer) and `scrolling-regions` (only affects `Terminal::insert_before`).

**Native libraries:** none to install. **Observed:** on macOS arm64 the binary links only system libraries, and the dependency tree for `x86_64-unknown-linux-gnu` has no C library wrappers. Building on Linux needs only the usual Rust toolchain and linker; an actual Linux build is **Unverified**.

Our Nix-built macOS binary linked `libiconv` from `/nix/store`, so it will not run on another machine. Check yours with `otool -L`.

## 4. Idiomatic app

Compiled and run as `minimal.rs`.

```rust
use std::io;

use crossterm::event::{self, KeyCode};
use ratatui::widgets::{Block, Paragraph};
use ratatui::{DefaultTerminal, Frame};

#[derive(Default)]
struct App {
    counter: u64,
    should_quit: bool,
}

fn main() -> io::Result<()> {
    // Raw mode + alternate screen + panic hook, and restore at the end.
    ratatui::run(|terminal| App::default().run(terminal))
}

impl App {
    fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.should_quit {
            terminal.draw(|frame| self.render(frame))?;
            self.handle_event()?;
        }
        Ok(())
    }

    fn render(&self, frame: &mut Frame) {
        let text = format!("Count: {}  (space = +1, q = quit)", self.counter);
        let widget = Paragraph::new(text).block(Block::bordered().title("Counter"));
        frame.render_widget(widget, frame.area());
    }

    /// Blocks until something happens, so an idle app uses no CPU.
    fn handle_event(&mut self) -> io::Result<()> {
        if let Some(key) = event::read()?.as_key_press_event() {
            match key.code {
                KeyCode::Char(' ') => self.counter += 1,
                KeyCode::Char('q') => self.should_quit = true,
                _ => {}
            }
        }
        // Event::Resize needs no code: the next draw() re-reads the size.
        Ok(())
    }
}
```

This is the pattern in the official widget examples ([list.rs][ex-list]). `ratatui::run` is a thin wrapper around `init()` and `restore()` ([init.rs L318][init-run]).

## 5. Frame scheduling

- **There is no scheduler and no FPS cap.** A frame is drawn when you call `draw()`, immediately, on your thread.
- **Drawing on demand is the default pattern:** draw, block in `event::read()`, repeat.
- **Nothing is merged.** `event::read()` returns one event at a time. **Observed:** 20 keys sent in one burst gave 20 frames.
- **Merging is your choice.** After the first event, keep reading while `event::poll(Duration::ZERO)?` is true, then draw once. **Observed:** the same burst gave 1 frame.
- **Idle:** the thread sleeps in the OS poll with no timeout ([crossterm mio.rs L73-L76][ct-mio]). **Observed:** no writes over 3 idle seconds.
- **`draw()` never skips.** With no changes it still lays out, renders and diffs the full screen, then writes a few reset bytes.

Two official examples redraw at about 60 FPS on purpose: [colors-rgb][ex-colors] polls with a timeout, and [async-github][ex-async] uses a tokio timer. That suits animation. It is a choice made by those apps, not library behaviour, so do not copy it into an idle test.

**Decide this in the spec:** does each input produce one frame, or may an app merge queued input? Apply the same rule to every library and count the frames.

## 6. Recipes for the workloads

The code below comes from a project we compiled and ran. Each recipe is a struct with state, an `on_step` (one change) and a `render`, driven by the loop from section 4. All of them import from `ratatui::{layout, style, text, widgets, buffer}`.

### (a) Startup to first frame

Use the section 4 app. `ratatui::init()` installs the panic hook, enables raw mode, enters the alternate screen and reads the size ([init.rs L397][init-try]).

- Stop the clock when the **last** expected cell of the first frame arrives. `ESC[?1049h` arrives earlier, in its own write.
- Do **not** call `terminal.clear()` first. It is not needed, and it asks the terminal a question (section 9).
- **Observed:** the first launch of a freshly built macOS binary was much slower than later ones. Do a warm-up launch, or report cold starts separately.

### (b) Dense dashboard, one counter changes per key

```rust
fn render(&mut self, frame: &mut Frame) {
    let rows = Layout::vertical([Constraint::Fill(1); 4]).split(frame.area());
    for (r, row) in rows.iter().enumerate() {
        let cols = Layout::horizontal([Constraint::Fill(1); 6]).split(*row);
        for (c, cell) in cols.iter().enumerate() {
            let i = r * 6 + c;
            let block = Block::bordered().title(format!("panel {i}"));
            let value = Line::styled(format!("{}", self.values[i]), Color::Green);
            frame.render_widget(Paragraph::new(value).block(block), *cell);
        }
    }
}
```

Rebuild all the widgets every frame; that is normal here. The diff then sends only the changed digit. **Observed** output for one step:

```
ESC[2;2H ESC[38;5;2;49m 1 ESC[39m ESC[49m ESC[59m ESC[0m ESC[?25l
```

### (c) Every cell changes

Write a small widget that sets cells directly. The official [colors-rgb][ex-colors] example does the same.

```rust
impl Widget for &FullChange {
    fn render(self, area: Rect, buf: &mut Buffer) {
        for y in area.top()..area.bottom() {
            for x in area.left()..area.right() {
                let n = x as usize + y as usize + self.tick;
                let symbol = (b'!' + (n % 94) as u8) as char;
                let color = Color::Indexed((16 + n % 216) as u8);
                buf[(x, y)].set_char(symbol).set_fg(color);
            }
        }
    }
}
```

Fix the colour pattern in the spec. A colour code is written only when the style differs from the previous written cell, so the pattern decides most of the output size. Also check that every cell really changes: ours is tested with a buffer diff.

### (d) Scrolling a 10,000-item selectable list

```rust
struct BigList {
    list: List<'static>, // built once, rendered by reference
    state: ListState,    // selection + scroll offset, survives frames
}

fn new() -> BigList {
    let items = (0..10_000).map(|i| format!("item {i:05} - some descriptive text"));
    BigList {
        list: List::new(items)
            .block(Block::bordered().title("Items"))
            .highlight_style(Modifier::REVERSED)
            .highlight_symbol("> "),
        state: ListState::default().with_selected(Some(0)),
    }
}

// on a key press: self.state.select_next();
fn render(&mut self, frame: &mut Frame) {
    frame.render_stateful_widget(&self.list, frame.area(), &mut self.state);
}
```

- `List` only draws the visible items ([rendering.rs L72-L77][list-render]), but `List::new` converts **all** items ([list.rs L185][list-new]).
- The official examples build the list inside every draw ([list.rs][ex-list], [todo-list][ex-todo]). That is fine for a handful of items; with 10,000 it means 10,000 conversions per frame.
- Rendering a stored widget by reference is supported and documented: it "enables widget reuse without reconstruction" ([widgets.rs L209-L213][widgets-ref]). Use it when the items do not change.
- Keep the `ListState` between frames. It holds the scroll offset.
- **To keep the selection centred,** set the offset with `ListState::offset_mut()`. `scroll_padding` centres it on the way down, but at even heights it is one row off on the way up (found while building the benchmark).

### (e) Streamed text, word-wrapped, following the bottom

This is where a naive version goes wrong, so take care.

**The simple way:** give the whole text to `Paragraph::wrap(...)` and scroll to the end. The built-in wrapper starts from the first line on every frame and wraps its way down to the scroll position ([paragraph.rs L431-L439][para-wrap]). Finding the bottom needs `line_count`, which wraps everything a second time and sits behind an unstable feature. The scroll offset is a `u16`, so it stops at 65,535 rows.

**What a maintainer recommends for long text:** wrap it yourself, for example with the `textwrap` crate, store it as lines, and pass only the visible range ([comment on #1798][i1798]).

```rust
fn wrap(line: &str, width: u16) -> impl Iterator<Item = String> {
    let options = textwrap::Options::new(width as usize)
        .wrap_algorithm(textwrap::WrapAlgorithm::FirstFit)
        .word_separator(textwrap::WordSeparator::AsciiSpace)
        .word_splitter(textwrap::WordSplitter::NoHyphenation);
    textwrap::wrap(line, options).into_iter().map(|row| row.into_owned())
}

/// Append a chunk. Only the last logical line has to be wrapped again.
fn push_str(&mut self, chunk: &str) {
    for (i, part) in chunk.split('\n').enumerate() {
        if i > 0 || self.text.is_empty() {
            self.text.push(String::new());
            self.last_start = self.wrapped.len();
        }
        self.text.last_mut().unwrap().push_str(part);
        self.wrapped.truncate(self.last_start);
        if self.width > 0 {
            self.wrapped.extend(wrap(self.text.last().unwrap(), self.width));
        }
    }
}

fn render(&mut self, frame: &mut Frame) {
    let block = Block::bordered().title("Stream");
    let inner = block.inner(frame.area());
    self.set_width(inner.width); // re-wraps everything, only if the width changed
    let start = self.wrapped.len().saturating_sub(inner.height as usize);
    let rows: Vec<Line> = self.wrapped[start..].iter().map(|s| Line::raw(s.as_str())).collect();
    frame.render_widget(Paragraph::new(rows).block(block), frame.area());
}
```

`text` holds the logical lines, `wrapped` holds the screen rows, and `last_start` is where the last logical line begins in `wrapped`.

We compared both versions over 2,000 appended ASCII tokens. They drew the same screen except when the text ended in a newline: ours shows the new empty row, `Paragraph` does not. **The spec must say which is right.** Wrapping of non-ASCII text was not compared.

If chunks arrive from another thread, use one `mpsc` channel for both input events and chunks. Block on `recv()`, take whatever else is waiting with `try_iter()`, then draw once. We compiled and ran this version too.

### (f) Idle

Use the section 4 app and send nothing. Do not add a timer, and do not use `event::poll` with a timeout.

### (g) Resize

Write no special code. crossterm turns the resize signal into `Event::Resize`, `event::read()` returns, and the next `draw()` picks up the new size.

- A resize clears the screen in a **separate write**, then repaints everything. **Observed:** when the width shrinks, the clear is sent twice ([resize.rs L42-L48][resize-shrink]).
- The signal handler is installed on the first `event::read()` or `poll()`, not at startup. Wait for the app to be ready before resizing it.

## 7. Performance guidance and common mistakes

Official advice:

- Render to **stdout**, which is buffered. stderr is not, unless you wrap it in a `BufWriter` ([FAQ][faq]).
- Call `draw()` once per frame, with all widgets inside it ([FAQ][faq]).
- Reuse widgets by reference when it helps ([widgets.rs][widgets-ref]).
- Pre-wrap and pre-cut long text ([#1798][i1798]).

Mistakes that make Ratatui look **unfairly slow**:

| Mistake | Fix |
|---|---|
| Debug build | `--release` with the section 3 profile |
| Rebuilding a 10,000-item `List` every frame | Store it and render `&list` |
| Giving a long transcript to `Paragraph::wrap` | Pass only the visible rows |
| Drawing on a timer in an idle or latency test | Block in `event::read()` |
| Calling `event::poll(16ms)` and drawing only after it | Draw as soon as an event arrives |
| Calling `terminal.clear()` every frame | Never needed; it forces a full repaint and a terminal query |
| `default-features = false` without `layout-cache` | Keep the defaults |
| Writing to unbuffered stderr | Use stdout |

## 8. Tricks that make it look unfairly fast

Suggested policy, not an official Ratatui position:

| Trick | Why it matters | Policy |
|---|---|---|
| `TestBackend` or an in-memory writer | Skips the terminal, and `TestBackend` also skips making escape codes | Separate micro-benchmark only |
| `Viewport::Fixed` | Skips the size check on each draw and never resizes | Headless tests only |
| A large `BufWriter` around stdout | Cuts system calls. **Observed:** 27 writes became 1 | Tuned |
| `CellDiffOption::Skip`, or writing escape codes around Ratatui | Bypasses the diff | Ban |
| Not calling `draw()` when nothing visible changed | Normal app logic, but it measures the app | Allow only if every app does it |
| Merging queued input | Fewer frames for the same input | Same rule for everyone |
| Building only the visible items of the list | Moves the list widget's work into the app | Tuned |
| Another backend, allocator or CPU-specific flags | No longer the default path | Tuned, and label it |

Wrapping frames in synchronized output is a **fairness** question as well. Ratatui does not do it by default. If you add it with crossterm's `sync_update`, report it: **Observed**, a small frame then takes 2 writes instead of 1.

## 9. Testing and measuring

**Check the screen content:** use `TestBackend`. It keeps a grid you can compare ([test.rs][testbackend]).

**Count bytes without a terminal:** use the real backend with your own writer and a fixed size.

```rust
let backend = CrosstermBackend::new(my_writer); // anything that implements io::Write
let options = TerminalOptions { viewport: Viewport::Fixed(Rect::new(0, 0, 80, 24)) };
let mut terminal = Terminal::with_options(backend, options)?;
```

With a full-screen viewport, the size comes from the real terminal and not from your writer.

**Run the real app in a PTY.** Make the PTY the child's *controlling* terminal (`setsid` plus `TIOCSCTTY`) and set its size before starting. crossterm reads the size from `/dev/tty`, and reads keys from stdin if that is a terminal, else from `/dev/tty` ([file_descriptor.rs L143][ct-fd]).

**Startup queries: none.** **Observed:** the four recipe apps sent no terminal queries. The only modes they changed were the alternate screen and the cursor. A harness does not have to answer anything.

Two calls do ask for the cursor position (`ESC[6n`): `terminal.clear()` ([buffers.rs L147][buffers-clear]) and `Viewport::Inline`. **Observed:** with no answer, both fail after a 2-second timeout ([crossterm cursor L39][ct-cursor]). Avoid both.

**Built-in stats:** very few. `frame.count()` and the value returned by `draw()` give a frame number and the finished buffer. There is no timing, FPS or byte counter, so measure from outside. The repo's own Criterion benches cover widgets and buffers, not a whole app ([benches][benches]).

**Environment:** unset `NO_COLOR`. crossterm obeys it and drops the colours, which changes the output ([colored.rs L75][ct-nocolor], **Observed**). Fix `TERM` and the size as well, for consistency.

## 10. Text correctness

Each cell stores one grapheme (one visible character, however many code points). **Observed**, using `Buffer::set_stringn`:

| Text | Columns | Notes |
|---|---|---|
| `中` | 2 | The next cell is left blank and skipped in the output |
| Family emoji (joined with ZWJ) | 2 | Kept whole in one cell |
| `e` + combining accent | 1 | Kept together |
| `⌨` + VS16 | 2 | Gets extra handling in the diff ([diff.rs L158-L171][diff-vs16]) |
| Flag emoji | 2 | |
| Zero-width space, tab, ESC | 0 | Dropped. Expand tabs yourself |

Widths come from the `unicode-width` crate (0.2.3 in our lock file). Your terminal may disagree about some emoji. Pin the crate through `Cargo.lock`, and compare screens with a terminal emulator you name in the results.

**Colours** are sent exactly as you ask. Ratatui does not detect colour support and does not reduce 24-bit colour. Named colours are written in 256-colour form: `Color::Red` becomes `38;5;1`, not `31` ([colored.rs L131][ct-colors]). Use the same colour type in every app, or the byte counts will not be comparable.

## 11. Known limits and open questions

- Large frames are split into roughly 1 KB writes with no synchronized output, so a terminal may show a half-drawn frame ([#3005][pr3005] is open).
- When the cursor is visible, it stays visible while the next frame is written ([#3002][i3002], open). Hide it in benchmarks unless the workload needs it.
- Cursor handling has already changed on the main branch ([#2752][pr2752]), so byte counts will differ in a later release. Pin the version.
- `Paragraph` scrolling is limited to 65,535 rows, and `line_count` is unstable.

**Unverified:**

- Building and running on Linux x86_64. We only checked the dependency tree and the source.
- Building with Rust 1.88. We used 1.100.1.
- How real terminal emulators display these frames. Our harness only read bytes.

**For the benchmark authors to decide:**

1. One frame per input, or merging allowed?
2. In (d), is a stored list required, or may apps rebuild it?
3. In (e), does a trailing newline show an empty row?
4. Is synchronized output required, optional, or reported?

### What was compiled and run

macOS arm64 (Apple M4 Pro), Rust 1.100.1, `ratatui` 0.30.2, `crossterm` 0.29.0, `textwrap` 0.16.4, release profile from section 3.

- **Compiled and run in a PTY:** the section 4 app, recipes (b) to (e), the threaded version of (e), and small probes for the cursor, `BufWriter`, `clear()` and inline cases. All of them exited cleanly; the two unanswered queries returned an error, as described.
- **How writes were counted:** a small library loaded into the process logged each `write()` to the terminal.
- **Tests (6 passed, debug build):** bytes per frame, every cell changes, the list reaches item 9,999, the stream follows the bottom and re-wraps after a resize, both wrapping versions match, and Unicode widths.
- **Shortened here:** section 6 shows excerpts. In the real code, `BigList::new` is a `Default` impl, `render` and `on_step` belong to a small trait, and `set_width` is not shown. The section 9 snippet is the test setup with a placeholder writer name.

## 12. Sources

Official docs: [rendering][rendering], [under the hood][hood], [event handling][events], [FAQ][faq], [feature flags][features], [release guide][release], [API docs][docsrs], [changelog][changelog].

Source code: [ratatui at `ratatui-v0.30.2`][repo] (commit `e665c36`), [crossterm 0.29.0][ct-src], [Rust 1.100.1 standard library][linewriter].

Issues and PRs, read on 2026-12-24: [#1798][i1798], [#2752][pr2752], [#3002][i3002], [#3005][pr3005].

[cratesio]: https://crates.io/crates/ratatui/0.30.2
[changelog]: https://github.com/ratatui/ratatui/blob/ratatui-v0.30.2/CHANGELOG.md
[ws-cargo]: https://github.com/ratatui/ratatui/blob/ratatui-v0.30.2/Cargo.toml
[repo]: https://github.com/ratatui/ratatui/tree/ratatui-v0.30.2
[docsrs]: https://docs.rs/ratatui/0.30.2/ratatui/
[render-try]: https://github.com/ratatui/ratatui/blob/ratatui-v0.30.2/ratatui-core/src/terminal/render.rs#L189-L205
[render-apply]: https://github.com/ratatui/ratatui/blob/ratatui-v0.30.2/ratatui-core/src/terminal/render.rs#L288-L320
[resize]: https://github.com/ratatui/ratatui/blob/ratatui-v0.30.2/ratatui-core/src/terminal/resize.rs#L64-L73
[resize-shrink]: https://github.com/ratatui/ratatui/blob/ratatui-v0.30.2/ratatui-core/src/terminal/resize.rs#L41-L48
[buffers-flush]: https://github.com/ratatui/ratatui/blob/ratatui-v0.30.2/ratatui-core/src/terminal/buffers.rs#L97-L114
[buffers-swap]: https://github.com/ratatui/ratatui/blob/ratatui-v0.30.2/ratatui-core/src/terminal/buffers.rs#L121-L124
[buffers-clear]: https://github.com/ratatui/ratatui/blob/ratatui-v0.30.2/ratatui-core/src/terminal/buffers.rs#L147-L152
[diff]: https://github.com/ratatui/ratatui/blob/ratatui-v0.30.2/ratatui-core/src/buffer/diff.rs#L89-L199
[diff-vs16]: https://github.com/ratatui/ratatui/blob/ratatui-v0.30.2/ratatui-core/src/buffer/diff.rs#L158-L171
[layout-cache]: https://github.com/ratatui/ratatui/blob/ratatui-v0.30.2/ratatui-core/src/layout/layout.rs#L48-L53
[layout-size]: https://github.com/ratatui/ratatui/blob/ratatui-v0.30.2/ratatui-core/src/layout/layout.rs#L218
[testbackend]: https://github.com/ratatui/ratatui/blob/ratatui-v0.30.2/ratatui-core/src/backend/test.rs#L249-L260
[ct-draw]: https://github.com/ratatui/ratatui/blob/ratatui-v0.30.2/ratatui-crossterm/src/lib.rs#L232-L292
[ct-hide]: https://github.com/ratatui/ratatui/blob/ratatui-v0.30.2/ratatui-crossterm/src/lib.rs#L294-L311
[init-run]: https://github.com/ratatui/ratatui/blob/ratatui-v0.30.2/ratatui/src/init.rs#L318-L326
[init-try]: https://github.com/ratatui/ratatui/blob/ratatui-v0.30.2/ratatui/src/init.rs#L397-L403
[widgets-ref]: https://github.com/ratatui/ratatui/blob/ratatui-v0.30.2/ratatui/src/widgets.rs#L209-L235
[list-render]: https://github.com/ratatui/ratatui/blob/ratatui-v0.30.2/ratatui-widgets/src/list/rendering.rs#L72-L77
[list-new]: https://github.com/ratatui/ratatui/blob/ratatui-v0.30.2/ratatui-widgets/src/list.rs#L185-L197
[para-wrap]: https://github.com/ratatui/ratatui/blob/ratatui-v0.30.2/ratatui-widgets/src/paragraph.rs#L431-L439
[ex-list]: https://github.com/ratatui/ratatui/blob/ratatui-v0.30.2/ratatui-widgets/examples/list.rs
[ex-todo]: https://github.com/ratatui/ratatui/blob/ratatui-v0.30.2/examples/apps/todo-list/src/main.rs
[ex-colors]: https://github.com/ratatui/ratatui/blob/ratatui-v0.30.2/examples/apps/colors-rgb/src/main.rs
[ex-async]: https://github.com/ratatui/ratatui/blob/ratatui-v0.30.2/examples/apps/async-github/src/main.rs
[benches]: https://github.com/ratatui/ratatui/tree/ratatui-v0.30.2/ratatui/benches/main
[ct-src]: https://docs.rs/crate/crossterm/0.29.0/source/
[ct-size]: https://docs.rs/crossterm/0.29.0/src/crossterm/terminal/sys/unix.rs.html#86-96
[ct-fd]: https://docs.rs/crossterm/0.29.0/src/crossterm/terminal/sys/file_descriptor.rs.html#143-154
[ct-mio]: https://docs.rs/crate/crossterm/0.29.0/source/src/event/source/unix/mio.rs#L73-L90
[ct-cursor]: https://docs.rs/crossterm/0.29.0/src/crossterm/cursor/sys/unix.rs.html#32-56
[ct-nocolor]: https://docs.rs/crossterm/0.29.0/src/crossterm/style/types/colored.rs.html#73-79
[ct-colors]: https://docs.rs/crossterm/0.29.0/src/crossterm/style/types/colored.rs.html#131-152
[linewriter]: https://github.com/rust-lang/rust/blob/1.100.1/library/alloc/src/io/buffered/linewriter.rs#L91
[rendering]: https://ratatui.rs/concepts/rendering/
[hood]: https://ratatui.rs/concepts/rendering/under-the-hood/
[events]: https://ratatui.rs/concepts/event-handling/
[faq]: https://ratatui.rs/faq/
[features]: https://ratatui.rs/installation/feature-flags/
[release]: https://ratatui.rs/recipes/apps/release-your-app/
[i1798]: https://github.com/ratatui/ratatui/issues/1798
[pr2752]: https://github.com/ratatui/ratatui/pull/2752
[i3002]: https://github.com/ratatui/ratatui/issues/3002
[pr3005]: https://github.com/ratatui/ratatui/pull/3005
