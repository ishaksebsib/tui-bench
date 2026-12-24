//! A grid of bordered panels in which one counter changes per step.

use std::io;

use crossterm::event::{self, KeyCode};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Color;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};
use ratatui::{DefaultTerminal, Frame};
use shared::dashboard::{COLUMNS, PANELS, ROWS};
use shared::{KEY_QUIT, KEY_STEP};

const ACCENT: Color = Color::Rgb(shared::ACCENT.0, shared::ACCENT.1, shared::ACCENT.2);

/// The app's data. It is created once and lives between frames; the widgets do not.
/// Ratatui is an immediate-mode library, so `render` describes the whole screen again on
/// every frame, borrowing this text. Keeping finished widgets would be tuning, and
/// formatting text that never changes on every frame would be a handicap.
struct Dashboard {
    panels: Vec<Panel>,
    count: u64,
    should_quit: bool,
}

struct Panel {
    title: String,
    lines: Vec<shared::dashboard::Line>,
}

pub fn run() -> io::Result<()> {
    ratatui::run(|terminal| Dashboard::new().run(terminal))
}

impl Dashboard {
    fn new() -> Self {
        // All lines a panel has. `Paragraph` cuts off those that do not fit.
        let panel = |i| Panel { title: shared::dashboard::title(i), lines: shared::dashboard::lines(i, u16::MAX) };
        Self { panels: (0..PANELS).map(panel).collect(), count: 0, should_quit: false }
    }

    fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.should_quit {
            terminal.draw(|frame| self.render(frame))?;
            self.handle_event()?;
        }
        Ok(())
    }

    /// Blocks until something happens. Handles one event per frame, so queued steps are
    /// never merged. A resize needs no code: the next `draw` picks up the new size.
    fn handle_event(&mut self) -> io::Result<()> {
        if let Some(key) = event::read()?.as_key_press_event() {
            match key.code {
                KeyCode::Char(KEY_STEP) => self.step(),
                KeyCode::Char(KEY_QUIT) => self.should_quit = true,
                _ => {}
            }
        }
        Ok(())
    }

    fn step(&mut self) {
        self.count += 1;
        self.panels[0].lines[0].value = shared::dashboard::counter(self.count);
    }

    fn render(&self, frame: &mut Frame) {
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
        let lines = self.lines.iter().map(|line| {
            let label = Span::raw(line.label.as_str());
            let value = Span::styled(line.value.as_str(), ACCENT);
            Line::from(vec![label, value])
        });
        let block = Block::bordered().title(Line::from(self.title.as_str()).centered());
        frame.render_widget(Paragraph::new(lines.collect::<Vec<_>>()).block(block), area);
    }
}

#[cfg(test)]
mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::buffer::Buffer;
    use ratatui::style::Modifier;
    use shared::{Cell, Rgb, Screen};

    use super::*;

    fn rgb(color: Color) -> Option<Rgb> {
        match color {
            Color::Reset => None,
            Color::Rgb(r, g, b) => Some(Rgb(r, g, b)),
            other => panic!("unexpected colour {other:?}"),
        }
    }

    fn screen(buffer: &Buffer) -> Screen {
        let cells = buffer.content.iter().map(|cell| {
            assert_eq!(cell.modifier, Modifier::empty());
            let mut chars = cell.symbol().chars();
            let ch = chars.next().unwrap();
            assert_eq!(chars.next(), None, "more than one character in a cell");
            Cell { ch, fg: rgb(cell.fg), bg: rgb(cell.bg) }
        });
        Screen { cols: buffer.area.width, rows: buffer.area.height, cells: cells.collect() }
    }

    #[test]
    fn matches_the_expected_screen() {
        for (cols, rows) in [(80, 24), (120, 40), (200, 60)] {
            let mut terminal = Terminal::new(TestBackend::new(cols, rows)).unwrap();
            let mut app = Dashboard::new();
            // Draws every step, like the real app, so the diff between frames is tested too.
            for count in 0..=350 {
                if count > 0 {
                    app.step();
                }
                terminal.draw(|frame| app.render(frame)).unwrap();
                if [0, 1, 9, 10, 350].contains(&count) {
                    let actual = screen(terminal.backend().buffer());
                    let expected = shared::dashboard::expected(cols, rows, count);
                    assert_eq!(actual.to_string(), expected.to_string(), "text at {cols}x{rows}, step {count}");
                    let same = actual.cells.iter().zip(&expected.cells).all(|(a, b)| a.looks_like(b));
                    assert!(same, "colours at {cols}x{rows}, step {count}");
                }
            }
        }
    }

    #[test]
    fn any_size_renders() {
        for (cols, rows) in [(1, 1), (7, 3), (83, 27), (300, 100)] {
            let mut terminal = Terminal::new(TestBackend::new(cols, rows)).unwrap();
            terminal.draw(|frame| Dashboard::new().render(frame)).unwrap();
        }
    }
}
