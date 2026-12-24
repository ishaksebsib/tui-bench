use opentui::prelude::*;
use shared::list::{SELECTED_BG, item};
use shared::{ACCENT, text::Script};

/// `Select` keeps the selection in the middle and marks it with `▶` by itself. Its own keys include
/// `j` and `k`.
pub fn build(app: &App, items: usize, script: Script) {
    let list = Select::new(app)
        .options((0..items).map(|i| item(i, script)))
        .show_description(false)
        .selected_colors(crate::color(ACCENT), crate::color(SELECTED_BG))
        .grow(1.0);
    app.root().add(&list);
    list.focus();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{SIZES, app, assert_shows};
    use shared::list::{KEY_DOWN, KEY_UP, expected};

    #[test]
    fn shows_every_step_near_both_ends() {
        for (cols, rows) in SIZES {
            for (items, script) in [(100, Script::Ascii), (100, Script::Unicode)] {
                let app = app(cols, rows);
                build(&app, items, script);
                assert_shows(&app, &expected(cols, rows, items, 0, script));
                // One key more than there are items: the selection stops at the end.
                for step in 1..=items {
                    app.type_text(&KEY_DOWN.to_string());
                    assert_shows(&app, &expected(cols, rows, items, step.min(items - 1), script));
                }
                for step in 1..=items {
                    app.type_text(&KEY_UP.to_string());
                    assert_shows(&app, &expected(cols, rows, items, (items - 1).saturating_sub(step), script));
                }
            }
        }
    }

    #[test]
    fn merges_waiting_keys_in_long_lists() {
        for items in [10_000, 100_000] {
            let app = app(120, 40);
            build(&app, items, Script::Ascii);
            app.type_text(&KEY_DOWN.to_string().repeat(2000));
            assert_shows(&app, &expected(120, 40, items, 2000, Script::Ascii));
            app.type_text(&KEY_UP.to_string().repeat(300));
            assert_shows(&app, &expected(120, 40, items, 1700, Script::Ascii));
        }
    }
}
