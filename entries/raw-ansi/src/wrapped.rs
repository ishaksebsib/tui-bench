use shared::text::wrap;

/// Growing text that wraps only its last line again when something is added.
pub struct Wrapped {
    cols: u16,
    last: String,
    /// Where the last line starts in `rows`.
    last_start: usize,
    pub rows: Vec<String>,
}

impl Wrapped {
    pub fn new(cols: u16) -> Wrapped {
        Wrapped { cols, last: String::new(), last_start: 0, rows: Vec::new() }
    }

    pub fn push(&mut self, chunk: &str) {
        for (i, part) in chunk.split('\n').enumerate() {
            if i > 0 {
                self.last.clear();
                self.last_start = self.rows.len();
            }
            self.last.push_str(part);
            self.rows.truncate(self.last_start);
            self.rows.extend(wrap(&self.last, self.cols.into()));
        }
    }
}
