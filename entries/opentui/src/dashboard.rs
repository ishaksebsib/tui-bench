use opentui::prelude::*;
use opentui::widget::Content;
use shared::dashboard::{COLUMNS, Line, PANELS, ROWS, counter, lines, title};
use shared::{ACCENT, KEY_STEP};

pub fn build(app: &App) {
    let panels: Vec<View> = (0..PANELS).map(|index| panel(app, index)).collect();
    for row in panels.chunks(COLUMNS.into()) {
        let view = View::new(app).row().grow(1.0);
        for panel in row {
            view.add(panel);
        }
        app.root().add(&view);
    }

    let mut counter_line = lines(0, 1).remove(0);
    let counter_text = line_text(app, &counter_line);
    fill(app, &panels, &counter_text);
    app.on_resize({
        let counter_text = counter_text.clone();
        move |cx, _, _| fill(cx.app(), &panels, &counter_text)
    });

    let mut count = 0;
    app.on_key(move |_, key| {
        if key.matches(KeyCode::Char(KEY_STEP)) {
            count += 1;
            counter_line.value = counter(count);
            counter_text.set_text(content(&counter_line));
        }
    });
}

fn panel(app: &App, index: usize) -> View {
    View::new(app)
        .border(BorderStyle::Single)
        .title(title(index))
        .title_alignment(Alignment::Center)
        .overflow(Overflow::Hidden)
        .grow(1.0)
}

/// Gives every panel the lines that fit. Fairness: the panels could clip lines that do not fit, but
/// hidden widgets still cost work in every frame.
fn fill(app: &App, panels: &[View], counter_text: &Text) {
    // The tallest panel, when the rows do not divide evenly.
    let height = app.size().1.div_ceil(ROWS).saturating_sub(2);
    for (index, panel) in panels.iter().enumerate() {
        panel.clear();
        for (row, line) in lines(index, height).iter().enumerate() {
            // The counter's widget stays the same, so that it keeps its value.
            panel.add(&if (index, row) == (0, 0) { counter_text.clone() } else { line_text(app, line) });
        }
    }
}

/// One unwrapped row that keeps its height when the panel is too short for all of them.
fn line_text(app: &App, line: &Line) -> Text {
    Text::new(app, content(line)).wrap(WrapMode::None).shrink(0.0)
}

fn content(line: &Line) -> Content {
    [line.label.as_str().into(), line.value.as_str().fg(crate::color(ACCENT))].into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{SIZES, app, assert_shows};
    use shared::dashboard::expected;

    #[test]
    fn shows_every_step() {
        for (cols, rows) in SIZES {
            let app = app(cols, rows);
            build(&app);
            assert_shows(&app, &expected(cols, rows, 0));
            for count in 1..=350 {
                app.press("space");
                assert!(app.needs_frame(), "step {count} asked for no frame");
                assert_shows(&app, &expected(cols, rows, count));
                assert!(!app.needs_frame(), "step {count} asked for a second frame");
            }
        }
    }

    #[test]
    fn follows_a_resize() {
        let app = app(200, 60);
        build(&app);
        app.press("space");
        for (cols, rows) in [(200, 60), (80, 24), (120, 40), (200, 60)] {
            app.resize(cols, rows);
            assert_shows(&app, &expected(cols, rows, 1));
        }
    }
}
