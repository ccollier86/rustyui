//! Render the active TV view and its host-owned sample media.
use super::{catalog::SEASONS, details, full, guide, model::Browser, Route};
use rustyui_sdl2::canvas::{Interaction, MediaKind, MediaPainter, Painter};
impl Browser {
    /// Draw app-owned sample frames at their authored positions and keep captions in document order.
    pub(super) fn draw(
        &self,
        state: &mut Interaction,
        host: &mut rustyui_sdl2::SdlPainter<'_>,
    ) -> Result<(), String> {
        state.set_directional_navigation(true);
        let mut present = |p: &mut rustyui_sdl2::SdlPainter<'_>,
                           slot: rustyui_sdl2::canvas::MediaSlot<'_>| {
            let [x, y, w, h] = slot.bounds;
            let color = if slot.kind == MediaKind::Surface {
                0x203858
            } else if slot.source == "night" {
                0x31665e
            } else {
                0x654962
            };
            p.rect(x, y, w as u32, h as u32, color)?;
            let offset = if slot.kind == MediaKind::Surface {
                self.frame % w as u32
            } else {
                w as u32 / 3
            };
            p.rect(x + offset as i32, y, 5, h as u32, 0x79b7a7)
        };
        let mut p = MediaPainter::new(host, &mut present);
        match self.route {
            Route::TvDetails => {
                let heading = if self.loading {
                    format!("Loading season {}…", self.selected)
                } else {
                    format!("Selected season {}", self.selected)
                };
                let props = details::Props {
                    seasons: &SEASONS,
                    episodes: &self.rows,
                    selected: Some(&heading),
                };
                details::layout_with_props(state, &props)?;
                if let Some(target) = self.focus.get() {
                    if state.focus_action(&details::PAGE, details::action, target) {
                        self.focus.set(None);
                    }
                }
                details::paint_with_props(&mut p, state, &props)
            }
            Route::TvLive => {
                if let Some(action) = self.guide_focus.take() {
                    state.focus_action(&guide::PAGE, guide::action, action);
                } else if !state.has_top_layer() && state.focused_target().is_none() {
                    state.focus_action(&guide::PAGE, guide::action, guide::Action::Expand);
                }
                let choices = self.drawer.rows();
                let panel = super::categories::Props {
                    categories: &choices,
                };
                state.paint_layers(
                    &mut p,
                    &guide::Props {
                        caption: Some("Full screen"),
                    },
                    self.drawer.open.then_some(&panel),
                )
            }
            Route::TvFullscreen => {
                if state.focused_target().is_none() {
                    state.focus_action(&full::PAGE, full::action, full::Action::Back);
                }
                full::paint_with_props(&mut p, state, &full::Props::default())
            }
            _ => unreachable!(),
        }
    }
}
