//! Word wrapping outside of `Paragraph`, which would wrap a long text from its start in every
//! frame. A ratatui maintainer recommends this for long text: wrap it once with textwrap, keep
//! the rows, and draw only the visible ones. <https://github.com/ratatui/ratatui/issues/1798>

use textwrap::{Options, WordSeparator, WordSplitter, WrapAlgorithm};

/// Greedy, only at spaces, without hyphenation, as the workloads require.
pub fn wrap(text: &str, width: u16) -> impl Iterator<Item = String> {
    let options = Options::new(width.into())
        .wrap_algorithm(WrapAlgorithm::FirstFit)
        .word_separator(WordSeparator::AsciiSpace)
        .word_splitter(WordSplitter::NoHyphenation);
    textwrap::wrap(text, options).into_iter().map(|row| row.into_owned())
}

/// A growing text and its wrapped rows. Only its last line is wrapped again when it grows.
#[derive(Default)]
pub struct WrappedText {
    text: String,
    width: u16,
    rows: Vec<String>,
    /// How much of `text` is in `rows`.
    wrapped: usize,
    /// Where the last line that is in `rows` starts, in `text` and in `rows`.
    last_line: (usize, usize),
}

impl WrappedText {
    pub fn push_str(&mut self, chunk: &str) {
        self.text.push_str(chunk);
    }

    pub fn set_width(&mut self, width: u16) {
        if width != self.width {
            *self = Self { text: std::mem::take(&mut self.text), width, ..Self::default() };
        }
    }

    /// Wraps what was added since the last call, so merged chunks are wrapped once.
    pub fn rows(&mut self) -> &[String] {
        if self.wrapped < self.text.len() {
            let (mut start, first_row) = self.last_line;
            self.rows.truncate(first_row);
            for line in self.text[start..].split('\n') {
                self.last_line = (start, self.rows.len());
                self.rows.extend(wrap(line, self.width));
                start += line.len() + 1;
            }
            self.wrapped = self.text.len();
        }
        &self.rows
    }
}
