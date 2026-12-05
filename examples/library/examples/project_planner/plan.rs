//! Keep team and work-package metadata in the planner and project only identities and day ranges.
use rustyui_sdl2::canvas::lanes::{Interval, Lane, Lanes};

/// Team names in display order, indexed only by the fixture's own team identifiers.
pub(super) const TEAMS: [&str; 3] = ["Design", "Engineering", "Operations"];
/// Named work packages keyed independently of their day ranges.
pub(super) const TASKS: [&str; 6] = [
    "Research",
    "Review",
    "Implement",
    "Test",
    "Rehearse",
    "Release",
];

/// Supply validated geometry for the planner's first two working weeks.
pub(super) fn lanes() -> Result<Lanes, String> {
    let teams = [
        [(0, 0, 3), (1, 5, 7)],
        [(2, 1, 5), (3, 6, 9)],
        [(4, 4, 6), (5, 8, 10)],
    ];
    Lanes::new(
        teams
            .into_iter()
            .enumerate()
            .map(|(id, tasks)| Lane {
                id: id as u64,
                intervals: tasks
                    .map(|(id, start, end)| Interval { id, start, end })
                    .to_vec(),
            })
            .collect(),
    )
}
