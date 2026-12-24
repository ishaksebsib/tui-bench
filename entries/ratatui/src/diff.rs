//! A coloured code diff that scrolls one line per step.

use crossterm::event::KeyCode;
use ratatui::Frame;
use ratatui::style::Style;
use ratatui::text::{Line, Span};

use crate::{App, color};

pub struct Diff {
    /// Built once, because the diff never changes.
    lines: Vec<Line<'static>>,
    top: usize,
}

impl Diff {
    pub fn new() -> Self {
        Self { lines: (0..shared::diff::LINES).map(|i| line(shared::diff::line(i))).collect(), top: 0 }
    }
}

fn line(line: shared::diff::Line) -> Line<'static> {
    let span = |span: shared::diff::Span| Span::styled(span.text, Style { fg: span.fg.map(color), ..Style::new() });
    Line::from_iter(line.spans.into_iter().map(span)).style(Style { bg: line.bg.map(color), ..Style::new() })
}

impl App for Diff {
    fn on_key(&mut self, key: KeyCode) {
        if key == KeyCode::Char(shared::KEY_STEP) {
            self.top += 1;
        }
    }

    /// Each visible line is a widget of its own. `Paragraph` has a scroll offset, but it colours
    /// the background only behind the text, while a `Line` fills its whole row.
    fn render(&mut self, frame: &mut Frame) {
        let area = frame.area();
        self.top = self.top.min(self.lines.len().saturating_sub(area.height.into()));
        for (line, row) in self.lines[self.top..].iter().zip(area.rows()) {
            frame.render_widget(line, row);
        }
    }
}

#[cfg(test)]
mod tests {
    use shared::diff::{LINES, expected};

    use super::*;
    use crate::testing::{SIZES, assert_same, draw, terminal};

    #[test]
    fn matches_the_expected_screen_to_the_end() {
        for (cols, rows) in SIZES {
            let (mut terminal, mut app) = (terminal(cols, rows), Diff::new());
            for step in 0..LINES + 5 {
                let screen = draw(&mut terminal, &mut app);
                let top = step.min(LINES - usize::from(rows));
                if step < 100 || step % 97 == 0 || step > LINES - 100 {
                    assert_same(&screen, &expected(cols, rows, top), &format!("{cols}x{rows}, line {top}"));
                }
                app.on_key(KeyCode::Char(' '));
            }
        }
    }
}
