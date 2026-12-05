//! Scope an authored outline to the same scrollports and host surface as its owning control.
use super::{panes::intersect, Interaction};
use crate::{paint_stroke, Painter};

impl Interaction {
    /// Paint a compiled control outline through its enclosing clips without expanding its input geometry.
    #[doc(hidden)]
    pub fn paint_control_outline(
        &self,
        node: usize,
        p: &mut impl Painter,
        radius: u16,
        width: u16,
        offset: i32,
        rgba: u32,
    ) -> Result<(), String> {
        let (vw, vh) = self
            .viewport
            .ok_or("resize the responsive page before drawing")?;
        let viewport = [
            0,
            0,
            vw.try_into().unwrap_or(i32::MAX),
            vh.try_into().unwrap_or(i32::MAX),
        ];
        let (bounds, clip) = if let Some((collection, region)) = self
            .collection
            .as_ref()
            .and_then(|c| Some((c, c.local_region(node)?)))
        {
            if collection.nodes[node].hidden {
                return Ok(());
            }
            let parent = collection.nodes[node].parent;
            let Some(clip) = self.visible_bounds(parent) else {
                return Ok(());
            };
            let [x, y, _, _] = self.bounds(parent)?;
            (
                [
                    x.saturating_add(region[0]),
                    y.saturating_add(region[1]),
                    region[2],
                    region[3],
                ],
                Some(clip),
            )
        } else {
            (self.bounds(node)?, self.pane_clip(node))
        };
        let [x, y, w, h] = bounds;
        if w <= 0 || h <= 0 || rgba as u8 == 0 {
            return Ok(());
        }
        let reach = offset.saturating_add(i32::from(width)).max(0);
        let area = [
            x.saturating_sub(reach),
            y.saturating_sub(reach),
            w.saturating_add(reach.saturating_mul(2)),
            h.saturating_add(reach.saturating_mul(2)),
        ];
        let visible = intersect(area, clip.map_or(viewport, |c| intersect(c, viewport)));
        if visible[2] <= 0 || visible[3] <= 0 {
            return Ok(());
        }
        let draw = |p: &mut _| paint_stroke(p, bounds, radius, width, offset, rgba);
        if let Some(clip) = clip {
            p.with_clip(clip, draw)
        } else {
            draw(p)
        }
    }
}
