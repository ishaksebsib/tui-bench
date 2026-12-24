//! Compares what an app draws without a terminal with the answer key.

use opentui::prelude::*;
use opentui::testing::TestApp;
use shared::{Cell, Rgb, Screen};

pub const SIZES: [(u16, u16); 3] = [(80, 24), (120, 40), (200, 60)];

/// An app with the options of the real one.
pub fn app(cols: u16, rows: u16) -> TestApp {
    TestApp::with_options(cols, rows, crate::options())
}

/// Draws a frame and compares every cell.
#[track_caller]
pub fn assert_shows(app: &TestApp, expected: &Screen) {
    let capture = app.render();
    let cells = capture.cells.iter().map(|cell| {
        assert_eq!(cell.attributes, Attributes::NONE, "{cell:?}");
        // The second cell of a wide character is empty here and a space in the answer key.
        let mut symbol = cell.symbol.chars();
        let (ch, mark) = (symbol.next().unwrap_or(' '), symbol.next());
        assert_eq!(symbol.next(), None, "{cell:?}");
        // The renderer writes a fully transparent background as the terminal's default.
        let bg = if cell.bg == Color::TRANSPARENT { None } else { rgb(cell.bg, Color::DEFAULT_BACKGROUND) };
        Cell { ch, mark, fg: rgb(cell.fg, Color::DEFAULT_FOREGROUND), bg }
    });
    let actual = Screen { cols: capture.width as u16, rows: capture.height as u16, cells: cells.collect() };
    assert_eq!(actual.to_string(), expected.to_string());
    for (i, (actual, expected)) in actual.cells.iter().zip(&expected.cells).enumerate() {
        let (x, y) = (i % capture.width as usize, i / capture.width as usize);
        assert!(actual.looks_like(expected), "at {x},{y}: {actual:?} is not {expected:?}");
    }
}

/// `None` for the terminal's default. Panics on palette colours, which the benchmark does not use.
fn rgb(color: Color, default: Color) -> Option<Rgb> {
    if color == default {
        return None;
    }
    assert_eq!(color, Color::rgb(color.r, color.g, color.b), "not a 24-bit colour");
    Some(Rgb(color.r, color.g, color.b))
}
