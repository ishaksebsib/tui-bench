//! The ratatui entry. Every app is a module of its own.

mod chat;
mod dashboard;
mod diff;
mod full;
mod list;
mod stream;
#[cfg(test)]
mod testing;
mod wrapped;

use std::io;
use std::time::Duration;

use crossterm::event::{self, KeyCode, KeyEvent, KeyModifiers};
use ratatui::Frame;
use ratatui::style::Color;

const ACCENT: Color = color(shared::ACCENT);

const fn color(shared::Rgb(r, g, b): shared::Rgb) -> Color {
    Color::Rgb(r, g, b)
}

trait App {
    /// Describes the whole screen. Ratatui then writes only the cells that changed.
    fn render(&mut self, frame: &mut Frame);
    fn on_key(&mut self, key: KeyCode);
}

/// When to draw, if several keys are already waiting. See "Frames" in entries/README.md.
#[derive(PartialEq)]
enum Frames {
    OnePerKey,
    Merged,
}

fn main() -> io::Result<()> {
    match shared::App::from_args() {
        shared::App::Dashboard => run(dashboard::Dashboard::new(), Frames::OnePerKey),
        shared::App::Full => run(full::Full::default(), Frames::OnePerKey),
        shared::App::List { items, script } => run(list::ItemList::new(items, script), Frames::Merged),
        shared::App::Stream { script } => run(stream::Stream::new(script), Frames::Merged),
        shared::App::Diff => run(diff::Diff::new(), Frames::OnePerKey),
        shared::App::Chat => run(chat::Chat::new(), Frames::OnePerKey),
    }
}

/// The usual ratatui loop: draw, then block until something happens. A resize needs no code,
/// because every `draw` checks the size.
fn run(mut app: impl App, frames: Frames) -> io::Result<()> {
    ratatui::run(|terminal| {
        loop {
            terminal.draw(|frame| app.render(frame))?;
            loop {
                if let Some(key) = event::read()?.as_key_press_event() {
                    if is_quit(key) {
                        return Ok(());
                    }
                    app.on_key(key.code);
                }
                if frames == Frames::OnePerKey || !event::poll(Duration::ZERO)? {
                    break;
                }
            }
        }
    })
}

fn is_quit(key: KeyEvent) -> bool {
    key.code == KeyCode::Char(shared::KEY_QUIT) && key.modifiers.contains(KeyModifiers::CONTROL)
}
