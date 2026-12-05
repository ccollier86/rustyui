//! Route schedule input inside its clipped slot and leave the compiled toolbar to normal page dispatch.
use super::{
    catalog::{self, ProgrammeKind},
    view, Guide,
};
use rustyui_sdl2::canvas::{
    lanes::{Cursor, Direction, FocusPolicy, Hit, Movement, Viewport},
    Input, Interaction,
};

impl Guide {
    /// Focus a hit target while preserving a label click's place on the time axis.
    fn select_hit(&mut self, v: Viewport, hit: Hit) {
        let c = match hit {
            Hit::Marker(_) => return,
            Hit::Interval { cursor, .. } => cursor,
            Hit::Lane(lane) => Cursor {
                lane,
                position: self
                    .state
                    .cursor()
                    .map_or(self.state.start(), |c| c.position),
            },
        };
        self.browsing = true;
        self.following = false;
        self.state.focus(&self.data, v, c);
        self.describe();
    }
    /// Display the keyed selection in the shell's model-owned status text.
    fn describe(&mut self) {
        if let Some(c) = self.state.cursor() {
            let label = self.data.at(c.lane, c.position).map_or("No listings", |p| {
                catalog::title(p.id, catalog::kind(c.lane, p.id))
            });
            self.status = format!(
                "{} · {} · {label}",
                catalog::channel(c.lane),
                catalog::time(c.position)
            );
        }
    }
    /// Handle pointer capture, pan, remote time navigation and toolbar actions using the latest frame.
    pub(super) fn input(&mut self, ui: &mut Interaction, input: Input) -> bool {
        let Some(v) = self.viewport else { return false };
        match input {
            Input::ScrollAt { x, y, pixels } if v.contains(x, y) => {
                self.pressed = None;
                self.state
                    .pan_pixels(&self.data, v, 0, pixels.round() as i32);
                return true;
            }
            Input::PanAt { x, y, dx, dy } if v.contains(x, y) => {
                self.pressed = None;
                if dx != 0.0 {
                    self.following = false;
                }
                self.state
                    .pan_pixels(&self.data, v, dx.round() as i32, dy.round() as i32);
                return true;
            }
            Input::Down(x, y) if v.contains(x, y) => {
                self.pressed = self.frame.hit(x, y);
                return false;
            }
            Input::Down(..) => {
                self.pressed = None;
                self.browsing = false;
            }
            Input::Blur => self.pressed = None,
            Input::Up(x, y) if self.pressed.is_some() || v.contains(x, y) => {
                if let (Some(previous), Some(hit)) = (self.pressed.take(), self.frame.hit(x, y)) {
                    if previous.item() == hit.item() {
                        ui.handle_page(&view::PAGE, Input::Blur);
                        self.select_hit(v, hit);
                        return true;
                    }
                }
                return false;
            }
            Input::Escape | Input::Tab(_) if self.browsing => {
                self.browsing = false;
                ui.focus_action(&view::PAGE, view::action, view::Action::Browse);
                return true;
            }
            Input::Enter if self.browsing => {
                if let Some((id, p)) = self
                    .state
                    .cursor()
                    .and_then(|c| Some((c.lane, self.data.at(c.lane, c.position)?)))
                {
                    if catalog::kind(id, p.id) == ProgrammeKind::Playable {
                        self.status = format!(
                            "Watch requested · {} · {}",
                            catalog::channel(id),
                            catalog::title(p.id, ProgrammeKind::Playable)
                        );
                        return true;
                    }
                }
                return false;
            }
            _ => (),
        }
        let direction = match input {
            Input::Arrow(true) => Some(Direction::Left),
            Input::Arrow(false) => Some(Direction::Right),
            Input::Vertical(true) => Some(Direction::Up),
            Input::Vertical(false) => Some(Direction::Down),
            _ => None,
        };
        if let Some(d) = direction.filter(|_| self.browsing) {
            self.following = false;
            match self
                .state
                .navigate(&self.data, v, d, FocusPolicy::default())
            {
                Movement::Moved => self.describe(),
                Movement::Boundary if matches!(d, Direction::Left | Direction::Right) => {
                    self.status = "End of the loaded guide".into()
                }
                Movement::Boundary => return false,
            }
            return true;
        }
        let dirty = ui.handle_page(&view::PAGE, input);
        if let Some(action) = ui.take_action().and_then(|a| a.action(view::action)) {
            match action {
                view::Action::Browse => {
                    self.browsing = true;
                    ui.handle_page(&view::PAGE, Input::Blur);
                    self.describe();
                }
                view::Action::Now => {
                    self.following = true;
                    self.status = "Following 09:35 · sample clock".into();
                }
                view::Action::Earlier | view::Action::Later => {
                    let delta = if action == view::Action::Earlier {
                        -30
                    } else {
                        30
                    };
                    self.following = false;
                    self.state
                        .set_start(self.state.start() + delta * catalog::MINUTE);
                    self.status = format!("Browsing from {}", catalog::time(self.state.start()));
                }
            }
            return true;
        }
        dirty
    }
}
