//! The terminal an entry talks to: Alacritty's emulator core. It turns output into a screen
//! and answers queries the way a real terminal does, the same for every entry.

use std::cell::RefCell;
use std::rc::Rc;

use alacritty_terminal::event::{Event, EventListener, WindowSize};
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::term::{Config, Term, TermMode};
use alacritty_terminal::vte::ansi::{Color, NamedColor, Processor, Rgb as VteRgb};
use shared::{Cell, Rgb, Screen};

use crate::pty::CELL_PIXELS;

#[derive(Clone, Copy)]
struct Size {
    cols: u16,
    rows: u16,
}

impl Dimensions for Size {
    fn total_lines(&self) -> usize {
        self.rows.into()
    }
    fn screen_lines(&self) -> usize {
        self.rows.into()
    }
    fn columns(&self) -> usize {
        self.cols.into()
    }
}

#[derive(Clone)]
struct Replies {
    size: Size,
    bytes: Rc<RefCell<Vec<u8>>>,
}

impl EventListener for Replies {
    fn send_event(&self, event: Event) {
        let text = match event {
            Event::PtyWrite(text) => text,
            Event::ColorRequest(index, format) => format(match index {
                i if i == NamedColor::Background as usize => VteRgb { r: 24, g: 24, b: 24 },
                _ => VteRgb { r: 216, g: 216, b: 216 },
            }),
            Event::TextAreaSizeRequest(format) => format(WindowSize {
                num_lines: self.size.rows,
                num_cols: self.size.cols,
                cell_width: CELL_PIXELS.0,
                cell_height: CELL_PIXELS.1,
            }),
            _ => return,
        };
        self.bytes.borrow_mut().extend_from_slice(text.as_bytes());
    }
}

pub struct Terminal {
    term: Term<Replies>,
    parser: Processor,
    replies: Rc<RefCell<Vec<u8>>>,
    size: Size,
}

impl Terminal {
    pub fn new(cols: u16, rows: u16) -> Terminal {
        let size = Size { cols, rows };
        let replies = Rc::new(RefCell::new(Vec::new()));
        let term = Term::new(Config::default(), &size, Replies { size, bytes: replies.clone() });
        Terminal { term, parser: Processor::new(), replies, size }
    }

    /// Processes output and returns what the terminal answers, which is usually nothing.
    ///
    /// Updates inside a synchronized block become visible when the block ends.
    pub fn feed(&mut self, bytes: &[u8]) -> Vec<u8> {
        self.parser.advance(&mut self.term, bytes);
        std::mem::take(&mut *self.replies.borrow_mut())
    }

    pub fn shows(&self, expected: &Screen) -> bool {
        self.first_difference(expected).is_none()
    }

    /// Where the screen differs from the expected one, for error messages.
    pub fn first_difference(&self, expected: &Screen) -> Option<String> {
        for y in 0..self.size.rows {
            let row = &self.term.grid()[Line(y.into())];
            for x in 0..self.size.cols {
                let cell = &row[Column(x.into())];
                let seen = Cell { ch: cell.c, fg: color(cell.fg), bg: color(cell.bg) };
                let wanted = expected.cell(x, y);
                let plain = cell.flags.difference(Flags::WRAPLINE).is_empty() && cell.zerowidth().is_none();
                if !plain || !seen.looks_like(wanted) {
                    return Some(format!("column {x}, row {y}: expected {wanted:?}, got {seen:?} {:?}", cell.flags));
                }
            }
        }
        None
    }

    pub fn in_alternate_screen(&self) -> bool {
        self.term.mode().contains(TermMode::ALT_SCREEN)
    }

    pub fn cursor_visible(&self) -> bool {
        self.term.mode().contains(TermMode::SHOW_CURSOR)
    }
}

/// Default colours become `None`. A palette colour is reported as an unlikely grey, so that it
/// never passes for the 24-bit accent or a default.
fn color(color: Color) -> Option<Rgb> {
    match color {
        Color::Named(NamedColor::Foreground | NamedColor::Background) => None,
        Color::Named(named) => Some(Rgb(1, 1, named as u8)),
        Color::Indexed(index) => Some(Rgb(1, 1, index)),
        Color::Spec(rgb) => Some(Rgb(rgb.r, rgb.g, rgb.b)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::ACCENT;

    #[test]
    fn compares_characters_and_colours() {
        let mut expected = Screen::blank(10, 2);
        expected.put(1, 0, "ab", Some(ACCENT));
        let mut terminal = Terminal::new(10, 2);
        assert!(!terminal.shows(&expected));
        terminal.feed(b"\x1b[1;2H\x1b[38;2;80;200;120mab\x1b[0m");
        assert_eq!(terminal.first_difference(&expected), None);
        terminal.feed(b"\x1b[1;2Hab");
        assert!(!terminal.shows(&expected), "the wrong colour must not pass");
        terminal.feed(b"\x1b[1;2H\x1b[1;38;2;80;200;120mab\x1b[0m");
        assert!(!terminal.shows(&expected), "unexpected bold must not pass");
    }

    #[test]
    fn synchronized_updates_show_when_they_end() {
        let mut expected = Screen::blank(10, 2);
        expected.put(0, 0, "x", None);
        let mut terminal = Terminal::new(10, 2);
        terminal.feed(b"\x1b[?2026h\x1b[1;1Hx");
        assert!(!terminal.shows(&expected));
        terminal.feed(b"\x1b[?2026l");
        assert!(terminal.shows(&expected));
    }

    #[test]
    fn answers_queries() {
        let mut terminal = Terminal::new(10, 2);
        assert!(terminal.feed(b"\x1b[c").starts_with(b"\x1b[?"));
        assert_eq!(terminal.feed(b"\x1b]11;?\x07"), b"\x1b]11;rgb:1818/1818/1818\x07");
        assert_eq!(terminal.feed(b"\x1b[14t"), b"\x1b[4;36;90t");
    }
}
