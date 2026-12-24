//! The list of workloads from SPEC.md section 3, and what each one sends.

use serde::{Deserialize, Serialize};
use shared::text::Script;
use shared::{App, KEY_STEP, Screen, dashboard, diff, full, list, stream};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Workload {
    Startup,
    Idle,
    Sparse,
    Full,
    List,
    ListShort,
    ListHuge,
    ListUnicode,
    ListBurst,
    Stream,
    StreamUnicode,
    StreamBurst,
    Diff,
    ResizeChat,
}

/// How a workload is driven and what is measured.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Startup,
    Idle,
    /// One key per interval, each with its own screen.
    Paced,
    /// All keys at once; only the last screen counts.
    Burst,
    Resize,
}

impl Workload {
    pub const ALL: [Workload; 14] = [
        Workload::Startup,
        Workload::Idle,
        Workload::Sparse,
        Workload::Full,
        Workload::List,
        Workload::ListShort,
        Workload::ListHuge,
        Workload::ListUnicode,
        Workload::ListBurst,
        Workload::Stream,
        Workload::StreamUnicode,
        Workload::StreamBurst,
        Workload::Diff,
        Workload::ResizeChat,
    ];

    /// The number in SPEC.md, the name on the command line, and what happens.
    pub const fn describe(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Workload::Startup => ("W1", "startup", "Launch, draw the dashboard, react to one key, exit."),
            Workload::Idle => ("W2", "idle", "The dashboard is open and nothing happens."),
            Workload::Sparse => ("W3", "sparse", "One number changes on a full dashboard."),
            Workload::Full => ("W4", "full", "Every character and colour changes."),
            Workload::List => ("W5", "list", "Scroll through 10,000 items."),
            Workload::ListShort => ("W5", "list-short", "Scroll through 100 items."),
            Workload::ListHuge => ("W5", "list-huge", "Scroll through 100,000 items."),
            Workload::ListUnicode => {
                ("W5", "list-unicode", "Scroll through 10,000 items with wide characters and emoji.")
            }
            Workload::ListBurst => ("W5", "list-burst", "2,000 key presses arrive at once in the list."),
            Workload::Stream => ("W6", "stream", "Words are appended to wrapped text that follows its end."),
            Workload::StreamUnicode => ("W6", "stream-unicode", "The same with wide characters and emoji."),
            Workload::StreamBurst => ("W6", "stream-burst", "2,000 words arrive at once."),
            Workload::Diff => ("W7", "diff", "Scroll through a coloured code diff."),
            Workload::ResizeChat => ("W8", "resize-chat", "The window changes between 120 and 100 columns."),
        }
    }

    /// For people who read a results table.
    pub const fn label(self) -> &'static str {
        match self {
            Workload::Startup => "Startup",
            Workload::Idle => "Idle",
            Workload::Sparse => "One number changes",
            Workload::Full => "Every cell changes",
            Workload::List => "List, 10,000 items",
            Workload::ListShort => "List, 100 items",
            Workload::ListHuge => "List, 100,000 items",
            Workload::ListUnicode => "List with emoji and CJK",
            Workload::ListBurst => "List, 2,000 keys at once",
            Workload::Stream => "Streaming text",
            Workload::StreamUnicode => "Streaming emoji and CJK",
            Workload::StreamBurst => "Streaming, 2,000 words at once",
            Workload::Diff => "Code diff",
            Workload::ResizeChat => "Resize a long chat",
        }
    }

    pub const fn name(self) -> &'static str {
        self.describe().1
    }

    pub const fn kind(self) -> Kind {
        match self {
            Workload::Startup => Kind::Startup,
            Workload::Idle => Kind::Idle,
            Workload::ListBurst | Workload::StreamBurst => Kind::Burst,
            Workload::ResizeChat => Kind::Resize,
            _ => Kind::Paced,
        }
    }

    /// Variants and the agent suite run at one size only.
    pub const fn every_size(self) -> bool {
        use Workload::*;
        matches!(self, Startup | Idle | Sparse | Full | List | ListBurst | Stream | StreamBurst)
    }

    pub const fn app(self) -> App {
        match self {
            Workload::Startup | Workload::Idle | Workload::Sparse => App::Dashboard,
            Workload::Full => App::Full,
            Workload::List | Workload::ListBurst => App::List { items: 10_000, script: Script::Ascii },
            Workload::ListShort => App::List { items: 100, script: Script::Ascii },
            Workload::ListHuge => App::List { items: 100_000, script: Script::Ascii },
            Workload::ListUnicode => App::List { items: 10_000, script: Script::Unicode },
            Workload::Stream | Workload::StreamBurst => App::Stream { script: Script::Ascii },
            Workload::StreamUnicode => App::Stream { script: Script::Unicode },
            Workload::Diff => App::Diff,
            Workload::ResizeChat => App::Chat,
        }
    }
}

/// The selected item after `step` keys: down past the middle of the screen, then back and forth
/// where every step scrolls the whole list.
pub fn list_position(step: usize, items: usize, rows: u16) -> usize {
    let visible = usize::from(rows);
    let (low, high) = (visible / 2, items - visible + visible / 2);
    if step <= high {
        return step;
    }
    let span = high - low;
    let phase = (step - high) % (2 * span);
    if phase <= span { high - phase } else { low + phase - span }
}

/// The key that leads to step `step` (counted from 1).
pub fn key(app: App, step: usize, rows: u16) -> char {
    match app {
        App::List { items, .. } => {
            if list_position(step, items, rows) > list_position(step - 1, items, rows) {
                list::KEY_DOWN
            } else {
                list::KEY_UP
            }
        }
        _ => KEY_STEP,
    }
}

/// The screen after `step` keys, for every app except the chat.
pub fn expected(app: App, cols: u16, rows: u16, step: usize) -> Screen {
    match app {
        App::Dashboard => dashboard::expected(cols, rows, step as u64),
        App::Full => full::expected(cols, rows, step as u64),
        App::List { items, script } => list::expected(cols, rows, items, list_position(step, items, rows), script),
        App::Stream { script } => stream::expected(cols, rows, step, script),
        App::Diff => diff::expected(cols, rows, step),
        App::Chat => unreachable!("the chat has its own expected screens"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_bounces_one_item_at_a_time() {
        for (items, rows) in [(100, 24), (100, 40), (100, 60), (10_000, 40)] {
            for step in 1..=2000 {
                let (before, after) = (list_position(step - 1, items, rows), list_position(step, items, rows));
                assert_eq!(before.abs_diff(after), 1, "{items} items, {rows} rows, step {step}");
                assert!(after < items);
                if step > usize::from(rows) {
                    let offset = |selected: usize| selected - usize::from(rows) / 2;
                    assert_ne!(offset(before), offset(after));
                    assert!(offset(after) <= items - usize::from(rows));
                }
            }
        }
    }
}
