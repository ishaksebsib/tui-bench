//! A grid of bordered panels in which one counter changes per step.

use crossterm::event::KeyCode;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};
use shared::dashboard::{COLUMNS, PANELS, ROWS};

use crate::{ACCENT, App};

/// The app's data. It is created once and lives between frames; the widgets do not.
/// Ratatui is an immediate-mode library, so `render` describes the whole screen again on
/// every frame, borrowing this text. Keeping finished widgets would be tuning, and
/// formatting text that never changes on every frame would be a handicap.
pub struct Dashboard {
    panels: Vec<Panel>,
    count: u64,
}

struct Panel {
    title: String,
    /// Every line, also those that do not fit now, because the panel may grow.
    lines: Vec<shared::dashboard::Line>,
}

impl Dashboard {
    pub fn new() -> Self {
        let panel = |i| Panel { title: shared::dashboard::title(i), lines: shared::dashboard::lines(i, u16::MAX) };
        Self { panels: (0..PANELS).map(panel).collect(), count: 0 }
    }
}

impl App for Dashboard {
    fn on_key(&mut self, key: KeyCode) {
        if key == KeyCode::Char(shared::KEY_STEP) {
            self.count += 1;
            self.panels[0].lines[0].value = shared::dashboard::counter(self.count);
        }
    }

    fn render(&mut self, frame: &mut Frame) {
        let rows = Layout::vertical([Constraint::Fill(1); ROWS as usize]).split(frame.area());
        let columns = Layout::horizontal([Constraint::Fill(1); COLUMNS as usize]);
        for (row, panels) in rows.iter().zip(self.panels.chunks(COLUMNS as usize)) {
            for (area, panel) in columns.split(*row).iter().zip(panels) {
                panel.render(frame, *area);
            }
        }
    }
}

impl Panel {
    fn render(&self, frame: &mut Frame, area: Rect) {
        let block = Block::bordered().title(Line::from(self.title.as_str()).centered());
        // `Paragraph` would cut off the other lines, but only after we had built them.
        let visible = self.lines.iter().take(block.inner(area).height.into());
        let lines = visible.map(|line| {
            let label = Span::raw(line.label.as_str());
            let value = Span::styled(line.value.as_str(), ACCENT);
            Line::from(vec![label, value])
        });
        frame.render_widget(Paragraph::new(lines.collect::<Vec<_>>()).block(block), area);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{SIZES, assert_same, draw, terminal};

    #[test]
    fn matches_the_expected_screen() {
        for (cols, rows) in SIZES {
            let (mut terminal, mut app) = (terminal(cols, rows), Dashboard::new());
            for count in 0..=350 {
                let screen = draw(&mut terminal, &mut app);
                if [0, 1, 9, 10, 350].contains(&count) {
                    let expected = shared::dashboard::expected(cols, rows, count);
                    assert_same(&screen, &expected, &format!("{cols}x{rows}, step {count}"));
                }
                app.on_key(KeyCode::Char(' '));
            }
        }
    }

    #[test]
    fn follows_a_resize() {
        let (mut terminal, mut app) = (terminal(80, 24), Dashboard::new());
        for (cols, rows) in [(80, 24), (200, 60), (120, 40)] {
            terminal.backend_mut().resize(cols, rows);
            let screen = draw(&mut terminal, &mut app);
            assert_same(&screen, &shared::dashboard::expected(cols, rows, 0), &format!("{cols}x{rows}"));
        }
        for (cols, rows) in [(1, 1), (7, 3), (83, 27)] {
            terminal.backend_mut().resize(cols, rows);
            draw(&mut terminal, &mut app);
        }
    }
}
