//! Draws an app without a terminal and compares the result with the answer key.

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::style::{Color, Modifier};
use ratatui::text::Span;
use shared::{Rgb, Screen};

use crate::App;

pub const SIZES: [(u16, u16); 3] = [(80, 24), (120, 40), (200, 60)];

pub fn terminal(cols: u16, rows: u16) -> Terminal<TestBackend> {
    Terminal::new(TestBackend::new(cols, rows)).unwrap()
}

/// Draws one frame and reads it from ratatui's buffer. `TestBackend` keeps a copy with only the
/// changes applied, but unlike a terminal it does not clear a cell that a wide character covers.
/// The harness checks the written changes with a real terminal emulator.
pub fn draw(terminal: &mut Terminal<TestBackend>, app: &mut impl App) -> Screen {
    screen(terminal.draw(|frame| app.render(frame)).unwrap().buffer)
}

#[track_caller]
pub fn assert_same(actual: &Screen, expected: &Screen, context: &str) {
    assert_eq!((actual.cols, actual.rows), (expected.cols, expected.rows), "{context}");
    for (i, (a, e)) in actual.cells.iter().zip(&expected.cells).enumerate() {
        let (x, y) = (i % usize::from(actual.cols), i / usize::from(actual.cols));
        assert!(a.looks_like(e), "{context}: {a:?} instead of {e:?} at {x},{y}\n{actual}\ninstead of\n{expected}");
    }
}

fn screen(buffer: &Buffer) -> Screen {
    let mut screen = Screen::blank(buffer.area.width, buffer.area.height);
    for y in 0..screen.rows {
        let mut x = 0;
        while x < screen.cols {
            let cell = &buffer[(x, y)];
            assert_eq!(cell.modifier, Modifier::empty());
            let (fg, bg) = (rgb(cell.fg), rgb(cell.bg));
            screen.put_on(x, y, cell.symbol(), fg, bg);
            // Skips the cell behind a wide character, which `put_on` has filled.
            x += Span::raw(cell.symbol()).width() as u16;
        }
    }
    screen
}

fn rgb(color: Color) -> Option<Rgb> {
    match color {
        Color::Reset => None,
        Color::Rgb(r, g, b) => Some(Rgb(r, g, b)),
        other => panic!("unexpected colour {other:?}"),
    }
}
