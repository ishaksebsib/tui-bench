use opentui::prelude::*;
use shared::KEY_STEP;
use shared::full::cell;

/// A custom widget that keeps its cells and records them in one call, as the library's documentation
/// of `Painter::cells` recommends.
struct Full {
    step: u64,
    width: u32,
    cells: Vec<PaintCell>,
}

impl Full {
    fn fill(&mut self, (cols, rows): (u16, u16)) {
        self.width = cols.into();
        self.cells.clear();
        for y in 0..rows {
            self.cells.extend((0..cols).map(|x| {
                let (ch, color) = cell(x, y, self.step);
                PaintCell::new(ch, Style::new().fg(crate::color(color)))
            }));
        }
    }
}

impl Component for Full {
    fn paint(&self, painter: &mut Painter<'_>) {
        painter.cells(0, 0, self.width, &self.cells);
    }
}

pub fn build(app: &App) {
    let full = Custom::new(app, Full { step: 0, width: 0, cells: Vec::new() }).grow(1.0);
    full.update(|full| full.fill(app.size()));
    app.root().add(&full);
    app.on_resize({
        let full = full.clone();
        move |_, cols, rows| full.update(|full| full.fill((cols, rows)))
    });
    app.on_key(move |cx, key| {
        if key.matches(KeyCode::Char(KEY_STEP)) {
            full.update(|full| {
                full.step += 1;
                full.fill(cx.size());
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{SIZES, app, assert_shows};
    use shared::full::expected;

    #[test]
    fn shows_every_step() {
        for (cols, rows) in SIZES {
            let app = app(cols, rows);
            build(&app);
            assert_shows(&app, &expected(cols, rows, 0));
            for step in 1..=100 {
                app.press("space");
                assert_shows(&app, &expected(cols, rows, step));
            }
        }
    }

    #[test]
    fn follows_a_resize() {
        let app = app(200, 60);
        build(&app);
        for (cols, rows) in [(200, 60), (80, 24), (120, 40)] {
            app.resize(cols, rows);
            assert_shows(&app, &expected(cols, rows, 0));
        }
    }
}
