//! A plain grid of cells: the answer key the harness compares real output with.

use std::fmt;

use unicode_width::UnicodeWidthChar;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgb(pub u8, pub u8, pub u8);

/// `None` as a colour means the terminal's default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    /// A wide character is followed by a cell that holds a space.
    pub ch: char,
    /// A combining mark on top of `ch`.
    pub mark: Option<char>,
    pub fg: Option<Rgb>,
    pub bg: Option<Rgb>,
}

impl Cell {
    pub const BLANK: Cell = Cell { ch: ' ', mark: None, fg: None, bg: None };

    /// Whether both cells look the same. The text colour of a space is invisible.
    pub fn looks_like(&self, other: &Cell) -> bool {
        (self.ch, self.mark, self.bg) == (other.ch, other.mark, other.bg) && (self.ch == ' ' || self.fg == other.fg)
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

    /// Panics outside the screen, because that is a bug in the spec.
    pub fn set(&mut self, x: u16, y: u16, cell: Cell) {
        assert!(x < self.cols && y < self.rows, "{cell:?} does not fit at {x},{y}");
        self.cells[y as usize * self.cols as usize + x as usize] = cell;
    }

    /// Writes text on the default background.
    pub fn put(&mut self, x: u16, y: u16, text: &str, fg: Option<Rgb>) {
        self.put_on(x, y, text, fg, None);
    }

    pub fn put_on(&mut self, mut x: u16, y: u16, text: &str, fg: Option<Rgb>, bg: Option<Rgb>) {
        for ch in text.chars() {
            match ch.width() {
                Some(0) => {
                    let base = *self.cell(x - 1, y);
                    self.set(x - 1, y, Cell { mark: Some(ch), ..base });
                }
                Some(width) => {
                    self.set(x, y, Cell { ch, mark: None, fg, bg });
                    if width == 2 {
                        self.set(x + 1, y, Cell { bg, ..Cell::BLANK });
                    }
                    x += width as u16;
                }
                None => panic!("control character in {text:?}"),
            }
        }
    }

    pub fn fill_row(&mut self, y: u16, bg: Rgb) {
        for x in 0..self.cols {
            self.set(x, y, Cell { bg: Some(bg), ..Cell::BLANK });
        }
    }
}

/// The characters only, one line per row.
impl fmt::Display for Screen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.cells.chunks(self.cols as usize) {
            for cell in row {
                write!(f, "{}{}", cell.ch, cell.mark.map(String::from).unwrap_or_default())?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}
