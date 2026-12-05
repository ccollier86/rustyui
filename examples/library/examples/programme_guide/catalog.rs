//! Supply sample lane metadata and stable intervals independently of the host's guide geometry.
use rustyui_sdl2::canvas::lanes::{Interval, Lane, Lanes};

pub(super) const MINUTE: i64 = 60_000;
pub(super) const START: i64 = 9 * 60 * MINUTE;
pub(super) const NOW: i64 = START + 35 * MINUTE;
pub(super) const END: i64 = START + 5 * 60 * MINUTE;
const NAMES: [&str; 8] = [
    "Public One",
    "Field Sports",
    "City News",
    "Film Club",
    "Arts",
    "Documentary",
    "Local",
    "Science",
];
const TITLES: [&str; 6] = [
    "Morning edition",
    "On the road",
    "The long game",
    "Intermission",
    "Live studio",
    "Evening report",
];

/// Eligibility supplied by the sample listing service.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ProgrammeKind {
    Playable,
    Restricted,
    Gap,
}
/// Look up the fixture's rights and gap metadata by channel and occurrence.
pub(super) fn kind(channel: u64, occurrence: u64) -> ProgrammeKind {
    match (channel + occurrence) % 11 {
        3 => ProgrammeKind::Gap,
        6 => ProgrammeKind::Restricted,
        _ => ProgrammeKind::Playable,
    }
}
/// Build a small deterministic lineup with unequal durations, restrictions and explicit gaps.
pub(super) fn lineup() -> Result<Lanes, String> {
    let mut lanes = Vec::new();
    for id in 0..NAMES.len() {
        let mut intervals = Vec::new();
        let mut t = START;
        for (i, duration) in [15, 45, 30, 20, 75, 115]
            .into_iter()
            .cycle()
            .skip(id % 3)
            .enumerate()
        {
            let end = t + duration * MINUTE;
            intervals.push(Interval {
                id: i as u64,
                start: t,
                end,
            });
            t = end;
            if t >= END {
                break;
            }
        }
        lanes.push(Lane {
            id: id as u64,
            intervals,
        });
    }
    Lanes::new(lanes)
}
/// Resolve the display label for a lane in the sample lineup.
pub(super) fn channel(id: u64) -> &'static str {
    NAMES[id as usize]
}
/// Resolve record text, including the two kinds of non-playable schedule entries.
pub(super) fn title(id: u64, kind: ProgrammeKind) -> &'static str {
    match kind {
        ProgrammeKind::Gap => "No listings",
        ProgrammeKind::Restricted => "Restricted programme",
        ProgrammeKind::Playable => TITLES[id as usize % TITLES.len()],
    }
}
/// Format a fixture timestamp in its display clock.
pub(super) fn time(ms: i64) -> String {
    format!(
        "{:02}:{:02}",
        ms.div_euclid(60 * MINUTE) % 24,
        ms.div_euclid(MINUTE) % 60
    )
}
