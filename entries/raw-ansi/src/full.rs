use std::fmt::Write;
use std::io;

use crate::terminal::{self, Key, fg};

pub fn run() -> io::Result<()> {
    let (cols, rows) = terminal::size()?;
    let mut step = 0;
    terminal::write(&frame(cols, rows, step))?;
    terminal::on_keys(|key| {
        if key == Key::Char(shared::KEY_STEP) {
            step += 1;
            terminal::write(&frame(cols, rows, step))?;
        }
        Ok(())
    })
}

fn frame(cols: u16, rows: u16, step: u64) -> String {
    let mut out = String::from("\x1b[H");
    let mut current = None;
    for y in 0..rows {
        write!(out, "\x1b[{};1H", y + 1).unwrap();
        for x in 0..cols {
            let (ch, color) = shared::full::cell(x, y, step);
            if current != Some(color) {
                out.push_str(&fg(Some(color)));
                current = Some(color);
            }
            out.push(ch);
        }
    }
    out + "\x1b[m"
}
