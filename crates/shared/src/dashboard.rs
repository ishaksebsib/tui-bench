//! The dashboard: a grid of bordered panels that fills the screen.
//!
//! Each panel has a centred title in its top border and one line per free row: a
//! default-coloured label followed by an accent-coloured value. Only the first value of
//! the first panel, the counter, ever changes.

use crate::{ACCENT, Screen};

pub const COLUMNS: u16 = 5;
pub const ROWS: u16 = 4;
pub const PANELS: usize = (COLUMNS * ROWS) as usize;

const LABEL_WIDTH: usize = 8;
const VALUE_WIDTH: usize = 6;
const LABELS: [&str; 13] = [
    "requests", "cpu", "memory", "disk", "net in", "net out", "load", "procs", "threads", "temp", "uptime", "errors",
    "queue",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// Padded, so the value starts right after it.
    pub label: String,
    /// Padded on the left. Drawn in [`ACCENT`].
    pub value: String,
}

/// For example `" srv 07 "`, spaces included.
pub fn title(panel: usize) -> String {
    format!(" srv {panel:02} ")
}

/// The counter's text after `count` steps.
pub fn counter(count: u64) -> String {
    format!("{count:>VALUE_WIDTH$}")
}

/// The lines of one panel with `height` free rows. Line 0 of panel 0 shows the counter at 0.
pub fn lines(panel: usize, height: u16) -> Vec<Line> {
    LABELS
        .iter()
        .take(height as usize)
        .enumerate()
        .map(|(row, label)| {
            let value =
                if (panel, row) == (0, 0) { 0 } else { (panel as u64 * 7919 + row as u64 * 104_729 + 137) % 100_000 };
            Line { label: format!("{label:<LABEL_WIDTH$}"), value: counter(value) }
        })
        .collect()
}

/// The exact screen after `count` steps. The size must divide evenly into the grid, so that
/// no library's rounding rules matter.
pub fn expected(cols: u16, rows: u16, count: u64) -> Screen {
    assert!(cols.is_multiple_of(COLUMNS) && rows.is_multiple_of(ROWS), "{cols}x{rows} does not fit the grid");
    let (width, height) = (cols / COLUMNS, rows / ROWS);
    let mut screen = Screen::blank(cols, rows);
    for panel in 0..PANELS {
        let x = panel as u16 % COLUMNS * width;
        let y = panel as u16 / COLUMNS * height;
        let bar = "─".repeat(width as usize - 2);
        screen.put(x, y, &format!("┌{bar}┐"), None);
        screen.put(x, y + height - 1, &format!("└{bar}┘"), None);
        for row in y + 1..y + height - 1 {
            screen.put(x, row, "│", None);
            screen.put(x + width - 1, row, "│", None);
        }
        let title = title(panel);
        screen.put(x + (width - title.len() as u16) / 2, y, &title, None);
        for (row, line) in (y + 1..).zip(lines(panel, height - 2)) {
            screen.put(x + 1, row, &line.label, None);
            let value = if (panel, row) == (0, 1) { counter(count) } else { line.value };
            screen.put(x + 1 + LABEL_WIDTH as u16, row, &value, Some(ACCENT));
        }
    }
    screen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_changes_only_the_counter() {
        for (cols, rows) in [(80, 24), (120, 40), (200, 60)] {
            let (before, after) = (expected(cols, rows, 0), expected(cols, rows, 1));
            let changed = before.cells.iter().zip(&after.cells).filter(|(a, b)| a != b).count();
            assert_eq!(changed, 1, "{cols}x{rows}");
        }
    }

    #[test]
    fn small_screen_looks_right() {
        let screen = expected(80, 24, 42).to_string();
        let top: Vec<&str> = screen.lines().take(2).collect();
        assert!(top[0].starts_with("┌─── srv 00 ───┐┌─── srv 01 ───┐"), "{}", top[0]);
        assert!(top[1].starts_with("│requests    42││"), "{}", top[1]);
    }
}
