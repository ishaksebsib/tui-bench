use std::fmt::Write;
use std::io;

use shared::stream::{INITIAL, chunk};
use shared::text::Script;

use crate::terminal::{self, Key};
use crate::wrapped::Wrapped;

pub fn run(script: Script) -> io::Result<()> {
    let (cols, rows) = terminal::size()?;
    let mut text = Wrapped::new(cols);
    let mut chunks = 0;
    while chunks < INITIAL {
        text.push(&chunk(chunks, script));
        chunks += 1;
    }
    terminal::write(&frame(rows, &text))?;
    terminal::on_batches(|keys| {
        for _ in keys.iter().filter(|key| **key == Key::Char(shared::KEY_STEP)) {
            text.push(&chunk(chunks, script));
            chunks += 1;
        }
        terminal::write(&frame(rows, &text))
    })
}

fn frame(rows: u16, text: &Wrapped) -> String {
    let mut out = String::new();
    let start = text.rows.len().saturating_sub(rows.into());
    for (y, row) in text.rows[start..].iter().enumerate() {
        write!(out, "\x1b[{};1H{row}\x1b[K", y + 1).unwrap();
    }
    out
}
