//! Supply the example season records and episode query.
use super::details;
pub(super) const SEASONS: [details::SeasonsItem<'static>; 4] = [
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

pub(super) struct Loaded {
    pub(super) season: u64,
    pub(super) episodes: Vec<details::EpisodesItem<'static>>,
}
/// Provide example records in place of the application's database query.
pub(super) fn episodes(season: u64) -> Loaded {
    let overview = "After the last train leaves, an unexpected visitor brings news from the coast. The crew must decide whether to turn back.";
    let episodes = ["Night train", "A quiet crossing", "Return trip"]
        .into_iter()
        .enumerate()
        .map(|(i, title)| details::EpisodesItem {
            id: season * 10 + i as u64,
            art: if i == 0 { "night" } else { "crossing" },
            title,
            status: if i == 0 { "Watched" } else { "New" },
            overview,
        })
        .collect();
    Loaded { season, episodes }
}
