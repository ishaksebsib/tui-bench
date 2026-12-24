//! Every cell shows a new character in a new colour at each step.

use crossterm::event::KeyCode;
use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::Widget;

use crate::{App, color};

#[derive(Default)]
pub struct Full {
    step: u64,
}

impl App for Full {
    fn on_key(&mut self, key: KeyCode) {
        if key == KeyCode::Char(shared::KEY_STEP) {
            self.step += 1;
        }
    }

    fn render(&mut self, frame: &mut Frame) {
        frame.render_widget(&*self, frame.area());
    }
}

/// A custom widget that sets the cells itself, like ratatui's own colors-rgb example.
impl Widget for &Full {
    fn render(self, area: Rect, buf: &mut Buffer) {
        for y in area.top()..area.bottom() {
            for x in area.left()..area.right() {
                let (ch, fg) = shared::full::cell(x, y, self.step);
                buf[(x, y)].set_char(ch).set_fg(color(fg));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{SIZES, assert_same, draw, terminal};

    #[test]
    fn matches_the_expected_screen() {
        for (cols, rows) in SIZES {
            let (mut terminal, mut app) = (terminal(cols, rows), Full::default());
            for step in 0..=100 {
                let screen = draw(&mut terminal, &mut app);
                assert_same(&screen, &shared::full::expected(cols, rows, step), &format!("{cols}x{rows}, step {step}"));
                app.on_key(KeyCode::Char(' '));
            }
        }
    }
}
