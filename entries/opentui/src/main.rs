//! The OpenTUI entry. The contract is in entries/README.md.
//!
//! Every app builds its widget tree once. OpenTUI retains it, so a key changes only the widgets it is
//! about. That schedules a frame, and the library repaints what is affected.

mod chat;
mod dashboard;
mod diff;
mod full;
mod list;
mod stream;
#[cfg(test)]
mod testing;

use opentui::prelude::*;
use shared::{KEY_QUIT, Rgb};

fn main() -> opentui::Result<()> {
    let args = shared::App::from_args();
    let app = App::new(options())?;
    match args {
        shared::App::Dashboard => dashboard::build(&app),
        shared::App::Full => full::build(&app),
        shared::App::List { items, script } => list::build(&app, items, script),
        shared::App::Stream { script } => stream::build(&app, script),
        shared::App::Diff => diff::build(&app),
        shared::App::Chat => {
            chat::build(&app);
        }
    }
    app.on_key(|cx, key| {
        if key.matches(Shortcut::new(KeyCode::Char(KEY_QUIT), Modifiers::CTRL)) {
            cx.quit();
        }
    });
    app.run()
}

/// The library's defaults, except for the colours.
fn options() -> AppOptions {
    // The terminal theme draws borders in palette grey, but the benchmark wants the default colour.
    let theme = Theme { border: Color::DEFAULT_FOREGROUND, ..Theme::terminal() };
    // Fairness: `with_theme(theme)` would also skip the default startup query for the terminal's
    // colours. Naming the same theme for dark and light terminals keeps that query.
    AppOptions::default().with_themes(theme, theme)
}

fn color(Rgb(r, g, b): Rgb) -> Color {
    Color::rgb(r, g, b)
}
