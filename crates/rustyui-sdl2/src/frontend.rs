//! Connect typed routes, worker messages and compiled views to the native SDL host.
use crate::{app::run_loop, messages::Inbox, AppEvent, SdlPainter, UiSender};
use rustyui_canvas::{Destination, Interaction};
use std::time::Instant;

/// A window-thread update from a worker or the native input adapter.
pub enum Update<'a, T> {
    /// A typed value delivered in send order.
    Message(T),
    /// A control activation, platform event or requested deadline.
    Input(AppEvent<'a>),
}

/// Open a routed app and let start distribute a UI sender to its background workers.
/// Return true from update to redraw. A missing deadline sleeps until input or a message.
pub fn run_frontend<M, R: Destination, T: Send>(
    model: M,
    route: impl Fn(&M) -> R,
    deadline: impl Fn(&M) -> Option<Instant>,
    start: impl FnOnce(&mut M, UiSender<T>) -> Result<(), String>,
    mut update: impl FnMut(&mut M, Update<'_, T>) -> bool,
    draw: impl FnMut(&M, &mut Interaction, &mut SdlPainter<'_>) -> Result<(), String>,
) -> Result<(), String> {
    run_loop(
        model,
        |m| {
            let r = route(m);
            (r.page(), r)
        },
        deadline,
        |sdl, model| {
            let inbox = Inbox::open(sdl.event()?)?;
            start(model, inbox.sender())?;
            Ok(move |m: &mut M, event: AppEvent<'_>| {
                if let AppEvent::Platform(e) = &event {
                    if let Some(batch) = inbox.receive(e) {
                        let mut dirty = false;
                        for value in batch {
                            dirty |= update(m, Update::Message(value));
                        }
                        return dirty;
                    }
                }
                update(m, Update::Input(event))
            })
        },
        |old, new, state| {
            old.suspend(std::mem::take(state));
            *state = new.resume();
        },
        draw,
    )
}
