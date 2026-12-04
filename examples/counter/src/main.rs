//! Run an event-driven counter whose UI is authored in HTML and whose model is ordinary Rust.
use rustyui_sdl2::{canvas, AppEvent};
rustyui_sdl2::views!();
use views::home;
#[cfg(test)]
mod tests;

/// Borrow the current count for a single paint into any native host.
fn draw(
    count: &u64,
    state: &mut canvas::Interaction,
    painter: &mut impl canvas::Painter,
) -> Result<(), String> {
    let label = count.to_string();
    home::paint_with_props(
        painter,
        state,
        &home::Props {
            count: Some(&label),
            can_undo: Some(*count > 0),
            empty: Some(*count == 0),
        },
    )
}

/// Update the model on a typed user action, requesting a frame only when the count changes.
fn update(count: &mut u64, event: AppEvent<'_>) -> bool {
    let next = match event.action(home::action) {
        Some(home::Action::Complete) => count.saturating_add(1),
        Some(home::Action::Undo) => count.saturating_sub(1),
        Some(home::Action::Reset) => 0,
        None => return false,
    };
    let changed = next != *count;
    *count = next;
    changed
}

/// Display the generated view in the shared SDL host.
fn main() -> Result<(), String> {
    rustyui_sdl2::run_app(
        0,
        |_| &home::PAGE,
        |_| None,
        update,
        |count, state, painter| draw(count, state, painter),
    )
}
