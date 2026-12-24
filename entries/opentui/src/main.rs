//! The OpenTUI entry. The contract is in entries/README.md.

mod dashboard;

fn main() -> opentui::Result<()> {
    match shared::App::from_args() {
        shared::App::Dashboard => dashboard::run(),
    }
}
