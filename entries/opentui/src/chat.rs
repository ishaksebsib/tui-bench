use opentui::prelude::*;
use shared::ACCENT;
use shared::chat::{MESSAGES, message};

/// A sticky `ScrollBox` with one widget per message, above an `Input`. The sticky box shows its end, wraps
/// every message anew after a resize, and paints only those in view. The list layout is the documented
/// one for long scrolling content.
pub fn build(app: &App) -> Input {
    let conversation = ScrollBox::new(app)
        .sticky(true)
        .layout_mode(LayoutMode::List)
        .gap(1)
        // The benchmark's screen has no scrollbar.
        .scrollbars(false)
        .grow(1.0);
    for message in (0..MESSAGES).map(message) {
        let text = vec![message.name.fg(crate::color(ACCENT)), "\n".into(), message.text.into()];
        conversation.add(&Text::new(app, text));
    }
    let input = Input::new(app);
    let input_box = View::new(app).border(BorderStyle::Single).height(3).shrink(0.0).child(&input);
    app.root().add(&conversation).add(&input_box);
    // The focused input shows the terminal's cursor.
    input.focus();
    input
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{SIZES, app, assert_shows};
    use shared::chat::expected;

    #[test]
    fn shows_the_end_of_the_conversation() {
        for (cols, rows) in SIZES {
            let app = app(cols, rows);
            let input = build(&app);
            assert_shows(&app, &expected(cols, rows));
            // The cursor stands at the start of the input, inside the border.
            assert_eq!((input.rect().screen_x, input.rect().screen_y), (1.0, f64::from(rows - 2)));
        }
    }

    #[test]
    fn wraps_again_after_a_resize() {
        let app = app(120, 40);
        build(&app);
        for cols in [120, 100, 120, 100, 120] {
            app.resize(cols, 40);
            assert_shows(&app, &expected(cols, 40));
        }
    }
}
