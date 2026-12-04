//! Count key reads to catch accidental full-model scans during virtual scrolling and label repaint.
use super::{catalog, Frame};
use rustyui_sdl2::canvas::{Input, Interaction, RowVersion};
use std::cell::Cell;

struct Row<'a> {
    key: u64,
    reads: &'a Cell<usize>,
}
impl catalog::TracksRow for Row<'_> {
    /// Count this identity read from the backing collection.
    fn id(&self) -> u64 {
        self.reads.set(self.reads.get() + 1);
        self.key
    }
    /// Supply a static display title.
    fn title(&self) -> &str {
        "Track"
    }
    /// Supply static detail text.
    fn detail(&self) -> &str {
        "Notes"
    }
}
#[test]
/// Read five thousand keys on mount, zero on scrolling at the same revision, and revalidate on reorder.
fn unchanged_revision_skips_model_key_scans() -> Result<(), String> {
    let reads = Cell::new(0);
    let mut rows: Vec<_> = (0..5000).map(|key| Row { key, reads: &reads }).collect();
    let mut state = Interaction::default();
    state.resize(&catalog::PAGE, (820, 560))?;
    let draw = |state: &mut Interaction, rows: &[Row], revision| {
        catalog::paint_versioned(
            &mut Frame::default(),
            state,
            &catalog::Props {
                tracks: rows,
                summary: None,
            },
            RowVersion::new(revision),
        )
    };
    draw(&mut state, &rows, 1)?;
    assert_eq!(reads.replace(0), 5000);
    for _ in 0..10 {
        state.handle_page(&catalog::PAGE, Input::Scroll(850.0));
        draw(&mut state, &rows, 1)?;
    }
    assert_eq!(reads.get(), 0);
    rows.reverse();
    draw(&mut state, &rows, 2)?;
    assert_eq!(reads.get(), 5000);
    Ok(())
}
