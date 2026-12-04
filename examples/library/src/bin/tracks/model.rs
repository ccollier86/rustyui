//! Keep track data, filtering and sort order in ordinary Rust domain types.
use super::catalog;

pub(super) struct Track {
    id: u64,
    title: String,
    detail: String,
}
impl Track {
    /// Create five thousand stable records for the native example.
    pub fn demo() -> Vec<Self> {
        (1..=5000)
            .map(|id| Self {
                id,
                title: format!("Track {id:04}"),
                detail: format!("Session notes · Album {id}"),
            })
            .collect()
    }
}
impl catalog::TracksRow for Track {
    /// Return the record ID independently of its visible position.
    fn id(&self) -> u64 {
        self.id
    }
    /// Borrow the display title.
    fn title(&self) -> &str {
        &self.title
    }
    /// Borrow the expanded label.
    fn detail(&self) -> &str {
        &self.detail
    }
}
#[derive(Default)]
pub(super) struct Library {
    tracks: Vec<Track>,
    shown: usize,
    descending: bool,
    favorites: bool,
    pub revision: u64,
    pub summary: String,
}
/// Order matching tracks first and sort each partition by the requested ID direction.
fn order_key(favorites: bool, descending: bool, id: u64) -> (bool, u64) {
    (
        favorites && id % 2 == 0,
        if descending { u64::MAX - id } else { id },
    )
}
impl Library {
    /// Replace the database result and preserve the active display preferences.
    pub fn load(&mut self, rows: Vec<Track>) {
        self.tracks = rows;
        self.order();
    }
    /// Reverse the current sort order.
    pub fn reverse(&mut self) {
        self.descending = !self.descending;
        self.order();
    }
    /// Toggle the example's odd-ID favorite filter.
    pub fn filter(&mut self) {
        self.favorites = !self.favorites;
        self.order();
    }
    /// Test full-model membership for a filtered-out row with private state.
    pub fn contains(&self, id: u64) -> bool {
        let key = |v| order_key(self.favorites, self.descending, v);
        self.tracks
            .binary_search_by_key(&key(id), |t| key(t.id))
            .is_ok()
    }
    /// Borrow the filtered model without cloning rows or allocating a view per track.
    pub fn visible(&self) -> &[Track] {
        &self.tracks[..self.shown]
    }
    /// Group matching records first and refresh the count label.
    fn order(&mut self) {
        self.revision += 1;
        self.tracks
            .sort_unstable_by_key(|t| order_key(self.favorites, self.descending, t.id));
        self.shown = self
            .tracks
            .partition_point(|t| !self.favorites || t.id % 2 != 0);
        self.summary = format!(
            "{} tracks{}",
            self.shown,
            if self.favorites { " · Favorites" } else { "" }
        );
    }
}
