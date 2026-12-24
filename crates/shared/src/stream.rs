//! W6: words are appended to a wrapped text that fills the screen and follows its end.

use crate::Screen;
use crate::text::{Script, word, wrap};

/// Chunks that are already there at the start, enough to fill every screen size.
pub const INITIAL: usize = 2000;

/// Chunk number `i`: one word with the space or line break before it. The text never ends in a
/// line break, because libraries disagree about showing the empty last line.
pub fn chunk(i: usize, script: Script) -> String {
    let before = match i {
        0 => "",
        _ if i.is_multiple_of(67) => "\n",
        _ => " ",
    };
    format!("{before}{}", word(i, script))
}

pub fn text(chunks: usize, script: Script) -> String {
    (0..chunks).map(|i| chunk(i, script)).collect()
}

/// The screen after `steps` more chunks: the last rows of the wrapped text.
pub fn expected(cols: u16, rows: u16, steps: usize, script: Script) -> Screen {
    let lines = wrap(&text(INITIAL + steps, script), cols.into());
    let mut screen = Screen::blank(cols, rows);
    for (y, line) in (0..rows).zip(&lines[lines.len() - usize::from(rows)..]) {
        screen.put(0, y, line, None);
    }
    screen
}
