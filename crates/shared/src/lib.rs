//! What every entry has in common: the data, the keys, the colours and the exact
//! screen each step must produce. See SPEC.md section 3.

pub mod chat;
pub mod dashboard;
pub mod diff;
pub mod full;
pub mod list;
pub mod screen;
pub mod stream;
pub mod text;

pub use screen::{Cell, Rgb, Screen};
use text::Script;

/// Advances the workload by exactly one step. The list has its own keys.
pub const KEY_STEP: char = ' ';
/// Together with Ctrl, leaves any app and restores the terminal.
pub const KEY_QUIT: char = 'q';

/// The accent colour. Text without another colour, and every background without one, use the
/// terminal's defaults.
pub const ACCENT: Rgb = Rgb(80, 200, 120);

/// The app an entry shows, chosen on the command line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum App {
    /// W1 `startup`, W2 `idle` and W3 `sparse`.
    Dashboard,
    /// W4 `full`.
    Full,
    /// W5 `list`.
    List { items: usize, script: Script },
    /// W6 `stream`.
    Stream { script: Script },
    /// W7 `diff`.
    Diff,
    /// W8 `resize-chat`.
    Chat,
}

impl App {
    /// The command line that selects this app.
    pub fn args(self) -> Vec<String> {
        let script = |script| if script == Script::Unicode { "unicode" } else { "ascii" }.to_owned();
        match self {
            App::Dashboard => vec!["dashboard".into()],
            App::Full => vec!["full".into()],
            App::List { items, script: s } => vec!["list".into(), items.to_string(), script(s)],
            App::Stream { script: s } => vec!["stream".into(), script(s)],
            App::Diff => vec!["diff".into()],
            App::Chat => vec!["chat".into()],
        }
    }

    fn parse(args: &[&str]) -> Option<App> {
        let script = |name| match name {
            "ascii" => Some(Script::Ascii),
            "unicode" => Some(Script::Unicode),
            _ => None,
        };
        Some(match *args {
            ["dashboard"] => App::Dashboard,
            ["full"] => App::Full,
            ["list", items, s] => App::List { items: items.parse().ok()?, script: script(s)? },
            ["stream", s] => App::Stream { script: script(s)? },
            ["diff"] => App::Diff,
            ["chat"] => App::Chat,
            _ => return None,
        })
    }

    /// Reads the command line. Prints the problem and exits when it is wrong.
    pub fn from_args() -> App {
        let args: Vec<String> = std::env::args().skip(1).collect();
        App::parse(&args.iter().map(String::as_str).collect::<Vec<_>>()).unwrap_or_else(|| {
            eprintln!(
                "usage: <entry> dashboard|full|list <items> <script>|stream <script>|diff|chat, script: ascii|unicode"
            );
            std::process::exit(2);
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments_round_trip() {
        let script = Script::Unicode;
        for app in
            [App::Dashboard, App::Full, App::List { items: 9, script }, App::Stream { script }, App::Diff, App::Chat]
        {
            let args = app.args();
            assert_eq!(App::parse(&args.iter().map(String::as_str).collect::<Vec<_>>()), Some(app));
        }
        assert_eq!(App::parse(&["list"]), None);
    }

    /// `Screen::put` panics when something does not fit, so this checks every data set.
    #[test]
    fn everything_fits_every_size() {
        for (cols, rows) in [(80, 24), (120, 40), (200, 60)] {
            for script in [Script::Ascii, Script::Unicode] {
                (0..1000).step_by(37).for_each(|i| drop(list::expected(cols, rows, 100_000, i, script)));
                stream::expected(cols, rows, 500, script);
            }
            (0..diff::LINES).step_by(20).for_each(|top| drop(diff::expected(cols, rows, top)));
            chat::expected(cols, rows);
        }
    }
}
