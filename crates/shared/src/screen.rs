//! A plain grid of cells: the answer key the harness compares real output with.

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

/// `None` means the terminal's default colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub ch: char,
    pub fg: Option<Rgb>,
    pub bg: Option<Rgb>,
}

impl Cell {
    pub const BLANK: Cell = Cell { ch: ' ', fg: None, bg: None };

    /// Whether both cells look the same. The text colour of a space is invisible.
    pub fn looks_like(&self, other: &Cell) -> bool {
        self.ch == other.ch && self.bg == other.bg && (self.ch == ' ' || self.fg == other.fg)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Screen {
    pub cols: u16,
    pub rows: u16,
    pub cells: Vec<Cell>,
}

impl Screen {
    pub fn blank(cols: u16, rows: u16) -> Screen {
        Screen { cols, rows, cells: vec![Cell::BLANK; cols as usize * rows as usize] }
    }

    pub fn cell(&self, x: u16, y: u16) -> &Cell {
        &self.cells[y as usize * self.cols as usize + x as usize]
    }

    /// Writes single-width text. Panics when it does not fit, because that is a bug in the spec.
    pub fn put(&mut self, x: u16, y: u16, text: &str, fg: Option<Rgb>) {
        for (x, ch) in (x..).zip(text.chars()) {
            assert!(x < self.cols && y < self.rows, "{text:?} does not fit at {x},{y}");
            self.cells[y as usize * self.cols as usize + x as usize] = Cell { ch, fg, bg: None };
        }
    }
}

/// The characters only, one line per row.
impl fmt::Display for Screen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.cells.chunks(self.cols as usize) {
            writeln!(f, "{}", row.iter().map(|cell| cell.ch).collect::<String>())?;
        }
        Ok(())
    }
}
