use opentui::prelude::*;
use opentui::widget::Content;
use shared::dashboard::{COLUMNS, Line, PANELS, ROWS, counter, lines, title};
use shared::{ACCENT, KEY_QUIT, KEY_STEP};

pub fn run() -> opentui::Result<()> {
    let app = App::new(options())?;
    build(&app);
    app.run()
}

/// The library's defaults, except for the colours.
fn options() -> AppOptions {
    // The terminal theme draws borders in palette grey, but the benchmark wants the default colour.
    let theme = Theme { border: Color::DEFAULT_FOREGROUND, ..Theme::terminal() };
    // Fairness: `with_theme(theme)` would also skip the default startup query for the terminal's
    // colours. Naming the same theme for dark and light terminals keeps that query.
    AppOptions::default().with_themes(theme, theme)
}

/// Builds the widget tree once. OpenTUI retains it, so a step changes only the `Text` that shows the
/// counter. That schedules a frame, and the library repaints what is affected.
fn build(app: &App) {
    // Every panel holds all its lines, and its border clips those that do not fit. That way the tree
    // stays the same when the terminal is resized.
    let texts: Vec<Vec<Text>> =
        (0..PANELS).map(|panel| lines(panel, u16::MAX).iter().map(|line| line_text(app, line)).collect()).collect();

    for row in 0..ROWS {
        let panels = View::new(app).row().grow(1.0);
        for column in 0..COLUMNS {
            let index = usize::from(row * COLUMNS + column);
            panels.add(&panel(app, index, &texts[index]));
        }
        app.root().add(&panels);
    }

    let counter_text = texts[0][0].clone();
    let mut counter_line = lines(0, 1).remove(0);
    let mut count = 0;
    app.on_key(move |cx, key| {
        if key.matches(KeyCode::Char(KEY_STEP)) {
            count += 1;
            counter_line.value = counter(count);
            counter_text.set_text(content(&counter_line));
        } else if key.matches(KeyCode::Char(KEY_QUIT)) {
            cx.quit();
        }
    });
}

fn panel(app: &App, index: usize, texts: &[Text]) -> View {
    let panel = View::new(app)
        .border(BorderStyle::Single)
        .title(title(index))
        .title_alignment(Alignment::Center)
        .overflow(Overflow::Hidden)
        .grow(1.0);
    for text in texts {
        panel.add(text);
    }
    panel
}

/// One unwrapped row that keeps its height when the panel is too short for all of them.
fn line_text(app: &App, line: &Line) -> Text {
    Text::new(app, content(line)).wrap(WrapMode::None).shrink(0.0)
}

fn content(line: &Line) -> Content {
    let accent = Color::rgb(ACCENT.0, ACCENT.1, ACCENT.2);
    [line.label.as_str().into(), line.value.as_str().fg(accent)].into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use opentui::testing::{Capture, TestApp};
    use shared::dashboard::expected;
    use shared::{Cell, Rgb, Screen};

    /// Panics on anything the benchmark does not allow: other colours, attributes, wide characters.
    fn screen(capture: &Capture) -> Screen {
        let cells = capture.cells.iter().map(|cell| {
            assert_eq!(cell.attributes, Attributes::NONE);
            let mut symbol = cell.symbol.chars();
            let (Some(ch), None) = (symbol.next(), symbol.next()) else { panic!("{cell:?}") };
            let fg = if cell.fg == Color::DEFAULT_FOREGROUND {
                None
            } else {
                assert_eq!(cell.fg, Color::rgb(cell.fg.r, cell.fg.g, cell.fg.b), "not a 24-bit colour");
                Some(Rgb(cell.fg.r, cell.fg.g, cell.fg.b))
            };
            // The renderer writes a fully transparent background as the terminal's default.
            assert!(cell.bg == Color::TRANSPARENT || cell.bg == Color::DEFAULT_BACKGROUND, "{cell:?}");
            Cell { ch, fg, bg: None }
        });
        Screen { cols: capture.width as u16, rows: capture.height as u16, cells: cells.collect() }
    }

    fn assert_matches(app: &TestApp, cols: u16, rows: u16, count: u64) {
        let (actual, expected) = (screen(&app.render()), expected(cols, rows, count));
        assert_eq!(actual.to_string(), expected.to_string(), "{cols}x{rows} after {count} steps");
        for (index, (actual, expected)) in actual.cells.iter().zip(&expected.cells).enumerate() {
            assert!(actual.looks_like(expected), "{cols}x{rows}, cell {index}: {actual:?} is not {expected:?}");
        }
    }

    #[test]
    fn matches_the_expected_screen_after_every_step() {
        for (cols, rows) in [(80, 24), (120, 40), (200, 60)] {
            let app = TestApp::with_options(cols, rows, options());
            build(&app);
            assert_matches(&app, cols, rows, 0);
            for count in 1..=350 {
                app.type_text(&KEY_STEP.to_string());
                assert!(app.needs_frame(), "step {count} asked for no frame");
                assert_matches(&app, cols, rows, count);
                assert!(!app.needs_frame(), "step {count} asked for a second frame");
            }
        }
    }

    #[test]
    fn follows_a_resize() {
        let app = TestApp::with_options(200, 60, options());
        build(&app);
        for (cols, rows) in [(200, 60), (80, 24), (120, 40)] {
            app.resize(cols, rows);
            assert_matches(&app, cols, rows, 0);
        }
    }
}
