//! W7: a coloured code diff that scrolls one line per step. No line is wider than 80 columns.
//!
//! The colours are part of the data, as if a highlighter had already run.

use crate::{Rgb, Screen};

pub const LINES: usize = 2000;

const GUTTER: Rgb = Rgb(108, 112, 134);
const KEYWORD: Rgb = Rgb(203, 166, 247);
const FUNCTION: Rgb = Rgb(137, 180, 250);
const STRING: Rgb = Rgb(166, 227, 161);
const NUMBER: Rgb = Rgb(250, 179, 135);
const COMMENT: Rgb = Rgb(127, 132, 156);
const ADDED_BG: Rgb = Rgb(31, 61, 43);
const REMOVED_BG: Rgb = Rgb(69, 36, 42);

pub struct Span {
    pub text: String,
    pub fg: Option<Rgb>,
}

pub struct Line {
    pub spans: Vec<Span>,
    /// Covers the whole width of the screen.
    pub bg: Option<Rgb>,
}

/// One of the [`LINES`] lines of the diff.
pub fn line(i: usize) -> Line {
    let (sign, bg) = match i % 9 {
        3 | 4 => ("-", Some(REMOVED_BG)),
        5..=7 => ("+", Some(ADDED_BG)),
        _ => (" ", None),
    };
    let mut spans = Vec::new();
    let mut add = |text: String, fg| spans.push(Span { text, fg });
    add(format!("{:>5} {sign} ", i + 1), Some(GUTTER));
    match i % 7 {
        0 => {
            add("fn ".into(), Some(KEYWORD));
            add(format!("update_{i}"), Some(FUNCTION));
            add("(state: &mut State) {".into(), None);
        }
        1 => {
            add("    let ".into(), Some(KEYWORD));
            add("limit = ".into(), None);
            add(format!("{}", i * 37 % 1000), Some(NUMBER));
            add(";".into(), None);
        }
        2 => add(format!("    // keep the last {} frames", i % 60), Some(COMMENT)),
        3 => {
            add("    if ".into(), Some(KEYWORD));
            add("state.frames.len() > limit {".into(), None);
        }
        4 => {
            add("        state.".into(), None);
            add("report".into(), Some(FUNCTION));
            add("(".into(), None);
            add(format!("\"dropped frame {i}\""), Some(STRING));
            add(");".into(), None);
        }
        5 => add("    }".into(), None),
        _ => add("}".into(), None),
    }
    Line { spans, bg }
}

/// The screen with line `top` in its first row.
pub fn expected(cols: u16, rows: u16, top: usize) -> Screen {
    let mut screen = Screen::blank(cols, rows);
    for (y, i) in (0..rows).zip(top..LINES) {
        let line = line(i);
        if let Some(bg) = line.bg {
            screen.fill_row(y, bg);
        }
        let mut x = 0;
        for span in &line.spans {
            screen.put_on(x, y, &span.text, span.fg, line.bg);
            x += span.text.len() as u16;
        }
    }
    screen
}
