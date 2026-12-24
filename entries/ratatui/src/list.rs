//! A long list whose selection stays in the middle of the screen.

use crossterm::event::KeyCode;
use ratatui::Frame;
use ratatui::style::Style;
use ratatui::widgets::{List, ListState};
use shared::list::{KEY_DOWN, KEY_UP, SELECTED_BG};
use shared::text::Script;

use crate::{ACCENT, App, color};

pub struct ItemList {
    /// Built once and rendered by reference, because the items never change. Building it in
    /// every frame, as the small official examples do, would convert all items each time.
    list: List<'static>,
    /// The selection and the scroll offset.
    state: ListState,
}

impl ItemList {
    pub fn new(items: usize, script: Script) -> Self {
        let list = List::new((0..items).map(|i| shared::list::item(i, script)))
            .highlight_symbol(" ▶ ")
            .highlight_style(Style::new().fg(ACCENT).bg(color(SELECTED_BG)));
        Self { list, state: ListState::default().with_selected(Some(0)) }
    }
}

impl App for ItemList {
    fn on_key(&mut self, key: KeyCode) {
        match key {
            // The list itself stops at the last item, when it is drawn.
            KeyCode::Char(KEY_DOWN) => self.state.select_next(),
            KeyCode::Char(KEY_UP) => self.state.select_previous(),
            _ => {}
        }
    }

    fn render(&mut self, frame: &mut Frame) {
        // Keeps the selection in the middle. `scroll_padding` would do that on the way down, but at
        // even heights it is one row off on the way up. The state's offset is public for such cases.
        let height = usize::from(frame.area().height);
        let selected = self.state.selected().unwrap_or(0).min(self.list.len().saturating_sub(1));
        *self.state.offset_mut() = selected.saturating_sub(height / 2).min(self.list.len().saturating_sub(height));
        frame.render_stateful_widget(&self.list, frame.area(), &mut self.state);
    }
}

#[cfg(test)]
mod tests {
    use shared::list::expected;

    use super::*;
    use crate::testing::{SIZES, assert_same, draw, terminal};

    /// Presses `j` in batches of `batch` keys, one frame each, and checks every frame.
    fn check_down(items: usize, script: Script, batch: usize, frames: usize) {
        for (cols, rows) in SIZES {
            let (mut terminal, mut app) = (terminal(cols, rows), ItemList::new(items, script));
            for frame in 0..frames {
                let selected = (frame * batch).min(items - 1);
                let context = format!("{cols}x{rows}, {script:?}, item {selected} of {items}");
                assert_same(&draw(&mut terminal, &mut app), &expected(cols, rows, items, selected, script), &context);
                (0..batch).for_each(|_| app.on_key(KeyCode::Char(KEY_DOWN)));
            }
        }
    }

    #[test]
    fn scrolls_down_one_by_one() {
        check_down(10_000, Script::Ascii, 1, 200);
        check_down(10_000, Script::Unicode, 1, 200);
    }

    #[test]
    fn stops_at_the_last_item() {
        check_down(100, Script::Ascii, 1, 110);
        check_down(100, Script::Unicode, 1, 110);
        check_down(10, Script::Ascii, 1, 12);
    }

    #[test]
    fn merged_keys_reach_the_end() {
        check_down(10_000, Script::Ascii, 333, 32);
        check_down(100_000, Script::Ascii, 9_973, 12);
    }

    #[test]
    fn scrolls_up_to_the_first_item() {
        check_up(SIZES);
        check_up([(80, 25), (120, 41), (200, 61)]);
    }

    fn check_up(sizes: [(u16, u16); 3]) {
        for (cols, rows) in sizes {
            let (mut terminal, mut app) = (terminal(cols, rows), ItemList::new(100, Script::Ascii));
            app.state.select_last();
            for selected in (0..100).rev() {
                let context = format!("{cols}x{rows}, item {selected}");
                let expected = expected(cols, rows, 100, selected, Script::Ascii);
                assert_same(&draw(&mut terminal, &mut app), &expected, &context);
                app.on_key(KeyCode::Char(KEY_UP));
            }
        }
    }
}
