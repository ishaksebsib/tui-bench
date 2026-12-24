//! Words are appended to a wrapped text that follows its end.

use crossterm::event::KeyCode;
use ratatui::Frame;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;
use shared::stream::{INITIAL, chunk};
use shared::text::Script;

use crate::App;
use crate::wrapped::WrappedText;

pub struct Stream {
    script: Script,
    text: WrappedText,
    chunks: usize,
}

impl Stream {
    pub fn new(script: Script) -> Self {
        let mut stream = Self { script, text: WrappedText::default(), chunks: 0 };
        (0..INITIAL).for_each(|_| stream.append());
        stream
    }

    fn append(&mut self) {
        self.text.push_str(&chunk(self.chunks, self.script));
        self.chunks += 1;
    }
}

impl App for Stream {
    fn on_key(&mut self, key: KeyCode) {
        if key == KeyCode::Char(shared::KEY_STEP) {
            self.append();
        }
    }

    fn render(&mut self, frame: &mut Frame) {
        let area = frame.area();
        self.text.set_width(area.width);
        let rows = self.text.rows();
        let visible = &rows[rows.len().saturating_sub(area.height.into())..];
        let lines: Vec<Line> = visible.iter().map(|row| Line::raw(row.as_str())).collect();
        frame.render_widget(Paragraph::new(lines), area);
    }
}

#[cfg(test)]
mod tests {
    use shared::stream::expected;

    use super::*;
    use crate::testing::{SIZES, assert_same, draw, terminal};

    fn check(script: Script, batch: usize, frames: usize) {
        for (cols, rows) in SIZES {
            let (mut terminal, mut app) = (terminal(cols, rows), Stream::new(script));
            for step in (0..frames).map(|frame| frame * batch) {
                let context = format!("{cols}x{rows}, {script:?}, step {step}");
                assert_same(&draw(&mut terminal, &mut app), &expected(cols, rows, step, script), &context);
                (0..batch).for_each(|_| app.on_key(KeyCode::Char(' ')));
            }
        }
    }

    #[test]
    fn appends_one_by_one() {
        check(Script::Ascii, 1, 300);
        check(Script::Unicode, 1, 300);
    }

    /// Batches longer than a line of text, so one frame adds several lines.
    #[test]
    fn merges_waiting_chunks() {
        check(Script::Ascii, 150, 15);
        check(Script::Unicode, 150, 15);
    }

    #[test]
    fn wraps_again_after_a_resize() {
        let (mut terminal, mut app) = (terminal(120, 40), Stream::new(Script::Unicode));
        for (step, cols) in [120, 100, 80, 120].into_iter().enumerate() {
            terminal.backend_mut().resize(cols, 40);
            let expected = expected(cols, 40, step, Script::Unicode);
            assert_same(&draw(&mut terminal, &mut app), &expected, &format!("{cols} columns"));
            app.on_key(KeyCode::Char(' '));
        }
    }
}
