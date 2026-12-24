//! W4: every cell shows a new character in a new colour at each step.

use crate::{Cell, Rgb, Screen};

/// Neighbouring cells share a colour in runs of four, like highlighted code.
const COLORS: [Rgb; 6] = [
    Rgb(243, 139, 168),
    Rgb(250, 179, 135),
    Rgb(249, 226, 175),
    Rgb(166, 227, 161),
    Rgb(137, 180, 250),
    Rgb(203, 166, 247),
];

/// The character and its colour at one position after `step` steps. Never a space.
pub fn cell(x: u16, y: u16, step: u64) -> (char, Rgb) {
    let (x, y, step) = (u64::from(x), u64::from(y), step);
    let ch = b'!' + ((x + y * 3 + step) % 94) as u8;
    (ch as char, COLORS[((x / 4 + y + step) % COLORS.len() as u64) as usize])
}

pub fn expected(cols: u16, rows: u16, step: u64) -> Screen {
    let mut screen = Screen::blank(cols, rows);
    for y in 0..rows {
        for x in 0..cols {
            let (ch, color) = cell(x, y, step);
            screen.set(x, y, Cell { ch, fg: Some(color), ..Cell::BLANK });
        }
    }
    screen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cell_changes_character_and_colour() {
        for step in 0..200 {
            let (before, after) = (expected(120, 40, step), expected(120, 40, step + 1));
            assert!(before.cells.iter().zip(&after.cells).all(|(a, b)| a.ch != b.ch && a.fg != b.fg));
        }
    }
}
