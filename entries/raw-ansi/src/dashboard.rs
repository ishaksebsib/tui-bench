use std::fmt::Write;
use std::io;

use shared::ACCENT;
use shared::dashboard::{COLUMNS, PANELS, ROWS, counter, lines, title};

use crate::terminal::{self, Key, fg};

pub fn run() -> io::Result<()> {
    let (cols, rows) = terminal::size()?;
    terminal::write(&first_frame(cols / COLUMNS, rows / ROWS))?;
    let mut count = 0;
    terminal::on_keys(|key| {
        if key != Key::Char(shared::KEY_STEP) {
            return Ok(());
        }
        count += 1;
        // The counter is the first value of the first panel, after the border and the label.
        terminal::write(&format!("\x1b[2;10H{}", accent(&counter(count))))
    })
}

fn accent(text: &str) -> String {
    format!("{}{text}{}", fg(Some(ACCENT)), fg(None))
}

fn first_frame(width: u16, height: u16) -> String {
    let mut out = String::new();
    for panel in 0..PANELS {
        // Escape codes count from 1.
        let x = panel as u16 % COLUMNS * width + 1;
        let y = panel as u16 / COLUMNS * height + 1;
        let title = title(panel);
        let bar = "─".repeat((width as usize - 2 - title.len()) / 2);
        write!(out, "\x1b[{y};{x}H┌{bar}{title}{bar}┐").unwrap();
        let mut content = lines(panel, height - 2).into_iter();
        let right = x + width - 1;
        for row in y + 1..y + height - 1 {
            write!(out, "\x1b[{row};{x}H│").unwrap();
            if let Some(line) = content.next() {
                write!(out, "{}{}", line.label, accent(&line.value)).unwrap();
            }
            write!(out, "\x1b[{row};{right}H│").unwrap();
        }
        write!(out, "\x1b[{};{x}H└{}┘", y + height - 1, "─".repeat(width as usize - 2)).unwrap();
    }
    out
}
