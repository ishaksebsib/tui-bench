# OpenTUI for Rust (`opentui` 0.9.19)

Notes for writing a fair benchmark app. Researched 24 December 2026 against tag `v0.9.19`.

How claims are marked:

- File links point to the tag. "Ran" means it was run for this document (see [What was run](#what-was-run)).
- **Unverified** means nobody checked it here.
- This file contains no timing results.

Do not confuse this crate with `opentui_rust`, which is an unrelated project.

## 1. At a glance

| | |
|---|---|
| Version | [`opentui` 0.9.19](https://crates.io/crates/opentui/0.9.19), with `opentui-sys` 0.9.19 |
| Released | 18 December 2026 |
| License | Crate: MIT. The prebuilt native library also contains FFmpeg (LGPL-2.1-or-later) ([docs][install]) |
| Renderer language | Zig, called from Rust through a C ABI |
| Minimum Rust | 1.88, edition 2024 |
| Platforms | macOS 13+, Linux (glibc and musl), Windows; x86_64 and arm64 |

OpenTUI keeps a **retained tree** of widgets. Your code changes a widget once and the library redraws what is affected. The Rust crate owns the event loop, input, focus, timers and widgets. The native library owns the node tree, flexbox layout (Yoga), text wrapping, painting, diffing and ANSI output.

## 2. How it works

The path from a state change to bytes on the terminal:

1. **Change.** A setter such as `text.set_text("…")` updates the native node at once and marks the app dirty. Setting equal text again is skipped by a hash check ([text.rs L81-L94][text]). Ran: it requests no frame.
2. **Schedule.** `App::run` owns the loop. On each turn it dispatches all waiting events, then draws at most one frame ([app/mod.rs L1789-L1867][loop]).
3. **Lay out and paint.** Native code settles layout and compares each visible node with the last frame. It repaints only the damaged rows, or nothing ([scene.zig L2030-L2050][scene]).
4. **Diff.** Damaged rows are compared with the previous cell buffer, first by whole row, then by cell. Only changed cells are encoded ([renderer.zig L2731-L2916][diff]).
5. **Encode.** Neighbouring changed cells with the same style become one run. A frame starts with `CSI ?2026h` (synchronized output) and ends with `CSI ?2026l`. A frame with no change writes nothing.
6. **Write.** The bytes go into a queue of 64 KiB chunks. The UI thread sends them with `write(2)` on a non-blocking stdout ([host.rs L547-L574][flush], [session.zig L1444-L1487][drain]).

What that means for measurement:

- **Writes per frame:** one for a frame that fits in a chunk, if the terminal accepts it all. Larger frames need one or more per 64 KiB chunk. Ran: a one-cell change was 1 write, and a full 120x40 change was 3. A macOS PTY accepts about 1 KiB at a time, so big frames take many writes there.
- **Flush calls:** none. There is no userspace stdout buffer.
- **Synchronized output:** always on for a local terminal, whether or not the terminal says it supports it. The Rust options have no switch to turn it off ([terminal.zig L1615-L1623][sync]).
- **Threads:** one. Ran: `ps -M` showed a single thread in an idle app. Extra threads appear only for features such as `tokio`, `capture_stderr` or background highlighting.
- **Backpressure:** a new frame cannot start until the previous one is fully written ([host.rs L517-L524][canrender]). Changes made meanwhile merge into the next frame.

**Docs trap:** the [environment variable page][env] says a native thread writes stdout. That describes the JavaScript package. The Rust crate writes on the UI thread.

## 3. Setup

### Native library

The crate does not build or download the native library. Its build script fails with instructions if the library is missing.

1. Download `opentui-native-v0.9.19-<platform>.zip` from the [release][release].
2. Check its SHA-256 against the digest GitHub shows for the asset.
3. Extract it into its own folder. The archive has no top-level folder.

| Platform | Archive | SHA-256 |
|---|---|---|
| macOS arm64 | `darwin-arm64` | `101f670350c17bce1d6c286feb1ea6cc3ca537527bb0673b08755f272bebdf7b` |
| Linux x86_64 (glibc) | `linux-x64` | `0605fc5730ecfbd6a115ae339e1a149c03f6f65df0e3b47304d502f3110d90f3` |

The macOS file was downloaded and matched. The Linux digest is copied from the release and was not tested.

```toml
# .cargo/config.toml
[env]
OPENTUI_LIB_DIR = { value = "vendor/opentui-native", relative = true }
```

```toml
# Cargo.toml
[dependencies]
opentui = "=0.9.19"
```

Then run `cargo build --release`. No Zig, Bun or C++ compiler is needed. The build also checks that the archive's header matches the crate version ([build.rs][buildrs]).

### Features

| Feature | Default | Effect |
|---|---|---|
| `static` | yes | Links `libopentui.a`. Turn it off to link the shared library, which must then be found at run time |
| `tokio` | no | Adds `App::spawn` and a Tokio runtime |
| `log` | no | Sends `log` records to the debug console |
| `tree-sitter` | no | Syntax highlighting and bundled grammars |

Default features are enough for every workload here.

### Release profile

The official docs give no Rust profile advice. The native code is already compiled, so `lto` and `codegen-units` affect only the Rust side. Use the same profile for every library in the benchmark. The checks here used `lto = "fat"` and `codegen-units = 1`.

### Size and startup

The official library includes FFmpeg, image and audio code even if you never use them. On macOS the binary also links AppKit, VideoToolbox and other system frameworks. That can affect binary size and cold start. Maintainers document a [build without video][install], but the release archive is what most users get. Benchmark that one, and state it.

## 4. Idiomatic app

Compiled and run on a PTY. It handles input, exits cleanly and restores the terminal.

```rust
use opentui::prelude::*;

fn main() -> opentui::Result<()> {
    let app = App::new(AppOptions::default())?;

    let count = std::cell::Cell::new(0u64);
    let counter = Text::new(&app, "count: 0").bold();
    let help = Text::new(&app, "space: add one   q: quit").fg(app.theme().muted);
    let panel = View::new(&app)
        .border(BorderStyle::Rounded)
        .title(" demo ")
        .padding(1)
        .grow(1.0)
        .child(&counter);
    app.root().add(&panel).add(&help);

    app.on_key(move |cx, key| {
        if key.matches("space") {
            count.set(count.get() + 1);
            counter.set_text(format!("count: {}", count.get()));
        } else if key.matches("q") {
            cx.quit();
        }
    });

    app.run() // enters raw mode and the alternate screen, and restores both
}
```

- Build the tree once. Keep widget handles and change them in handlers. Handles are cheap to clone.
- `App` stays on one thread. Other threads send work with `app.proxy()`.
- Ctrl+C, signals, errors and panics also restore the terminal.
- Exit includes two built-in 10 ms waits for the cursor to settle ([session.zig L279][session]). Do not count exit time in a startup result.

## 5. Frame scheduling

- **Frames are drawn on demand.** Nothing is drawn unless a widget changed, an animation is active, or the host needs a repaint.
- **The cap is 60 FPS by default**, set by `AppOptions::max_fps` ([app/mod.rs L89-L123][options]). Input is handled as it arrives. Only painting is capped.
- **The first change after a pause draws at once.** A change within about 16.7 ms of the last frame waits for the next slot.
- **Changes coalesce.** Ran: ten keys in one read made one frame. A hundred keys sent about 1 ms apart also made far fewer than a hundred frames.
- **Asking for a frame:** setters do it for you. `app.request_redraw()` does it by hand. There is no "draw now" call on a real terminal.
- **Idle:** the loop sleeps in `select` (macOS) or `poll` (Linux) with no timeout. Ran: 6 seconds idle wrote 0 bytes. One wakeup is expected about 5 seconds after start, when the window for terminal replies ends.

For latency tests, space keypresses more than 17 ms apart or the cap becomes part of the result. For throughput tests, count frames actually drawn, not updates sent.

### Open bug: raising the cap can freeze the app

[Issue #2331][issue], opened the day this was written, says the loop can sleep with a frame still waiting when a large frame drains at the wrong moment. The app then waits for unrelated input.

Reproduced on macOS arm64 with a 200x60 full-screen change:

| Setup | Result |
|---|---|
| Animation, default 60 FPS | 3 of 3 runs finished (also 5 of 5 at 300x100) |
| Animation, `max_fps = 1000` | 3 of 3 runs froze |
| Same, plus a 5 ms `set_interval` timer | 3 of 3 runs finished |
| Burst of 30 keys, default 60 FPS | 0 of 15 runs left the last frame undrawn |
| Burst of 30 keys, `max_fps = 1000` | 13 of 15 runs left it undrawn until another key |

From the code, a terminal slow enough to take longer than one frame interval could trigger it at 60 FPS too. That was not seen here. Linux is **Unverified**.

Keep the default cap for the main results, and give every run a timeout. If you add an uncapped test, disclose any timer workaround.

## 6. Recipes for the workloads

All snippets here were compiled and run in `TestApp`. They assume `use opentui::prelude::*;` and an `app`.

### (a) Startup to first frame

Use the minimal app. Stop the clock when the PTY reader sees the end of the first synchronized frame (`CSI ?2026l`) that contains your marker text.

- The harness **must answer terminal queries** (section 9). Otherwise the default app waits 250 ms.
- When replies arrive, the app repaints the whole screen once more. That second frame is normal.
- The first launch of a freshly built binary on macOS was much slower than later ones. Do a warm-up launch, or report cold start separately.

### (b) Dense dashboard, one counter changes

```rust
let counter = Text::new(app, "count: 0").bold();
app.root().add(&counter);
for row in 0..6 {
    let line = View::new(app).row().grow(1.0);
    for column in 0..5 {
        line.add(
            &View::new(app)
                .border(BorderStyle::Single)
                .title(format!(" panel {row}.{column} "))
                .grow(1.0)
                .child(&Text::new(app, format!("cpu {:>3}%", row * 7 + column))),
        );
    }
    app.root().add(&line);
}
let mut count = 0u64;
app.on_key(move |_cx, key| {
    if key.matches("space") {
        count += 1;
        counter.set_text(format!("count: {count}"));
    }
});
```

Do not rebuild the panels on each key. Changing one `Text` is the normal pattern. Ran: `0` to `1` changed one cell.

### (c) Every cell changes

Use a `Component` that keeps its cells and records them in one call. The API docs [prefer `cells` over a loop of `cell`][painter].

```rust
struct Grid { width: u32, cells: Vec<PaintCell> }

impl Component for Grid {
    fn paint(&self, painter: &mut Painter<'_>) {
        painter.cells(0, 0, self.width, &self.cells);
    }
}

let grid = Custom::new(app, Grid { width: 0, cells: Vec::new() }).grow(1.0);
app.root().add(&grid);
// On each step, refill the cells and schedule a frame:
// grid.update(|grid| { grid.cells.clear(); /* push PaintCell::new(ch, style) */ });
```

If the workload is lines of text, not free-form cells, use one `Text` per row and `set_text`, as the [official example][bench] does.

### (d) Scrolling a 10,000-item list

```rust
let list = Select::new(app)
    .options((0..10_000).map(|i| format!("item {i:05}")))
    .show_description(false)
    .grow(1.0);
app.root().add(&list);
list.focus(); // Up/Down, j/k, PageUp/PageDown, Home/End now work
```

`Select` stores all options but formats only the visible ones ([select.rs L220-L255][select]). Two things to match across libraries:

- **It keeps the selection in the middle.** After half a screen, each step scrolls the whole list while the highlight stays put. A list that scrolls only at the edge changes fewer cells per step. The spec must define which behaviour counts, or test both phases separately.
- **Descriptions are on by default** and use a second row per item.

A `ScrollBox` with 10,000 child widgets also works and skips painting off-screen children, but it creates a widget per row. Use it only if rows need rich content.

### (e) Streamed text, word-wrapped, following the bottom

```rust
let log = Code::new(app).wrap(WrapMode::Word).follow(true).grow(1.0);
app.root().add(&log);
app.on_message(move |_cx, chunk: &String| {
    log.append(chunk);
});
let proxy = app.proxy(); // a producer thread calls proxy.send(chunk)
```

Despite its name, `Code` is the read-only text view for [logs and command output][code]. Without a `filetype` it does no highlighting. `append` adds only the new text. Wrapping is off by default, so set it.

- **For a conversation of many messages,** use a sticky `ScrollBox` with `layout_mode(LayoutMode::List)` and one widget per message. The library documents that mode for long scrolling content: a growing message does not lay out the others again.
- For Markdown, use `Markdown::new(app).streaming(true)` with `append`, inside a `ScrollBox` with `.sticky(true)`. This also ran.
- If the text is already long at the start, call `log.perform(ScrollAction::Bottom)` once. Setting `wrap` before the first layout cancels `follow` in 0.9.19 (found while building the benchmark).
- Word wrap also breaks between Chinese, Japanese and Korean characters, as Unicode allows.
- Do not call `Text::set_text` with the whole transcript on every chunk.
- The proxy queue holds 4,096 tasks, then `send` returns `Full`. Handle that instead of dropping text silently.

### (f) Idle

Run any app and send nothing. Wait at least 6 seconds before measuring, so startup replies and their 5-second window are over. Do not leave an `animate` callback or timer running.

### (g) Resize

Nothing to write. The host handles `SIGWINCH`, layout follows, and the whole screen is repainted. Refill custom cell grids in `on_resize`.

After a resize the app asks for the pixel size (`CSI 14t`). A reply causes a second full repaint ([host.rs L800-L814][pixel]). Ran: one resize gave two full frames when answered and one when not. Decide on one behaviour and use it for every library.

## 7. Performance guidance and common mistakes

There is no single official performance page for Rust. These points come from the docs and source:

| Mistake | Effect | Do this |
|---|---|---|
| Timing `TestApp` as created | It checks partial frames against an extra full repaint | Call `app.set_verify(false)` ([testing.rs L261-L267][testing]) |
| Timing `TestApp::render()` | Copies every cell into Rust strings | Time `present()` |
| Timing `App::headless` | It captures every frame's cells too | Use a PTY or a remote app |
| Ignoring terminal queries | 250 ms added to startup | Answer them, or set a fixed theme |
| Rebuilding the tree each frame | Loses retained painting | Keep handles and change them |
| Replacing long text to append | Work grows with the text | Use `append` |
| Turning on `tree-sitter` when others do not highlight | Extra parsing | Leave it off |
| Showing the debug overlay | Changes extra cells every frame | Leave it off |
| Debug builds | Rust side is unoptimised | `--release` |

**Official example trap:** [`examples/bench.rs`][bench] never turns verification off, although the method's own comment says timing probes should. Do not reuse its numbers without that change.

**Colours change output size.** The default theme sets a 24-bit foreground and background on every cell. `Theme::terminal()` uses the terminal's own colours and needs fewer bytes. Fix the same colours for all libraries.

## 8. Tricks to ban or label "tuned"

- Calling `opentui::native`, `Host` or `opentui-sys` directly instead of using `App` and widgets.
- Changing `max_fps` in only one library, or adding a heartbeat timer without saying so.
- Reporting updates per second when frames were coalesced.
- Prebuilding frames, or drawing the dashboard as one custom cell grid instead of widgets.
- Using a native library built without video, or with other Zig flags, instead of the release archive.
- Turning off mouse tracking or keyboard modes in only one app. The default turns on mouse motion tracking.
- Skipping the theme query with `with_theme` in startup tests, unless the spec says every app uses a fixed theme. It is a normal public option, so allowing it is reasonable. State it either way.
- Reporting `TestApp` results as terminal results. There is no real terminal write.

## 9. Testing and measuring

| Tool | Clock | Output | Good for |
|---|---|---|---|
| `TestApp::new(cols, rows)` | Manual | Encoded, then discarded | Correctness; in-process frame cost with `set_verify(false)` and `present()` |
| `App::headless` | Real | Cells to a callback | Driving an app from another thread |
| `App::remote` | Real | Raw bytes to your code | The custom-writer option, with full event loop and terminal setup |
| Real PTY | Real | Real writes | Main results |

`App::run` needs stdin and stdout to be terminals. It takes its size from stdout, so set the PTY size before starting. A size of zero counts as 80x24.

**Built-in numbers.** `app.frame_number()` counts painted frames. `app.session().stats()` gives cells updated and render time. `Host::output_stats()` counts bytes and successful writes, but `App` does not expose it. For the main results, measure from outside the process.

**Terminal queries.** Seen on a PTY, in this order:

1. `App::new` asks for the default colours (`OSC 10`, `OSC 11`) and device attributes (`CSI c`). It waits until `CSI c` is answered, **for at most 250 ms** ([app/mod.rs L416-L433][query]). It discards any keys typed meanwhile.
2. `App::run` sends a batch: colours again, `CSI >0q`, `CSI 6n`, mode reports including `?2026`, Kitty keyboard and graphics probes, `CSI c`, then text-width probes and `CSI 14t`. It **does not wait** for these.

Unanswered queries after step 1 cause no delay and no error. Answered ones can cause extra full repaints. Ran: 2 startup frames with replies, 1 without.

Minimum replies used in the checks here:

| Query | Reply |
|---|---|
| `OSC 11 ; ?` | `ESC ]11;rgb:0000/0000/0000 BEL` (a light colour selects the light theme) |
| `CSI ?2026$p` | `CSI ?2026;2$y` |
| `CSI 14t` | `CSI 4;480;800t` |
| `CSI c` | `CSI ?62;22c` |

A better harness uses a real terminal emulator core, so every library gets the same realistic answers.

Set the environment explicitly. `TERM`, `COLORTERM`, `TMUX`, `TERM_PROGRAM` and SSH variables all change behaviour.

## 10. Text correctness

- **Width:** text is split into grapheme clusters. Ran with `TestApp`: `界`, a family emoji and a flag each took 2 cells. `e` plus a combining accent took 1.
- **Width depends on the terminal.** The library uses Unicode or `wcwidth` rules based on environment and replies ([terminal.zig L1295-L1322][width]). The same app can lay out emoji differently in two terminals. On supporting terminals, wide text may be sent inside `OSC 66`, which changes the bytes.
- **Wrapping** follows display width and does not split a cluster ([docs][cells]).
- **`Painter::cell` and `PaintCell` hold one single-width character.** Use `Painter::text` for emoji or CJK.
- **Colour depth:** 24-bit output needs `COLORTERM=truecolor` or a positive terminal reply. Otherwise a `256color` terminal gets the nearest palette colours. Set `COLORTERM` the same way for all apps.

## 11. Known limits and open questions

- Issue #2331 (section 5) affects large frames, mostly with a raised cap. Check whether a newer release fixes it before the final run.
- The crate is pre-1.0 and releases often. Pin the exact version and the matching native archive.
- One frame's output is limited by a 4 MiB queue. Larger frames are dropped and reported through `App::on_frame_dropped`. The default screen limit is 262,144 cells.
- The full-screen renderer sends changed cells and does not use terminal scroll regions, so scrolling costs bytes in proportion to what changes on screen.
- **Unverified:** everything on Linux, including build, write sizes and the bug above.
- **Unverified:** shared-library linking, `tokio`, `log`, `tree-sitter`, and the build without video.
- **Unverified:** behaviour in real terminal emulators and tmux. Only scripted PTYs were used.
- **Question for the maintainers:** is `Code` still their preferred widget for long wrapped plain text, and would they accept a fixed theme in startup tests?

## What was run

Platform: macOS arm64 (Apple M4 Pro), Rust 1.100.1, release build, `opentui` 0.9.19 from crates.io, static library from the official release with a matching checksum.

| Check | Result |
|---|---|
| Section 4 app on a PTY | Two keys gave two updates, then exit code 0 |
| Dashboard, full change, list, stream, idle on PTYs | Exit code 0, terminal restored |
| Resize on PTYs (dashboard and full change) | Repainted at the new size |
| Dashboard, full change, list and stream in `TestApp` | Expected cells and text |
| Dashboard, full change and list through `App::remote` | Used to count writes and frames |
| Startup with and without query replies | 250 ms wait seen only without replies and without a fixed theme |
| `max_fps = 1000` stress test | Froze, as described in section 5 |

The exact snippets in sections 4 and 6 were compiled. Section 4 ran on a PTY and section 6 ran in `TestApp`. The PTY runs of the workloads used slightly longer versions of the same code. The test project was temporary and is not in this repository.

## 12. Sources

Official docs: [overview][rustdocs], [install][install], [widgets][widgets], [custom widgets][custom], [time][time], [testing][testdocs], [text and Markdown][textdocs], [frames and output][frames], [terminal capabilities][caps], [environment variables][env], [text and cells][cells], [API docs](https://docs.rs/opentui/0.9.19).

Source and releases: [repository at v0.9.19](https://github.com/anomalyco/opentui/tree/v0.9.19/packages/rust), [release v0.9.19][release], [issue #2331][issue].

[rustdocs]: https://opentui.com/docs/bindings/rust/
[install]: https://opentui.com/docs/bindings/rust/install
[widgets]: https://opentui.com/docs/bindings/rust/widgets
[custom]: https://opentui.com/docs/bindings/rust/custom-widgets
[time]: https://opentui.com/docs/bindings/rust/time
[testdocs]: https://opentui.com/docs/bindings/rust/testing
[textdocs]: https://opentui.com/docs/bindings/rust/text
[frames]: https://opentui.com/docs/native/frames
[caps]: https://opentui.com/docs/reference/terminal-capabilities
[env]: https://opentui.com/docs/reference/env-vars
[cells]: https://opentui.com/docs/core-concepts/text-and-cells
[release]: https://github.com/anomalyco/opentui/releases/tag/v0.9.19
[issue]: https://github.com/anomalyco/opentui/issues/2331
[buildrs]: https://github.com/anomalyco/opentui/blob/v0.9.19/packages/rust/crates/opentui-sys/build.rs#L93-L126
[text]: https://github.com/anomalyco/opentui/blob/v0.9.19/packages/rust/crates/opentui/src/widget/text.rs#L81-L94
[loop]: https://github.com/anomalyco/opentui/blob/v0.9.19/packages/rust/crates/opentui/src/app/mod.rs#L1789-L1867
[options]: https://github.com/anomalyco/opentui/blob/v0.9.19/packages/rust/crates/opentui/src/app/mod.rs#L89-L123
[query]: https://github.com/anomalyco/opentui/blob/v0.9.19/packages/rust/crates/opentui/src/app/mod.rs#L416-L433
[flush]: https://github.com/anomalyco/opentui/blob/v0.9.19/packages/rust/crates/opentui/src/host.rs#L547-L574
[canrender]: https://github.com/anomalyco/opentui/blob/v0.9.19/packages/rust/crates/opentui/src/host.rs#L517-L524
[pixel]: https://github.com/anomalyco/opentui/blob/v0.9.19/packages/rust/crates/opentui/src/host.rs#L800-L814
[testing]: https://github.com/anomalyco/opentui/blob/v0.9.19/packages/rust/crates/opentui/src/testing.rs#L261-L267
[select]: https://github.com/anomalyco/opentui/blob/v0.9.19/packages/rust/crates/opentui/src/widget/select.rs#L220-L255
[code]: https://github.com/anomalyco/opentui/blob/v0.9.19/packages/rust/crates/opentui/src/widget/code.rs#L450-L456
[painter]: https://github.com/anomalyco/opentui/blob/v0.9.19/packages/rust/crates/opentui/src/widget/painter.rs#L128-L154
[bench]: https://github.com/anomalyco/opentui/blob/v0.9.19/packages/rust/crates/opentui/examples/bench.rs
[scene]: https://github.com/anomalyco/opentui/blob/v0.9.19/packages/native/src/scene.zig#L2030-L2050
[diff]: https://github.com/anomalyco/opentui/blob/v0.9.19/packages/native/src/renderer.zig#L2731-L2916
[drain]: https://github.com/anomalyco/opentui/blob/v0.9.19/packages/native/src/session.zig#L1444-L1487
[session]: https://github.com/anomalyco/opentui/blob/v0.9.19/packages/native/src/session.zig#L279
[sync]: https://github.com/anomalyco/opentui/blob/v0.9.19/packages/native/src/terminal.zig#L1615-L1623
[width]: https://github.com/anomalyco/opentui/blob/v0.9.19/packages/native/src/terminal.zig#L1295-L1322
