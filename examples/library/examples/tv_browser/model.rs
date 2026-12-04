//! Apply typed navigation and worker results to the current selection and playback session.
use super::{
    catalog::{episodes, Loaded},
    details, full, guide, Route,
};
use rustyui_sdl2::{canvas::NavigationKey, AppEvent, UiSender, Update};
use std::{
    cell::Cell,
    time::{Duration, Instant},
};
pub(super) struct Browser {
    pub(super) route: Route,
    pub(super) selected: u64,
    pub(super) rows: Vec<details::EpisodesItem<'static>>,
    pub(super) loading: bool,
    pub(super) sender: Option<UiSender<Loaded>>,
    pub(super) focus: Cell<Option<details::Action>>,
    pub(super) enter_episodes: bool,
    pub(super) frame: u32,
    pub(super) next: Instant,
}
impl Browser {
    /// Select a season once and optionally enter its first episode when the matching result arrives.
    fn select(&mut self, season: u64, enter: bool) -> bool {
        self.enter_episodes = enter;
        if self.selected == season {
            if enter {
                self.focus_first();
            }
            return true;
        }
        self.selected = season;
        self.rows.clear();
        self.loading = true;
        let result = self
            .sender
            .as_ref()
            .expect("initialized in start")
            .run_task("load-episodes", move || episodes(season));
        if result.is_err() {
            self.loading = false;
            self.enter_episodes = false;
        }
        true
    }
    /// Transfer focus once a requested destination exists.
    fn focus_first(&mut self) {
        if let Some(row) = self.rows.first() {
            self.focus
                .set(Some(details::Action::Episode { key: row.id }));
            self.enter_episodes = false;
        }
    }
    /// Apply typed data and remote commands to the active view.
    pub(super) fn update(&mut self, event: Update<'_, Loaded>) -> bool {
        let event = match event {
            Update::Message(data) if data.season == self.selected => {
                self.rows = data.episodes;
                self.loading = false;
                if self.enter_episodes {
                    self.focus_first();
                }
                return true;
            }
            Update::Message(_) => return false,
            Update::Input(input) => input,
        };
        if let AppEvent::Navigate(nav) = &event {
            match (self.route, nav.key) {
                (Route::TvDetails, NavigationKey::Right) => {
                    if let Some(details::Action::Season { key }) =
                        nav.focused_action(details::action)
                    {
                        nav.consume();
                        return self.select(key, true);
                    }
                }
                (Route::TvDetails, NavigationKey::Left)
                    if matches!(
                        nav.focused_action(details::action),
                        Some(details::Action::Episode { .. })
                    ) =>
                {
                    nav.consume();
                    self.focus
                        .set(Some(details::Action::Season { key: self.selected }));
                    return true;
                }
                (Route::TvFullscreen | Route::TvLive, NavigationKey::Back) => {
                    nav.consume();
                    self.route = if self.route == Route::TvFullscreen {
                        Route::TvLive
                    } else {
                        Route::TvDetails
                    };
                    return true;
                }
                _ => (),
            }
        }
        match self.route {
            Route::TvDetails => match event.action(details::action) {
                Some(details::Action::Season { key }) => return self.select(key, false),
                Some(details::Action::Episode { .. }) => {
                    self.route = Route::TvLive;
                    self.next = Instant::now();
                }
                None => return false,
            },
            Route::TvLive if event.action(guide::action).is_some() => {
                self.route = Route::TvFullscreen
            }
            Route::TvFullscreen if event.action(full::action).is_some() => {
                self.route = Route::TvLive
            }
            _ if matches!(event, AppEvent::Tick(_)) => {
                self.frame = self.frame.wrapping_add(1);
                self.next = Instant::now() + Duration::from_millis(50);
            }
            _ => return false,
        }
        true
    }
}
