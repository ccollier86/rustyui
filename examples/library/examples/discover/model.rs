//! Keep the catalog, search results, selected title, and playhead in application-owned Rust data.
use super::view;
use rustyui_sdl2::{bind_row, AppEvent};

#[derive(Clone)]
pub(super) struct Card {
    id: u64,
    title: &'static str,
    locked: bool,
    selected: bool,
    progress: f32,
}
bind_row!(view::ShelvesCardsRow for Card{key id;title, locked:bool,selected:bool,progress:f32});
#[derive(Clone)]
pub(super) struct Shelf {
    id: u64,
    title: &'static str,
    cards: Vec<Card>,
}
bind_row!(view::ShelvesRow for Shelf{key id;title;children cards:ShelvesCards=Card});

pub(super) struct Catalog {
    all: Vec<Shelf>,
    visible: Vec<Shelf>,
    query: String,
    position: i32,
    selected: u64,
}
impl Catalog {
    /// Populate two shelves with shared titles, an unavailable episode, and saved watch positions.
    pub fn new() -> Self {
        let card = |id, title, progress| Card {
            id,
            title,
            progress,
            locked: id == 8,
            selected: id == 7,
        };
        let picks = vec![
            card(7, "Northern Lights", 0.375),
            card(8, "Winter Crossing", 0.0),
            card(9, "Southbound", 0.5),
            card(12, "Evening Tide", 0.1),
            card(14, "Night Train", 0.0),
        ];
        let favorites = vec![picks[2].clone(), picks[0].clone(), picks[3].clone()];
        let all = vec![
            Shelf {
                id: 4,
                title: "Continue watching",
                cards: picks,
            },
            Shelf {
                id: 2,
                title: "Favorites",
                cards: favorites,
            },
        ];
        Self {
            visible: all.clone(),
            all,
            query: String::new(),
            position: 45,
            selected: 7,
        }
    }
    /// Borrow only the data the generated view expects.
    pub fn props(&self) -> view::Props<'_, Shelf> {
        view::Props {
            empty: Some(self.visible.is_empty()),
            query: Some(&self.query),
            position: Some(self.position),
            shelves: &self.visible,
        }
    }
    /// Rebuild the displayed search results after application data changes.
    fn filter(&mut self) {
        let query = self.query.to_lowercase();
        self.visible.clone_from(&self.all);
        for s in &mut self.visible {
            s.cards.retain(|c| c.title.to_lowercase().contains(&query));
        }
        self.visible.retain(|s| !s.cards.is_empty());
    }
    /// Apply typed edits and actions; selecting or seeking updates every occurrence of the same title.
    pub fn update(&mut self, event: AppEvent<'_>) -> bool {
        match event.edit(view::edit) {
            Some(view::Change::Query(query)) => self.query = query,
            Some(view::Change::Position(position)) => {
                self.position = position;
                for card in self
                    .all
                    .iter_mut()
                    .flat_map(|s| &mut s.cards)
                    .filter(|c| c.id == self.selected)
                {
                    card.progress = position as f32 / 120.0;
                }
            }
            None => {
                let id = match event.action(view::action) {
                    Some(view::Action::Open { key }) => key,
                    Some(view::Action::Submit) => match self
                        .visible
                        .iter()
                        .flat_map(|s| &s.cards)
                        .find(|c| !c.locked)
                    {
                        Some(c) => c.id,
                        None => return false,
                    },
                    None => return false,
                };
                self.selected = id;
                for card in self.all.iter_mut().flat_map(|s| &mut s.cards) {
                    card.selected = card.id == id;
                    if card.selected {
                        self.position = (card.progress * 120.0).round() as i32;
                    }
                }
            }
        }
        self.filter();
        true
    }
}
