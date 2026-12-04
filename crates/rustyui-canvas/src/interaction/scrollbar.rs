//! Draw and operate the root scrollbar using the same scroll range as wheel and keyboard navigation.
use super::Interaction;
use crate::{Input, Painter};

struct Thumb {
    left: i32,
    width: u32,
    top: f64,
    height: u32,
    travel: i32,
    window_height: i32,
}

impl Interaction {
    /// Size the overlay thumb from the viewport's share of the scrollable document.
    fn thumb(&self) -> Option<Thumb> {
        let (w, h) = self.viewport?;
        let span = f64::from(self.scroll.max) - f64::from(self.scroll.min);
        if span <= 0.0 || w == 0 || h == 0 {
            return None;
        }
        let window_height = i32::try_from(h).unwrap_or(i32::MAX);
        let height = (f64::from(h) * f64::from(h) / (span + f64::from(h))).round() as u32;
        let height = height.max(20).min(window_height as u32);
        let travel = window_height - height as i32;
        let top = (self.scroll.offset - f64::from(self.scroll.min)) * f64::from(travel) / span;
        let width = w.min(10);
        Some(Thumb {
            left: (w - width) as i32,
            width,
            top,
            height,
            travel,
            window_height,
        })
    }

    /// Paint the track and thumb after the page's contents, only when the page overflows.
    pub fn paint_scrollbar(&self, painter: &mut impl Painter) -> Result<(), String> {
        if let Some(t) = self.thumb() {
            painter.rect(t.left, 0, t.width, t.window_height as u32, 0x303533)?;
            let inset = if t.width > 4 { 2 } else { 0 };
            painter.rect(
                t.left + inset as i32,
                t.top.round() as i32,
                t.width - inset * 2,
                t.height,
                0xa0aaa2,
            )?;
        }
        Ok(())
    }

    /// Exclude the scrollbar hit area from underlying application buttons.
    pub(super) fn over_scrollbar(&self, (x, y): (i32, i32)) -> bool {
        self.thumb().is_some_and(|t| {
            x >= t.left && x < t.left + t.width as i32 && y >= 0 && y < t.window_height
        })
    }

    /// Capture drags on the thumb or reposition it at a track click, consuming the matching pointer release.
    pub(super) fn scrollbar_input(&mut self, input: Input) -> Option<bool> {
        let t = self.thumb()?;
        let (x, y) = match input {
            Input::Down(x, y) if self.over_scrollbar((x, y)) => {
                let top = t.top.round() as i32;
                let within = (top..top + t.height as i32).contains(&y);
                self.thumb_grab = Some(if within {
                    f64::from(y) - t.top
                } else {
                    f64::from(t.height) / 2.0
                });
                self.space = None;
                self.pressed = None;
                self.outside_down = false;
                if within {
                    self.pointer = Some((x, y));
                    return Some(false);
                }
                (x, y)
            }
            Input::Move(x, y) | Input::Up(x, y) if self.thumb_grab.is_some() => (x, y),
            _ => return None,
        };
        let grab = self.thumb_grab?;
        self.pointer = Some((x, y));
        let span = f64::from(self.scroll.max) - f64::from(self.scroll.min);
        let top = (f64::from(y) - grab).clamp(0.0, f64::from(t.travel));
        let target = f64::from(self.scroll.min) + span * top / f64::from(t.travel.max(1));
        let moved = t.travel > 0 && self.move_scroll(target - self.scroll.offset);
        if matches!(input, Input::Up(..)) {
            self.thumb_grab = None;
        }
        Some(moved)
    }
}
