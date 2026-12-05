//! Run a project planner with team lanes, working-day units and a selectable milestone.
#[path = "project_planner/board.rs"]
mod board;
#[cfg(test)]
#[path = "project_planner/board_test.rs"]
mod board_test;
#[path = "project_planner/plan.rs"]
mod plan;
use rustyui_sdl2::{
    canvas::{lanes::Direction, Input, Interaction},
    Event,
};
rustyui_sdl2::views!();
use views::project_planner as view;

/// Draw the responsive planner on demand and deliver pointer and keyboard input to the board.
fn main() -> Result<(), String> {
    let mut board = board::Board::new()?;
    rustyui_sdl2::with_canvas("Release planner", view::SIZE, |sdl, p| {
        let mut events = sdl.event_pump()?;
        let mut ui = Interaction::default();
        let mut dirty = true;
        let mut focus_selection = true;
        loop {
            if dirty {
                let (w, h) = p.canvas.window().size();
                let size = (w.max(1), h.max(1));
                p.canvas
                    .set_logical_size(size.0, size.1)
                    .map_err(|e| e.to_string())?;
                ui.resize(&view::PAGE, size)?;
                board.draw(p, &mut ui)?;
                if focus_selection {
                    if let Some(a) = board.selected_action() {
                        ui.focus_action(&view::PAGE, view::action, a);
                    }
                    board.draw(p, &mut ui)?;
                    focus_selection = false;
                }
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
                } => {
                    dirty = true;
                }
                _ => {
                    if let Some(input) = rustyui_sdl2::translate(&event) {
                        let direction = match input {
                            Input::Vertical(up) => {
                                Some(if up { Direction::Up } else { Direction::Down })
                            }
                            Input::Arrow(left) => Some(if left {
                                Direction::Left
                            } else {
                                Direction::Right
                            }),
                            _ => None,
                        };
                        if let Some(d) = direction.filter(|_| {
                            ui.focused_target()
                                .and_then(view::action)
                                .is_some_and(|a| matches!(a, view::Action::Inspect { .. }))
                        }) {
                            if let Some(a) = ui.focused_target().and_then(view::action) {
                                board.activate(a);
                            }
                            focus_selection = board.navigate(d);
                            dirty = focus_selection;
                        } else {
                            let pan = match input {
                                Input::PanAt { x, y, dx, dy } => {
                                    board.pan(x, y, dx.round() as i32, dy.round() as i32)
                                }
                                Input::ScrollAt { x, y, pixels } => {
                                    board.pan(x, y, 0, pixels.round() as i32)
                                }
                                _ => false,
                            };
                            dirty = ui.handle_page(&view::PAGE, input) || pan;
                            if let Some(action) = ui.take_action().and_then(view::action) {
                                board.activate(action);
                                dirty = true;
                            }
                        }
                    }
                }
            }
        }
    })
}
