use opentui::prelude::*;
use opentui::widget::LineColor;
use shared::KEY_STEP;
use shared::diff::{LINES, line};

/// The library's `Diff` widget does not fit, because it computes the colours by itself. This uses the
/// same parts: one `Code` view with all the text, and `LineNumbers` for the lines' backgrounds. The
/// data has its own numbers, so those of the library are off.
pub fn build(app: &App) {
    let code = Code::new(app).grow(1.0);
    let diff = LineNumbers::new(app, &code).show_line_numbers(false).grow(1.0);
    let mut spans = Vec::new();
    for (i, line) in (0..LINES).map(line).enumerate() {
        if i > 0 {
            spans.push("\n".into());
        }
        let bg = line.bg.map(crate::color);
        if let Some(bg) = bg {
            diff.line_color(i as u32, LineColor::new(None, bg));
        }
        // Text that is already highlighted goes into the buffer directly. Spans without a background
        // would cover the line's.
        spans.extend(line.spans.into_iter().map(|span| {
            let style = Style { fg: span.fg.map(crate::color), bg, ..Style::new() };
            Span::raw(span.text).style(style)
        }));
    }
    code.buffer().set_spans(&spans).expect("the text buffer accepts the diff");
    app.root().add(&diff);

    app.on_key(move |_, key| {
        if key.matches(KeyCode::Char(KEY_STEP)) {
            code.scroll_to(code.scroll_position() + 1);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{SIZES, app, assert_shows};
    use shared::diff::expected;

    #[test]
    fn shows_every_step_to_the_end() {
        for (cols, rows) in SIZES {
            let app = app(cols, rows);
            build(&app);
            assert_shows(&app, &expected(cols, rows, 0));
            let end = LINES - usize::from(rows);
            for top in 1..=end + 1 {
                app.press("space");
                assert_shows(&app, &expected(cols, rows, top.min(end)));
            }
        }
    }

    #[test]
    fn follows_a_resize() {
        let app = app(200, 60);
        build(&app);
        app.type_text(&KEY_STEP.to_string().repeat(100));
        for (cols, rows) in [(200, 60), (80, 24), (120, 40)] {
            app.resize(cols, rows);
            assert_shows(&app, &expected(cols, rows, 100));
        }
    }
}
