use opentui::prelude::*;
use opentui::widget::ScrollAction;
use shared::KEY_STEP;
use shared::stream::{INITIAL, chunk, text};
use shared::text::Script;

/// Despite its name, `Code` is the library's view for logs and command output. `append` adds only the
/// new text, and without a file type nothing is highlighted.
pub fn build(app: &App, script: Script) {
    let log = Code::new(app).wrap(WrapMode::Word).follow(true).set_code(text(INITIAL, script)).grow(1.0);
    // `follow` keeps the end in view, but setting `wrap` before the first layout counts as a scroll away
    // from it (opentui 0.9.19). Text that is there at the start therefore needs one jump to the end.
    log.perform(ScrollAction::Bottom);
    app.root().add(&log);
    let mut chunks = INITIAL;
    app.on_key(move |_, key| {
        if key.matches(KeyCode::Char(KEY_STEP)) {
            log.append(&chunk(chunks, script));
            chunks += 1;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{SIZES, app, assert_shows};
    use shared::stream::expected;

    fn check_every_step(script: Script) {
        for (cols, rows) in SIZES {
            let app = app(cols, rows);
            build(&app, script);
            assert_shows(&app, &expected(cols, rows, 0, script));
            for step in 1..=400 {
                app.press("space");
                assert_shows(&app, &expected(cols, rows, step, script));
            }
        }
    }

    #[test]
    fn shows_every_step() {
        check_every_step(Script::Ascii);
    }

    #[test]
    fn shows_every_unicode_step() {
        check_every_step(Script::Unicode);
    }

    #[test]
    fn merges_waiting_keys_and_follows_a_resize() {
        let app = app(120, 40);
        build(&app, Script::Ascii);
        app.type_text(&KEY_STEP.to_string().repeat(1000));
        for (cols, rows) in [(120, 40), (80, 24), (200, 60)] {
            app.resize(cols, rows);
            assert_shows(&app, &expected(cols, rows, 1000, Script::Ascii));
        }
    }
}
