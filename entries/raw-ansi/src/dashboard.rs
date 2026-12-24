use std::fmt::Write;
use std::io;

use shared::ACCENT;
use shared::dashboard::{COLUMNS, PANELS, ROWS, counter, lines, title};

pub fn run() -> io::Result<()> {
    let (cols, rows) = crate::size()?;
    crate::write(first_frame(cols / COLUMNS, rows / ROWS).as_bytes())?;
    let mut count = 0;
    crate::on_keys(|| {
        count += 1;
        // The counter is the first value of the first panel, after the border and the label.
        crate::write(format!("\x1b[2;10H{}", accent(&counter(count))).as_bytes())
    })
}

fn accent(text: &str) -> String {
    format!("\x1b[38;2;{};{};{}m{text}\x1b[39m", ACCENT.0, ACCENT.1, ACCENT.2)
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
