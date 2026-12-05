//! Configure the TV clock overlay, half-hour ruler and live-follow position in the host.
use super::catalog::{MINUTE, START};
use rustyui_sdl2::canvas::lanes::{Decorations, Marker, MarkerInput, State, Ticks};

/// Paint listings with the channel lineup's clock; the clock line passes pointer input through.
pub(super) fn clock(position: i64) -> Marker {
    Marker {
        id: 0,
        position,
        width: 1,
        input: MarkerInput::PassThrough,
    }
}
/// Supply the TV lineup's half-hour scale and its current-time overlay.
pub(super) fn decorations(markers: &[Marker]) -> Decorations<'_> {
    Decorations {
        ticks: Some(Ticks {
            origin: START,
            step: (30 * MINUTE as u64).try_into().unwrap(),
        }),
        markers,
    }
}
/// Keep the tuned time one quarter of the way across the guide while live follow is enabled.
pub(super) fn follow(state: &mut State, now: i64) {
    state.set_start(now.saturating_sub(state.visible_span() / 4));
}
