use std::fmt::Write;
use std::io;

use shared::ACCENT;
use shared::chat::{MESSAGES, Message, message};
use shared::text::wrap;

use crate::terminal::{self, Input, fg};

pub fn run() -> io::Result<()> {
    let messages: Vec<Message> = (0..MESSAGES).map(message).collect();
    terminal::write(&(frame(&messages)? + "\x1b[?25h"))?;
    terminal::on_inputs(|inputs| {
        if inputs.iter().any(|input| matches!(input, Input::Resize)) {
            terminal::write(&frame(&messages)?)?;
        }
        Ok(())
    })
}

/// Wraps the conversation and draws its end and the input box. The cursor ends in the input.
fn frame(messages: &[Message]) -> io::Result<String> {
    let (cols, rows) = terminal::size()?;
    let mut conversation = Vec::new();
    for (i, message) in messages.iter().enumerate() {
        if i > 0 {
            conversation.push(String::new());
        }
        conversation.push(format!("{}{}{}", fg(Some(ACCENT)), message.name, fg(None)));
        conversation.extend(wrap(&message.text, cols.into()));
    }
    let mut out = String::new();
    let top = conversation.len() - usize::from(rows - 3);
    for (y, row) in conversation[top..].iter().enumerate() {
        write!(out, "\x1b[{};1H{row}\x1b[K", y + 1).unwrap();
    }
    let bar = "─".repeat(usize::from(cols) - 2);
    write!(out, "\x1b[{};1H┌{bar}┐", rows - 2).unwrap();
    write!(out, "\x1b[{0};1H│\x1b[K\x1b[{0};{cols}H│", rows - 1).unwrap();
    write!(out, "\x1b[{rows};1H└{bar}┘\x1b[{};2H", rows - 1).unwrap();
    Ok(out)
}
