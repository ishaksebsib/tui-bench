//! Repeatable filler text, and the line wrapping every entry must match.

use unicode_width::UnicodeWidthStr;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Script {
    Ascii,
    /// Mixes in wide characters, emoji made of one code point, and combining accents.
    Unicode,
}

const ASCII: [&str; 24] = [
    "the",
    "terminal",
    "draws",
    "a",
    "frame",
    "when",
    "state",
    "changes,",
    "and",
    "it",
    "stays",
    "responsive.",
    "every",
    "library",
    "must",
    "wrap",
    "this",
    "text",
    "in",
    "exactly",
    "same",
    "way",
    "on",
    "screen",
];
/// Every Chinese, Japanese or Korean word is a single character. Libraries disagree about breaking a
/// line inside longer ones: Unicode allows it, wrapping at spaces does not. Either is a fair choice.
const UNICODE: [&str; 24] = [
    "the",
    "端",
    "draws",
    "a",
    "🚀",
    "when",
    "状",
    "changes,",
    "and",
    "cafe\u{301}",
    "stays",
    "速",
    "every",
    "語",
    "must",
    "wrap",
    "글",
    "文",
    "in",
    "exactly",
    "✨",
    "way",
    "re\u{301}sume\u{301}",
    "screen",
];

/// Word number `i` of an endless text.
pub fn word(i: usize, script: Script) -> &'static str {
    let words = match script {
        Script::Ascii => &ASCII,
        Script::Unicode => &UNICODE,
    };
    words[(i * 7 + i / 5 + i / 31) % words.len()]
}

/// `count` words from word `start` on, separated by spaces.
pub fn sentence(start: usize, count: usize, script: Script) -> String {
    (start..start + count).map(|i| word(i, script)).collect::<Vec<_>>().join(" ")
}

/// Greedy wrapping at spaces. Each `\n` starts a new line. The space at a break is dropped.
///
/// This is the answer key. An entry wraps with its own library, or the way that library recommends.
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut rows = Vec::new();
    for line in text.split('\n') {
        let (mut row, mut used) = (String::new(), 0);
        for word in line.split(' ') {
            let word_width = word.width();
            if !row.is_empty() && used + 1 + word_width > width {
                rows.push(std::mem::take(&mut row));
                used = 0;
            }
            if !row.is_empty() {
                row.push(' ');
                used += 1;
            }
            row.push_str(word);
            used += word_width;
        }
        rows.push(row);
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_greedily_by_display_width() {
        assert_eq!(wrap("aa bb cc\ndd", 5), ["aa bb", "cc", "dd"]);
        assert_eq!(wrap("端末 端末", 8), ["端末", "端末"]);
        assert_eq!(wrap("cafe\u{301} cafe\u{301}", 9), ["cafe\u{301} cafe\u{301}"]);
    }
}
