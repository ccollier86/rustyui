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
        let mut pressed = None;
        loop {
            if dirty {
                let (w, h) = p.canvas.window().size();
                let size = (w.max(1), h.max(1));
                p.canvas
                    .set_logical_size(size.0, size.1)
                    .map_err(|e| e.to_string())?;
                ui.resize(&view::PAGE, size)?;
                board.draw(p, &mut ui)?;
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
                    pressed = None;
                    dirty = true;
                }
                _ => match rustyui_sdl2::translate(&event) {
                    Some(Input::Down(x, y)) => pressed = board.frame.hit(x, y).map(|h| h.item()),
                    Some(Input::Up(x, y)) => {
                        let previous = pressed.take();
                        if let Some(hit) =
                            board.frame.hit(x, y).filter(|h| Some(h.item()) == previous)
                        {
                            board.select(hit);
                            dirty = true;
                        }
                    }
                    Some(Input::Blur) => pressed = None,
                    Some(Input::Vertical(up)) => {
                        dirty = board.navigate(if up { Direction::Up } else { Direction::Down })
                    }
                    Some(Input::Arrow(left)) => {
                        dirty = board.navigate(if left {
                            Direction::Left
                        } else {
                            Direction::Right
                        })
                    }
                    Some(Input::PanAt { x, y, dx, dy }) => {
                        pressed = None;
                        dirty = board.pan(x, y, dx.round() as i32, dy.round() as i32);
                    }
                    Some(Input::ScrollAt { x, y, pixels }) => {
                        pressed = None;
                        dirty = board.pan(x, y, 0, pixels.round() as i32);
                    }
                    _ => (),
                },
            }
        }
    })
}
