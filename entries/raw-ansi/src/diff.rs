use std::fmt::Write;
use std::io;

use shared::diff::{LINES, Line, line};

use crate::terminal::{self, Key, bg, fg};

pub fn run() -> io::Result<()> {
    let (_, rows) = terminal::size()?;
    let lines: Vec<Line> = (0..LINES).map(line).collect();
    let mut top = 0;
    terminal::write(&frame(rows, &lines, top))?;
    terminal::on_keys(|key| {
        if key == Key::Char(shared::KEY_STEP) {
            top = (top + 1).min(lines.len() - usize::from(rows));
            terminal::write(&frame(rows, &lines, top))?;
        }
        Ok(())
    })
}

fn frame(rows: u16, lines: &[Line], top: usize) -> String {
    let mut out = String::new();
    for (y, line) in lines[top..].iter().take(rows.into()).enumerate() {
        write!(out, "\x1b[{};1H{}", y + 1, bg(line.bg)).unwrap();
        for span in &line.spans {
            out.push_str(&fg(span.fg));
            out.push_str(&span.text);
        }
        out.push_str("\x1b[K");
    }
    out + "\x1b[m"
}
