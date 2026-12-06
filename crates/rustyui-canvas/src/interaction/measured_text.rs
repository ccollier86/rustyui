//! Cache measured responsive text and publish its layout to paint, focus, surfaces and pointer dispatch together.
use super::Interaction;
use crate::{layout, Face, InstanceNode, Page, Painter, TextWidth};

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

type ReadText<'text, 'reader> =
    dyn Fn(usize, Option<&InstanceNode>) -> Option<TextLeaf<'text>> + 'reader;
type FontMetrics<'a> = dyn FnMut(TextLeaf<'_>, TextWidth) -> Result<[f32; 2], String> + 'a;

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
        let viewport = self.viewport.ok_or("resize before measuring text")?;
        let identity = std::ptr::from_ref(page) as usize;
        if self.text_layout_current(identity, &read) {
            return Ok(());
        }
        let nodes = styles(self.instances());
        self.install_measured_text(page, viewport, nodes, &read, &mut |leaf, width| {
            p.measure_text(leaf.face, leaf.size, leaf.text, width, leaf.lines)
        })
    }

    /// Visit only mounted text dependencies in live-node order for cache comparison and publication.
    fn label_values<'text: 's, 's>(
        &'s self,
        read: &'s ReadText<'text, '_>,
    ) -> impl Iterator<Item = (usize, &'s str)> + use<'s, 'text> {
        let mounted = self.instances();
        (0..self.rectangles.len()).filter_map(move |i| Some((i, read(i, mounted.get(i))?.text)))
    }

    /// Reuse a solved page when its geometry and every text dependency agree.
    #[inline(never)]
    fn text_layout_current(&self, identity: usize, read: &ReadText<'_, '_>) -> bool {
        self.measured.as_deref().is_some_and(|m| {
            m.pending.is_none()
                && m.page == identity
                && self
                    .label_values(read)
                    .eq(m.labels.iter().map(|(i, text)| (*i, text.as_str())))
        })
    }

    /// Solve a changed view and publish its shared geometry without specializing the solver on each model or painter.
    #[inline(never)]
    fn install_measured_text(
        &mut self,
        page: &Page<'_>,
        viewport: (u32, u32),
        nodes: Vec<(usize, layout::Style)>,
        read: &ReadText<'_, '_>,
        metrics: &mut FontMetrics<'_>,
    ) -> Result<(), String> {
        use layout::{AvailableSpace, Size};
        let identity = std::ptr::from_ref(page) as usize;
        let mounted = self.instances();
        let mut geometry = layout::solve(viewport, nodes, true, &mut |i, known, available| {
            let Some(leaf) = read(i, mounted.get(i)) else {
                return Ok(Size::ZERO);
            };
            let width = known.width.map_or_else(
                || match available.width {
                    AvailableSpace::Definite(w) => TextWidth::AtMost(w),
                    AvailableSpace::MinContent => TextWidth::MinContent,
                    AvailableSpace::MaxContent => TextWidth::MaxContent,
                },
                TextWidth::AtMost,
            );
            let single_line = leaf.lines.unwrap_or(1) == 1;
            let [w, h] = metrics(leaf, width)?;
            if !w.is_finite() || !h.is_finite() || w < 0. || h < 0. {
                return Err("invalid native text metrics".into());
            }
            let intrinsic = if single_line {
                width.single_line_extent(w)
            } else {
                w
            };
            Ok(Size {
                width: known.width.unwrap_or(intrinsic),
                height: known.height.unwrap_or(h),
            })
        })?;
        let labels = self
            .label_values(read)
            .map(|(i, text)| (i, text.to_owned()))
            .collect();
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
