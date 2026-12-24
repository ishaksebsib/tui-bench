//! A coding agent's screen: a long conversation above an input box.

use crossterm::event::KeyCode;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Position};
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::{Block, Paragraph};
use shared::chat::{MESSAGES, Message, message};

use crate::wrapped::wrap;
use crate::{ACCENT, App};

pub struct Chat {
    messages: Vec<Message>,
    /// The messages as wrapped rows. They change only with the width, so they are wrapped once
    /// per width and not once per frame. See `wrapped.rs` for the reason.
    rows: Vec<(String, Style)>,
    width: u16,
}

impl Chat {
    pub fn new() -> Self {
        Self { messages: (0..MESSAGES).map(message).collect(), rows: Vec::new(), width: 0 }
    }

    fn set_width(&mut self, width: u16) {
        if width == self.width {
            return;
        }
        self.width = width;
        self.rows.clear();
        for (i, message) in self.messages.iter().enumerate() {
            if i > 0 {
                self.rows.push((String::new(), Style::new()));
            }
            self.rows.push((message.name.to_owned(), ACCENT.into()));
            self.rows.extend(wrap(&message.text, width).map(|row| (row, Style::new())));
        }
    }
}

impl App for Chat {
    fn on_key(&mut self, _key: KeyCode) {}

    fn render(&mut self, frame: &mut Frame) {
        let [conversation, input] = Layout::vertical([Constraint::Fill(1), Constraint::Length(3)]).areas(frame.area());
        self.set_width(conversation.width);
        // Cut first, so that a `Line` is made only for the visible rows.
        let visible = &self.rows[self.rows.len().saturating_sub(conversation.height.into())..];
        let lines: Vec<Line> = visible.iter().map(|(row, style)| Line::styled(row.as_str(), *style)).collect();
        frame.render_widget(Paragraph::new(lines), conversation);
        frame.render_widget(Block::bordered(), input);
        frame.set_cursor_position(Position::new(input.x + 1, input.y + 1));
    }
}

#[cfg(test)]
mod tests {
    use shared::chat::expected;

    use super::*;
    use crate::testing::{SIZES, assert_same, draw, terminal};

    #[test]
    fn shows_the_end_of_the_conversation() {
        for (cols, rows) in SIZES {
            let mut terminal = terminal(cols, rows);
            assert_same(&draw(&mut terminal, &mut Chat::new()), &expected(cols, rows), &format!("{cols}x{rows}"));
            assert!(terminal.backend().cursor_visible());
            assert_eq!(terminal.backend().cursor_position(), Position::new(1, rows - 2));
        }
    }

    #[test]
    fn wraps_everything_again_after_a_resize() {
        let (mut terminal, mut chat) = (terminal(120, 40), Chat::new());
        for cols in [120, 100, 120, 80] {
            terminal.backend_mut().resize(cols, 40);
            assert_same(&draw(&mut terminal, &mut chat), &expected(cols, 40), &format!("{cols} columns"));
        }
    }

    #[test]
    fn any_size_renders() {
        for (cols, rows) in [(200, 60), (100, 10), (2, 4), (1, 1)] {
            draw(&mut terminal(cols, rows), &mut Chat::new());
        }
    }
}
