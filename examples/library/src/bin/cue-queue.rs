//! Connect an ordinary Rust set list to a reusable native collection view.
use rustyui_sdl2::{canvas, AppEvent};
rustyui_sdl2::views!();
use views::queue;
#[path = "queue/model.rs"]
mod model;
use model::SetList;
#[cfg(test)]
#[path = "queue/tests.rs"]
mod tests;
#[cfg(test)]
#[path = "queue/window_test.rs"]
mod window_test;

/// Paint the current model, borrowing row values and selection for this frame.
fn draw(
    set: &SetList,
    state: &mut canvas::Interaction,
    painter: &mut impl canvas::Painter,
) -> Result<(), String> {
    let summary = match set.cues.len() {
        0 => "Empty set".into(),
        1 => "1 cue · Selected".into(),
        n => format!("{n} cues · Selected"),
    };
    queue::paint_with_props(
        painter,
        state,
        &queue::Props {
            cues: &set.cues,
            selected: Some(set.selected_title()),
            summary: Some(&summary),
        },
    )
}

/// Open the native set list and dispatch its typed actions to application logic.
fn main() -> Result<(), String> {
    rustyui_sdl2::run_app(
        SetList::demo(),
        |_| &queue::PAGE,
        |_| None,
        |set, event: AppEvent<'_>| event.action(queue::action).is_some_and(|a| set.apply(a)),
        |set, state, painter| draw(set, state, painter),
    )
}
