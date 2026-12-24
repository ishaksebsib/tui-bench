//! The coding agent's screen for W8: a long conversation above an input box.
//!
//! The input box is the bottom three rows: a plain, empty border. The conversation fills the
//! rest and shows its end. Each message is an accent-coloured name on its own row, then its
//! wrapped text, with one empty row between messages. The terminal's cursor is visible at the
//! start of the input.

use crate::text::{Script, sentence, wrap};
use crate::{ACCENT, Screen};

pub const MESSAGES: usize = 500;

pub struct Message {
    pub name: &'static str,
    pub text: String,
}

/// One of the [`MESSAGES`] messages. You and the agent take turns.
pub fn message(i: usize) -> Message {
    if i.is_multiple_of(2) {
        Message { name: "You", text: sentence(i * 13, 6 + i % 17, Script::Ascii) }
    } else {
        let (first, second) = (20 + i * 7 % 50, 10 + i * 3 % 40);
        let text =
            format!("{}\n{}", sentence(i * 11, first, Script::Ascii), sentence(i * 11 + first, second, Script::Ascii));
        Message { name: "Agent", text }
    }
}

pub fn expected(cols: u16, rows: u16) -> Screen {
    let mut conversation = Vec::new();
    for (i, message) in (0..MESSAGES).map(message).enumerate() {
        if i > 0 {
            conversation.push((String::new(), None));
        }
        conversation.push((message.name.to_owned(), Some(ACCENT)));
        conversation.extend(wrap(&message.text, cols.into()).into_iter().map(|row| (row, None)));
    }
    let mut screen = Screen::blank(cols, rows);
    let top = conversation.len() - usize::from(rows - 3);
    for (y, (row, color)) in (0..rows - 3).zip(&conversation[top..]) {
        screen.put(0, y, row, *color);
    }
    let bar = "─".repeat(usize::from(cols) - 2);
    screen.put(0, rows - 3, &format!("┌{bar}┐"), None);
    screen.put(0, rows - 2, "│", None);
    screen.put(cols - 1, rows - 2, "│", None);
    screen.put(0, rows - 1, &format!("└{bar}┘"), None);
    screen
}
