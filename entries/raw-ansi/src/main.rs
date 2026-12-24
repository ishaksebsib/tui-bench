//! The baseline: no library, only escape codes. It shows roughly how little work each
//! workload needs. It knows what changed, so it has nothing to lay out or compare.

mod chat;
mod dashboard;
mod diff;
mod full;
mod list;
mod stream;
mod terminal;
mod wrapped;

use shared::App;

fn main() -> std::io::Result<()> {
    let app = App::from_args();
    let _session = terminal::Session::start()?;
    match app {
        App::Dashboard => dashboard::run(),
        App::Full => full::run(),
        App::List { items, script } => list::run(items, script),
        App::Stream { script } => stream::run(script),
        App::Diff => diff::run(),
        App::Chat => chat::run(),
    }
}
