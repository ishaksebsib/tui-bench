//! W5: a long list with one selected item. It fills the screen, without a border.
//!
//! Each row is three columns of marker, then the item's text. The selected row has the marker
//! `▶` in its second column, accent-coloured text and a coloured background across the whole
//! width. The selection stays in the middle of the screen, except near both ends of the list.

use crate::text::{Script, sentence};
use crate::{ACCENT, Rgb, Screen};

pub const SELECTED_BG: Rgb = Rgb(40, 60, 50);
/// Selects the next item.
pub const KEY_DOWN: char = 'j';
/// Selects the previous item.
pub const KEY_UP: char = 'k';

pub fn item(i: usize, script: Script) -> String {
    format!("item {i:06}  {}", sentence(i, 4 + i % 4, script))
}

/// Item 0 is selected at the start.
pub fn expected(cols: u16, rows: u16, items: usize, selected: usize, script: Script) -> Screen {
    let mut screen = Screen::blank(cols, rows);
    let visible = usize::from(rows);
    let offset = selected.saturating_sub(visible / 2).min(items.saturating_sub(visible));
    for (y, i) in (0..rows).zip(offset..items) {
        let text = item(i, script);
        if i == selected {
            screen.fill_row(y, SELECTED_BG);
            screen.put_on(1, y, "▶", Some(ACCENT), Some(SELECTED_BG));
            screen.put_on(3, y, &text, Some(ACCENT), Some(SELECTED_BG));
        } else {
            screen.put(3, y, &text, None);
        }
    }
    screen
}
