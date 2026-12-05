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
    /// Maximum number of wrapped lines, or one for an intrinsic single-line control.
    pub lines: u16,
}

#[derive(Default)]
pub(super) struct Measured {
    labels: Vec<(usize, String)>,
    page: usize,
}

impl Interaction {
    /// Request measurement on the next prepared frame after a change to host font metrics.
    pub fn invalidate_text_layout(&mut self) {
        self.measured = None;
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
            m.page == identity && labels().eq(m.labels.iter().map(|(i, text)| (*i, text.as_str())))
        }) {
            return Ok(());
        }
        let mut geometry =
            layout::solve(viewport, styles(mounted), true, |i, known, available| {
                let Some(leaf) = leaf(i) else {
                    return Ok(Size::ZERO);
                };
                let width = known.width.or(match available.width {
                    AvailableSpace::Definite(value) => Some(value),
                    AvailableSpace::MinContent if leaf.lines > 1 => Some(0.),
                    _ => None,
                });
                let [w, h] = p.measure_text(leaf.face, leaf.size, leaf.text, width, leaf.lines)?;
                if !w.is_finite() || !h.is_finite() || w < 0. || h < 0. {
                    return Err("invalid native text metrics".into());
                }
                Ok(Size {
                    width: known.width.unwrap_or(w),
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
        self.install_geometry(geometry);
        self.thumb_grab = grab;
        if moved {
            self.pressed = None;
        }
        self.measured = Some(Box::new(Measured {
            labels,
            page: identity,
        }));
        self.reveal_focus(page);
        self.hovered = self.pointer.and_then(|at| self.hit(page, at));
        Ok(())
    }
}
