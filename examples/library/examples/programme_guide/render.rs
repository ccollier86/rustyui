//! Paint a compiled guide shell and decorate the projection's already-clipped visible regions.
use super::{catalog, policy, view, Guide};
use rustyui_sdl2::{
    canvas::{
        lanes::{Item, Metrics, Viewport},
        Face, Interaction, MediaPainter, Painter,
    },
    SdlPainter,
};

impl Guide {
    /// Draw a frame using the authored bounds of both host slots and retain only current hit geometry.
    pub(super) fn draw(
        &mut self,
        s: &mut Interaction,
        p: &mut SdlPainter<'_>,
    ) -> Result<(), String> {
        self.frame.clear();
        self.viewport = None;
        let status = &self.status;
        let mut present = |p: &mut SdlPainter<'_>, slot: rustyui_sdl2::canvas::MediaSlot<'_>| {
            if slot.source == "preview" {
                let [x, y, w, h] = slot.bounds;
                p.rect(x, y, w as u32, h as u32, 0x204654)?;
                return p.ellipsized(
                    (x + 6, y + 24, w.saturating_sub(12).max(0) as u32),
                    Face::Bold,
                    14,
                    0xffffff,
                    "LIVE",
                );
            }
            let viewport = Viewport::from_slot(
                slot,
                Metrics {
                    label_width: 120,
                    ruler_height: 28,
                    row_height: 42,
                },
            )?;
            self.viewport = Some(viewport);
            if self.state.cursor().is_none() {
                self.state.focus(
                    &self.data,
                    viewport,
                    rustyui_sdl2::canvas::lanes::Cursor {
                        lane: 0,
                        position: catalog::NOW,
                    },
                );
            }
            if self.following {
                policy::follow(&mut self.state, catalog::NOW);
            }
            self.frame.project(
                &self.data,
                &self.state,
                viewport,
                policy::decorations(&[policy::clock(catalog::NOW)]),
            );
            let selected = self
                .state
                .cursor()
                .and_then(|c| self.data.at(c.lane, c.position).map(|p| (c.lane, p.id)));
            for region in self.frame.regions() {
                let [x, y, w, h] = region.rect;
                let (fill, text): (u32, std::borrow::Cow<'_, str>) = match region.item {
                    Item::Tick(t) => (0x203345, catalog::time(t).into()),
                    Item::Lane(id) => (0x233e50, catalog::channel(id).into()),
                    Item::Interval { lane, interval } => {
                        let fill = if self.browsing && selected == Some((lane, interval)) {
                            0x28766c
                        } else {
                            0x2b4357
                        };
                        (
                            fill,
                            catalog::title(interval, catalog::kind(lane, interval)).into(),
                        )
                    }
                    Item::Marker(_) => {
                        p.rect(x, y, w as u32, h as u32, 0xffc866)?;
                        continue;
                    }
                };
                p.with_clip(region.rect, |p| {
                    p.rect(x, y, (w - 1).max(0) as u32, (h - 1).max(0) as u32, fill)?;
                    if w > 10 {
                        p.ellipsized(
                            (x + 5, y + 3, (w - 10) as u32),
                            Face::Sans,
                            14,
                            0xf2f5f8,
                            &text,
                        )?;
                    }
                    Ok(())
                })?;
            }
            Ok(())
        };
        view::paint_with_props(
            &mut MediaPainter::new(p, &mut present),
            s,
            &view::Props {
                status: Some(status),
            },
        )
    }
}
