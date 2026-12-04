//! Run the five first-version features together in an event-driven native music library.
use rustyui_sdl2::{
    canvas::{History, Interaction, Painter},
    Update,
};
rustyui_sdl2::views!();
use views::{album, catalog, Route};
#[path = "tracks/model.rs"]
mod model;
use model::{Library, Track};

struct App {
    history: History<Route>,
    library: Library,
}
impl App {
    /// Keep the browsing view mounted in history so Back restores its scroll and disclosures.
    fn new() -> Self {
        let mut history = History::new(Route::Catalog, ());
        history.retain_ui();
        Self {
            history,
            library: Library::default(),
        }
    }
    /// Apply worker results and dispatch typed actions using the active route.
    fn update(&mut self, event: Update<'_, Vec<Track>>) -> bool {
        let input = match event {
            Update::Message(tracks) => {
                self.library.load(tracks);
                return true;
            }
            Update::Input(input) => input,
        };
        match *self.history.route() {
            Route::Catalog => match input.action(catalog::action) {
                Some(catalog::Action::OpenAlbum { key }) => {
                    self.history.push(Route::Album { id: key }, ())
                }
                Some(catalog::Action::Reverse) => self.library.reverse(),
                Some(catalog::Action::Filter) => self.library.filter(),
                None => return false,
            },
            Route::Album { id } => match input.action(album::action) {
                Some(album::Action::Back) => return self.history.back(),
                Some(album::Action::NextAlbum) => {
                    self.history.push(Route::Album { id: id % 5000 + 1 }, ())
                }
                None => return false,
            },
            _ => return false,
        }
        true
    }
    /// Borrow model fields only for the current native frame.
    fn draw(&self, state: &mut Interaction, p: &mut impl Painter) -> Result<(), String> {
        match *self.history.route() {
            Route::Catalog => catalog::paint_versioned(
                p,
                state,
                &catalog::Props {
                    summary: Some(&self.library.summary),
                    tracks: self.library.visible(),
                },
                rustyui_sdl2::canvas::RowVersion::new(self.library.revision)
                    .with_membership(&|_, id| self.library.contains(id)),
            ),
            Route::Album { id } => album::paint_with_props(
                p,
                state,
                &album::Props {
                    title: Some(&format!("Album {id}")),
                },
            ),
            _ => Err("unexpected destination in the track browser".into()),
        }
    }
}
/// Generate a sample collection on a worker and wake the SDL loop when it is ready.
fn main() -> Result<(), String> {
    rustyui_sdl2::run_frontend(
        App::new(),
        |app| app.history.screen(),
        |_| None,
        |_, sender| {
            std::thread::Builder::new()
                .name("catalog".into())
                .spawn(move || {
                    let _ = sender.send(Track::demo());
                })
                .map_err(|e| e.to_string())?;
            Ok(())
        },
        App::update,
        |app, state, p| app.draw(state, p),
    )
}
#[cfg(test)]
#[path = "tracks/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "tracks/worker_test.rs"]
mod worker_test;
