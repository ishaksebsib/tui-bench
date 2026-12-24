use std::fmt::Write;
use std::io;

use shared::ACCENT;
use shared::list::{KEY_DOWN, KEY_UP, SELECTED_BG, item};
use shared::text::Script;

use crate::terminal::{self, Key, bg, fg};

pub fn run(items: usize, script: Script) -> io::Result<()> {
    let (_, rows) = terminal::size()?;
    let items: Vec<String> = (0..items).map(|i| item(i, script)).collect();
    let mut selected = 0;
    terminal::write(&frame(rows, &items, selected))?;
    terminal::on_batches(|keys| {
        for key in keys {
            match key {
                Key::Char(KEY_DOWN) => selected = (selected + 1).min(items.len() - 1),
                Key::Char(KEY_UP) => selected = selected.saturating_sub(1),
                _ => {}
            }
        }
        terminal::write(&frame(rows, &items, selected))
    })
}

fn frame(rows: u16, items: &[String], selected: usize) -> String {
    let visible = usize::from(rows);
    let offset = selected.saturating_sub(visible / 2).min(items.len().saturating_sub(visible));
    let mut out = String::new();
    for (y, (i, text)) in items.iter().enumerate().skip(offset).take(visible).enumerate() {
        write!(out, "\x1b[{};1H", y + 1).unwrap();
        if i == selected {
            // Erasing the rest of the row fills it with the current background.
            write!(out, "{}{} ▶ {text}\x1b[K\x1b[m", bg(Some(SELECTED_BG)), fg(Some(ACCENT))).unwrap();
        } else {
            write!(out, "   {text}\x1b[K").unwrap();
        }
    }
    out
}
