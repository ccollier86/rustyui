//! Integrate measured host surfaces with mounted keyed input and focus.
use super::Interaction;
use crate::{MediaKind, MediaSlot, ObjectFit, Page, RegionReader};
impl Interaction {
    /// Reconcile compiled surface button geometry in the same key and layer transaction as ordinary controls.
    #[doc(hidden)]
    #[allow(clippy::too_many_arguments)]
    pub fn set_surface_rows(
        &mut self,
        page: &Page<'_>,
        template: &'static crate::CollectionTemplate,
        rows: &[crate::RowKeys<'_>],
        rules: &crate::RowRules,
        version: Option<crate::RowVersion<'_>>,
        model: Option<&crate::ModelConditions<'_>>,
        segments: &[crate::ChildRange<'_>],
        read: &RegionReader<'_>,
    ) -> Result<(), String> {
        if segments.is_empty() {
            self.reconcile_rows(
                page,
                template,
                rows,
                rules,
                version,
                model,
                segments,
                Some(read),
            )
        } else {
            self.nested_regions(page, template, rows, rules, model, segments, Some(read))
        }
    }
    /// Identify the live controls whose pointer, focus and semantic bounds follow the host clip.
    pub(super) fn is_surface_region(&self, node: usize) -> bool {
        self.collection
            .as_ref()
            .and_then(|c| c.local_region(node))
            .is_some()
    }

    /// Draw the original shape and glyph origin inside the same visible rectangle used for input.
    #[doc(hidden)]
    pub fn paint_surface_control<P: crate::Painter>(
        &self,
        node: usize,
        painter: &mut P,
        draw: impl FnOnce(&mut P, [i32; 4]) -> Result<(), String>,
    ) -> Result<(), String> {
        let Some(clip) = self.visible_bounds(node) else {
            return Ok(());
        };
        let collection = self
            .collection
            .as_ref()
            .ok_or("surface control requires mounted rows")?;
        let [left, top, width, height] = collection
            .local_region(node)
            .ok_or("missing surface control rectangle")?;
        let [x, y, _, _] = self.bounds(collection.nodes[node].parent)?;
        let bounds = [x.saturating_add(left), y.saturating_add(top), width, height];
        painter.with_clip(clip, |p| draw(p, bounds))
    }

    /// Release keyboard ownership when scrolling takes an entire projected control outside its clip.
    pub(super) fn clear_clipped_region_focus(&mut self, page: &Page<'_>) {
        let node = self.focus.and_then(|i| self.button_node(page, i));
        if node.is_some_and(|n| self.is_surface_region(n) && self.visible_bounds(n).is_none()) {
            self.focus = None;
            self.space = None;
            self.focus_anchor = None;
        }
    }

    /// Resolve a compiled surface in either the initial empty layout or a mounted collection.
    #[doc(hidden)]
    pub fn measured_surface(
        &self,
        template: usize,
        empty: usize,
        id: &'static str,
        alt: &'static str,
        fit: ObjectFit,
    ) -> Option<MediaSlot<'static>> {
        let node = match self.instances() {
            [] => empty,
            nodes => nodes.iter().position(|n| n.template == template)?,
        };
        Some(MediaSlot {
            source: id,
            alt,
            kind: MediaKind::Surface,
            radius: 0,
            fit,
            bounds: self.bounds(node).ok()?,
            clip: self.visible_bounds(node)?,
        })
    }
    /// Refresh mutable geometry without laying out unchanged rows. Moving a pressed region cancels that press.
    pub(crate) fn update_regions(&mut self, page: &Page<'_>, read: &RegionReader<'_>) {
        let Some(c) = self.collection.as_mut() else {
            return;
        };
        let mut changed = false;
        for index in 0..c.regions.len() {
            let (node, old) = c.regions[index];
            let local = read(&c.nodes[node]).unwrap_or_default();
            if old == local {
                continue;
            }
            c.regions[index].1 = local;
            self.rectangles[node] = c.region_box(node, local, &self.rectangles);
            if self.pressed.is_some() && self.pressed == c.nodes[node].button {
                self.pressed = None;
            }
            changed = true;
        }
        if changed {
            if self.focus.is_some_and(|i| !self.eligible(page, i)) {
                self.focus = None;
                self.space = None;
            }
            self.hovered = self.pointer.and_then(|p| self.hit(page, p));
        }
    }
}
