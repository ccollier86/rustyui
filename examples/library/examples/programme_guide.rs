//! Open a compiled guide shell with a proportional schedule on the host's existing SDL canvas.
#[path = "programme_guide/catalog.rs"]
mod catalog;
#[path = "programme_guide/input.rs"]
mod input;
#[cfg(test)]
#[path = "programme_guide/input_test.rs"]
mod input_test;
#[path = "programme_guide/policy.rs"]
mod policy;
#[path = "programme_guide/render.rs"]
mod render;
use rustyui_sdl2::canvas::{
    lanes::{Frame, Hit, Lanes, State, Viewport},
    Interaction,
};
use rustyui_sdl2::Event;
rustyui_sdl2::views!();
use views::programme_schedule as view;

struct Guide {
    data: Lanes,
    state: State,
    viewport: Option<Viewport>,
    frame: Frame,
    browsing: bool,
    following: bool,
    pressed: Option<Hit>,
    status: String,
}
/// Bind the demo clock and source records to a fresh viewport.
fn initial() -> Result<Guide, String> {
    Ok(Guide {
        data: catalog::lineup()?,
        state: State::new(catalog::START..catalog::END, 90 * catalog::MINUTE)?,
        viewport: None,
        frame: Frame::default(),
        browsing: true,
        following: true,
        pressed: None,
        status: "09:35 · Programme guide".into(),
    })
}
/// Drive the host-owned schedule and the compiled toolbar in one event-driven window.
fn main() -> Result<(), String> {
    let mut guide = initial()?;
    rustyui_sdl2::with_canvas("Programme guide", view::SIZE, |sdl, p| {
        let mut events = sdl.event_pump()?;
        let mut ui = Interaction::default();
        ui.set_directional_navigation(true);
        let mut dirty = true;
        loop {
            if dirty {
                let (w, h) = p.canvas.window().size();
                let size = (w.max(1), h.max(1));
                p.canvas
                    .set_logical_size(size.0, size.1)
                    .map_err(|e| e.to_string())?;
                ui.resize(&view::PAGE, size)?;
                guide.draw(&mut ui, p)?;
                p.canvas.present();
                dirty = false;
            }
            let event = events.wait_event();
            match event {
                Event::Quit { .. }
                | Event::Window {
                    win_event: sdl2::event::WindowEvent::Close,
                    ..
                } => return Ok(()),
                Event::Window {
                    win_event:
                        sdl2::event::WindowEvent::SizeChanged(..) | sdl2::event::WindowEvent::Exposed,
                    ..
                } => dirty = true,
                _ => {
                    if let Some(input) = rustyui_sdl2::translate(&event) {
                        dirty |= guide.input(&mut ui, input);
                    }
                }
            }
        }
    })
}
