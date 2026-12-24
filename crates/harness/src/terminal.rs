//! The terminal an entry talks to: Alacritty's emulator core. It turns output into a screen
//! and answers queries the way a real terminal does, the same for every entry.

use std::cell::{Cell as StdCell, RefCell};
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
    size: Rc<StdCell<Size>>,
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
                num_lines: self.size.get().rows,
                num_cols: self.size.get().cols,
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
    /// The first bytes of a character whose rest has not arrived yet.
    partial: Vec<u8>,
    replies: Rc<RefCell<Vec<u8>>>,
    size: Rc<StdCell<Size>>,
}

impl Terminal {
    pub fn new(cols: u16, rows: u16) -> Terminal {
        let size = Size { cols, rows };
        let replies = Rc::new(RefCell::new(Vec::new()));
        let shared_size = Rc::new(StdCell::new(size));
        let term = Term::new(Config::default(), &size, Replies { size: shared_size.clone(), bytes: replies.clone() });
        Terminal { term, parser: Processor::new(), partial: Vec::new(), replies, size: shared_size }
    }

    /// Processes output and returns what the terminal answers, which is usually nothing.
    ///
    /// Updates inside a synchronized block become visible when the block ends.
    pub fn feed(&mut self, bytes: &[u8]) -> Vec<u8> {
        // vte 0.15 can lose a character that follows one split between two calls, so whole
        // characters are passed on.
        self.partial.extend_from_slice(bytes);
        let complete = self.partial.len() - incomplete_suffix(&self.partial);
        self.parser.advance(&mut self.term, &self.partial[..complete]);
        self.partial.drain(..complete);
        std::mem::take(&mut *self.replies.borrow_mut())
    }

    /// Where the screen differs from the expected one, for error messages.
    pub fn first_difference(&self, expected: &Screen) -> Option<String> {
        for y in 0..expected.rows {
            let row = &self.term.grid()[Line(y.into())];
            for x in 0..expected.cols {
                let cell = &row[Column(x.into())];
                let (mark, more_marks) = match cell.zerowidth() {
                    Some([mark, rest @ ..]) => (Some(*mark), !rest.is_empty()),
                    _ => (None, false),
                };
                let seen = Cell { ch: cell.c, mark, fg: color(cell.fg), bg: color(cell.bg) };
                let wanted = expected.cell(x, y);
                let plain = cell.flags.difference(LAYOUT).is_empty() && !more_marks;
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

    /// Column and row of the cursor, or `None` while it is hidden.
    pub fn cursor(&self) -> Option<(u16, u16)> {
        let point = self.term.grid().cursor.point;
        self.term.mode().contains(TermMode::SHOW_CURSOR).then_some((point.column.0 as u16, point.line.0 as u16))
    }

    pub fn resize(&mut self, cols: u16, rows: u16) {
        let size = Size { cols, rows };
        self.size.set(size);
        self.term.resize(size);
    }
}

/// How many bytes at the end belong to a UTF-8 character that is not complete.
fn incomplete_suffix(bytes: &[u8]) -> usize {
    let is_start = |byte: &u8| byte & 0b1100_0000 != 0b1000_0000;
    let Some(length) = bytes.iter().rev().take(4).position(is_start).map(|i| i + 1) else { return 0 };
    let needed = match bytes[bytes.len() - length] {
        0xC0..=0xDF => 2,
        0xE0..=0xEF => 3,
        0xF0..=0xF7 => 4,
        _ => 1,
    };
    if length < needed { length } else { 0 }
}

/// Flags that describe how text is laid out in cells. Any other flag is a style.
const LAYOUT: Flags =
    Flags::WRAPLINE.union(Flags::WIDE_CHAR).union(Flags::WIDE_CHAR_SPACER).union(Flags::LEADING_WIDE_CHAR_SPACER);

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

    fn shows(terminal: &Terminal, expected: &Screen) -> bool {
        terminal.first_difference(expected).is_none()
    }

    #[test]
    fn compares_wide_characters_and_marks() {
        let mut expected = Screen::blank(12, 2);
        expected.put(0, 0, "端末 cafe\u{301}", None);
        let mut terminal = Terminal::new(12, 2);
        terminal.feed("端末 cafe\u{301}".as_bytes());
        assert_eq!(terminal.first_difference(&expected), None);
        terminal.feed("\x1b[H端末 cafe".as_bytes());
        assert!(!shows(&terminal, &expected), "a missing accent must not pass");
    }

    #[test]
    fn compares_characters_and_colours() {
        let mut expected = Screen::blank(10, 2);
        expected.put(1, 0, "ab", Some(ACCENT));
        let mut terminal = Terminal::new(10, 2);
        assert!(!shows(&terminal, &expected));
        terminal.feed(b"\x1b[1;2H\x1b[38;2;80;200;120mab\x1b[0m");
        assert_eq!(terminal.first_difference(&expected), None);
        terminal.feed(b"\x1b[1;2Hab");
        assert!(!shows(&terminal, &expected), "the wrong colour must not pass");
        terminal.feed(b"\x1b[1;2H\x1b[1;38;2;80;200;120mab\x1b[0m");
        assert!(!shows(&terminal, &expected), "unexpected bold must not pass");
    }

    /// The kernel splits output anywhere, also inside a character or an escape sequence.
    #[test]
    fn output_may_be_split_anywhere() {
        let text = "\x1b[38;2;80;200;120m端末 cafe\u{301} 🚀 글을 ▶\x1b[0m";
        let mut expected = Screen::blank(40, 2);
        expected.put(0, 0, "端末 cafe\u{301} 🚀 글을 ▶", Some(ACCENT));
        for split in 0..text.len() {
            let mut terminal = Terminal::new(40, 2);
            terminal.feed(&text.as_bytes()[..split]);
            terminal.feed(&text.as_bytes()[split..]);
            assert_eq!(terminal.first_difference(&expected), None, "split at byte {split}");
        }
    }

    #[test]
    fn synchronized_updates_show_when_they_end() {
        let mut expected = Screen::blank(10, 2);
        expected.put(0, 0, "x", None);
        let mut terminal = Terminal::new(10, 2);
        terminal.feed(b"\x1b[?2026h\x1b[1;1Hx");
        assert!(!shows(&terminal, &expected));
        terminal.feed(b"\x1b[?2026l");
        assert!(shows(&terminal, &expected));
    }

    #[test]
    fn answers_queries() {
        let mut terminal = Terminal::new(10, 2);
        assert!(terminal.feed(b"\x1b[c").starts_with(b"\x1b[?"));
        assert_eq!(terminal.feed(b"\x1b]11;?\x07"), b"\x1b]11;rgb:1818/1818/1818\x07");
        assert_eq!(terminal.feed(b"\x1b[14t"), b"\x1b[4;36;90t");
    }
}
