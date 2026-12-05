//! Launch a responsive TV browser with remote navigation and a simulated live channel.
rustyui_sdl2::views!();
use views::{
    tv_categories as categories, tv_details as details, tv_fullscreen as full, tv_live as guide,
    Route,
};

#[path = "tv_browser/catalog.rs"]
mod catalog;
#[path = "tv_browser/categories.rs"]
mod drawer;
#[path = "tv_browser/model.rs"]
mod model;
#[cfg(test)]
#[path = "tv_browser/remote_test.rs"]
mod remote_test;
#[path = "tv_browser/render.rs"]
mod render;
use catalog::episodes;
use model::Browser;
use std::{cell::Cell, time::Instant};
/// Start on Season 2 with its episodes already available.
fn initial() -> Browser {
    Browser {
        route: Route::TvDetails,
        selected: 2,
        request: 0,
        rows: episodes(2).episodes,
        loading: false,
        sender: None,
        focus: Cell::new(Some(details::Action::Season { key: 2 })),
        enter_episodes: false,
        guide_focus: Cell::new(None),
        drawer: drawer::Categories::default(),
        frame: 0,
        next: Instant::now(),
    }
}
/// Launch the episode browser and reserve frame deadlines only while the synthetic player is visible.
fn main() -> Result<(), String> {
    let model = initial();
    rustyui_sdl2::run_frontend(
        model,
        |m| m.route,
        |m| (m.route != Route::TvDetails).then_some(m.next),
        |m, sender| {
            m.sender = Some(sender);
            Ok(())
        },
        Browser::update,
        Browser::draw,
    )
}
