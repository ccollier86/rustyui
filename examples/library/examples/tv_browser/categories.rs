//! Keep the selected live guide category in the app and handle only the drawer's typed actions.
use super::categories;
use rustyui_sdl2::{canvas::NavigationKey, AppEvent};

#[derive(Default)]
pub(super) struct Categories {
    pub(super) open: bool,
    selected: u64,
}
impl Categories {
    /// Borrow the menu's stable labels and expose the chosen category independently of D-pad focus.
    pub(super) fn rows(&self) -> [categories::CategoriesItem<'static>; 3] {
        [(0, "All channels"), (1, "Sports"), (2, "Unavailable")].map(|(id, name)| {
            categories::CategoriesItem {
                id,
                name,
                locked: id == 2,
                selected: id == self.selected,
            }
        })
    }
    /// Close on Back or an explicit choice, leaving playback and the retained guide in place.
    pub(super) fn update(&mut self, event: &AppEvent<'_>) -> bool {
        if let AppEvent::Navigate(nav) = event {
            if nav.key == NavigationKey::Back {
                nav.consume();
                self.open = false;
                return true;
            }
        }
        match event.action(categories::action) {
            Some(categories::Action::Choose { key }) => self.selected = key,
            Some(categories::Action::Close) => (),
            None => return false,
        }
        self.open = false;
        true
    }
}
