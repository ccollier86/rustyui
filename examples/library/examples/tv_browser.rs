//! Run the compiled TV views with keyed season requests and one simulated playback session.
use rustyui_sdl2::{
    canvas::{Interaction, MediaKind, MediaPainter, NavigationKey, Painter},
    AppEvent, UiSender, Update,
};
use std::{
    cell::Cell,
    time::{Duration, Instant},
};
rustyui_sdl2::views!();
use views::{tv_details as details, tv_fullscreen as full, tv_live as guide, Route};

const SEASONS: [details::SeasonsItem<'static>; 4] = [
    details::SeasonsItem {
        id: 2,
        title: "Season 2",
    },
    details::SeasonsItem {
        id: 4,
        title: "Season 4",
    },
    details::SeasonsItem {
        id: 6,
        title: "Season 6",
    },
    details::SeasonsItem {
        id: 8,
        title: "Season 8",
    },
];

struct Loaded {
    season: u64,
    episodes: Vec<details::EpisodesItem<'static>>,
}
/// Provide example records in place of the application's database query.
fn episodes(season: u64) -> Loaded {
    let episodes=["Night train","A quiet crossing","Return trip"].into_iter().enumerate().map(|(i,title)|details::EpisodesItem{
        id:season*10+i as u64,art:if i==0 {"night"}else{"crossing"},title,status:if i==0{"Watched"}else{"New"},
        overview:"After the last train leaves, an unexpected visitor brings news from the coast. The crew must decide whether to turn back."
    }).collect();
    Loaded { season, episodes }
}
struct Browser {
    route: Route,
    selected: u64,
    rows: Vec<details::EpisodesItem<'static>>,
    loading: bool,
    sender: Option<UiSender<Loaded>>,
    focus: Cell<Option<details::Action>>,
    enter_episodes: bool,
    frame: u32,
    next: Instant,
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
    fn update(&mut self, event: Update<'_, Loaded>) -> bool {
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
    /// Draw app-owned sample frames at their authored positions and keep captions in document order.
    fn draw(
        &self,
        state: &mut Interaction,
        host: &mut rustyui_sdl2::SdlPainter<'_>,
    ) -> Result<(), String> {
        state.set_directional_navigation(true);
        let mut present = |p: &mut rustyui_sdl2::SdlPainter<'_>,
                           slot: rustyui_sdl2::canvas::MediaSlot<'_>| {
            let [x, y, w, h] = slot.bounds;
            let color = if slot.kind == MediaKind::Surface {
                0x203858
            } else if slot.source == "night" {
                0x31665e
            } else {
                0x654962
            };
            p.rect(x, y, w as u32, h as u32, color)?;
            let offset = if slot.kind == MediaKind::Surface {
                self.frame % w as u32
            } else {
                w as u32 / 3
            };
            p.rect(x + offset as i32, y, 5, h as u32, 0x79b7a7)
        };
        let mut p = MediaPainter::new(host, &mut present);
        match self.route {
            Route::TvDetails => {
                let heading = if self.loading {
                    format!("Loading season {}…", self.selected)
                } else {
                    format!("Selected season {}", self.selected)
                };
                let props = details::Props {
                    seasons: &SEASONS,
                    episodes: &self.rows,
                    selected: Some(&heading),
                };
                details::layout_with_props(state, &props)?;
                if let Some(target) = self.focus.get() {
                    if state.focus_action(&details::PAGE, details::action, target) {
                        self.focus.set(None);
                    }
                }
                details::paint_with_props(&mut p, state, &props)
            }
            Route::TvLive => {
                if state.focused_target().is_none() {
                    state.focus_action(&guide::PAGE, guide::action, guide::Action::Expand);
                }
                guide::paint_with_props(
                    &mut p,
                    state,
                    &guide::Props {
                        caption: Some("Full screen"),
                    },
                )
            }
            Route::TvFullscreen => {
                if state.focused_target().is_none() {
                    state.focus_action(&full::PAGE, full::action, full::Action::Back);
                }
                full::paint_with_props(&mut p, state, &full::Props::default())
            }
            _ => unreachable!(),
        }
    }
}
/// Launch the episode browser and reserve frame deadlines only while the synthetic player is visible.
fn main() -> Result<(), String> {
    let model = Browser {
        route: Route::TvDetails,
        selected: 2,
        rows: episodes(2).episodes,
        loading: false,
        sender: None,
        focus: Cell::new(Some(details::Action::Season { key: 2 })),
        enter_episodes: false,
        frame: 0,
        next: Instant::now(),
    };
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
