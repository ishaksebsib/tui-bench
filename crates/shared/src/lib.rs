//! What every entry has in common: the data, the keys, the colours and the exact
//! screen each step must produce. See SPEC.md section 3.

pub mod dashboard;
pub mod screen;

pub use screen::{Cell, Rgb, Screen};

/// Advances the workload by exactly one step.
pub const KEY_STEP: char = ' ';
/// Leaves the app and restores the terminal.
pub const KEY_QUIT: char = 'q';

/// The one accent colour. All other text and every background use the terminal's defaults.
pub const ACCENT: Rgb = Rgb(80, 200, 120);

/// The app an entry shows, chosen by its only command line argument.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum App {
    /// W1 `startup`, W2 `idle` and W3 `sparse`.
    Dashboard,
}

impl App {
    pub const fn name(self) -> &'static str {
        match self {
            App::Dashboard => "dashboard",
        }
    }

    /// Reads the command line. Prints the problem and exits when it is wrong.
    pub fn from_args() -> App {
        match std::env::args().nth(1).as_deref() {
            Some("dashboard") => App::Dashboard,
            other => {
                eprintln!("usage: <entry> dashboard (got {other:?})");
                std::process::exit(2);
            }
        }
    }
}
