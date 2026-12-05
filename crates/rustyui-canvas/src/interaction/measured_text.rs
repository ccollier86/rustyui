//! Cache measured responsive text and publish its layout to paint, focus, surfaces and pointer dispatch together.
use super::Interaction;
use crate::{layout, Face, InstanceNode, Page, Painter};

/// A borrowed text leaf whose content contributes to native layout.
#[doc(hidden)]
pub struct TextLeaf<'a> {
    /// Actual content supplied by the page or a mounted record.
    pub text: &'a str,
    /// Native typeface shared with painting.
    pub face: Face,
    /// Authored logical pixel size.
    pub size: u16,
    /// Optional line clamp. A single-line control uses its unwrapped advance.
    pub lines: Option<u16>,
}

#[derive(Default)]
pub(super) struct Measured {
    labels: Vec<(usize, String)>,
    page: usize,
    pending: Option<(f64, f64, super::panes::PaneOffsets)>,
}

impl Interaction {
    /// Request measurement on the next prepared frame after a change to host font metrics.
    pub fn invalidate_text_layout(&mut self) {
        self.measured = None;
    }

    /// Retain scroll positions while an unmeasured constraint pass temporarily changes the content extent.
    pub(super) fn capture_text_scroll(&mut self) {
        if let Some(cache) = &mut self.measured {
            cache.pending.get_or_insert_with(|| {
                (
                    self.scroll.offset,
                    self.horizontal.offset,
                    self.panes.saved_offsets(),
                )
            });
        }
    }
    /// Resolve content sizes only after a geometry or text change, then publish one geometry for the whole page.
    #[doc(hidden)]
    pub fn measure_text_layout<'a>(
        &mut self,
        page: &Page<'_>,
        p: &mut impl Painter,
        read: impl Fn(usize, Option<&InstanceNode>) -> Option<TextLeaf<'a>>,
        styles: impl FnOnce(&[InstanceNode]) -> Vec<(usize, layout::Style)>,
    ) -> Result<(), String> {
        use layout::{AvailableSpace, Size};
        let viewport = self.viewport.ok_or("resize before measuring text")?;
        let identity = std::ptr::from_ref(page) as usize;
        let mounted = self.instances();
        let leaf = |i| read(i, mounted.get(i));
        let labels = || (0..self.rectangles.len()).filter_map(|i| Some((i, leaf(i)?.text)));
        if self.measured.as_deref().is_some_and(|m| {
            m.pending.is_none()
                && m.page == identity
                && labels().eq(m.labels.iter().map(|(i, text)| (*i, text.as_str())))
        }) {
            return Ok(());
        }
        let mut geometry =
            layout::solve(viewport, styles(mounted), true, |i, known, available| {
                let Some(leaf) = leaf(i) else {
                    return Ok(Size::ZERO);
                };
                use crate::TextWidth;
                let width = known.width.map_or_else(
                    || match available.width {
                        AvailableSpace::Definite(w) => TextWidth::AtMost(w),
                        AvailableSpace::MinContent => TextWidth::MinContent,
                        AvailableSpace::MaxContent => TextWidth::MaxContent,
                    },
                    TextWidth::AtMost,
                );
                let [w, h] = p.measure_text(leaf.face, leaf.size, leaf.text, width, leaf.lines)?;
                if !w.is_finite() || !h.is_finite() || w < 0. || h < 0. {
                    return Err("invalid native text metrics".into());
                }
                let intrinsic = if leaf.lines.unwrap_or(1) == 1 {
                    width.single_line_extent(w)
                } else {
                    w
                };
                Ok(Size {
                    width: known.width.unwrap_or(intrinsic),
                    height: known.height.unwrap_or(h),
                })
            })?;
        let labels = labels().map(|(i, text)| (i, text.to_owned())).collect();
        if let Some(c) = &self.collection {
            c.project(&mut geometry);
        }
        let moved = self
            .pressed
            .and_then(|b| self.button_node(page, b))
            .is_some_and(|i| self.rectangles.get(i) != geometry.boxes.get(i));
        let grab = self.thumb_grab;
        let pending = self
            .measured
            .take()
            .filter(|c| c.page == identity)
            .and_then(|c| c.pending)
            .map(|(y, x, mut panes)| {
                self.panes.reconcile_offsets(&mut panes);
                (
                    self.scroll.retained_offset(y),
                    self.horizontal.retained_offset(x),
                    panes,
                )
            });
        self.install_geometry(geometry);
        if let Some((y, x, panes)) = pending {
            self.scroll.offset = y.clamp(self.scroll.min.into(), self.scroll.max.into());
            self.horizontal.offset =
                x.clamp(self.horizontal.min.into(), self.horizontal.max.into());
            self.panes.restore_offsets(&panes);
            self.position_sticky();
        }
        self.thumb_grab = grab;
        if moved {
            self.pressed = None;
        }
        self.measured = Some(Box::new(Measured {
            labels,
            page: identity,
            pending: None,
        }));
        self.reveal_focus(page);
        self.hovered = self.pointer.and_then(|at| self.hit(page, at));
        Ok(())
    }
}
