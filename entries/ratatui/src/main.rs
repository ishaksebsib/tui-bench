//! The ratatui entry. Every app is a sibling module with its own `run`.

mod dashboard;

fn main() -> std::io::Result<()> {
    match shared::App::from_args() {
        shared::App::Dashboard => dashboard::run(),
    }
}
