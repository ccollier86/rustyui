//! Run generated CSS box constraints in native Rust and return absolute paint and hit regions.
/// Layout vocabulary used in generated source; HTML and CSS parsing stay in the build compiler.
pub use taffy::prelude::*;
pub use taffy::{geometry::Point, style::Overflow};
/// Solve the generated tree at the actual viewport size. Children follow their parent in document order.
pub fn resolve(viewport: (u32, u32), nodes: Vec<(usize, Style)>) -> Result<Vec<[i32; 4]>, String> {
    Ok(resolve_page(viewport, nodes)?.boxes)
}

/// Solve the page once, recording the reachable offsets and owning pane for each scrollable subtree.
pub fn resolve_page(
    viewport: (u32, u32),
    nodes: Vec<(usize, Style)>,
) -> Result<crate::PageGeometry, String> {
    solve(viewport, nodes, false, &mut |_, _, _| Ok(Size::ZERO))
}

/// Per-leaf metrics supplied by a host. This erased boundary keeps Taffy's layout algorithms shared across views.
type MeasureLeaf<'a> =
    dyn FnMut(usize, Size<Option<f32>>, Size<AvailableSpace>) -> Result<Size<f32>, String> + 'a;

/// Lay out compiled constraints with a native content-size provider for leaf nodes.
/// The callback receives the live node index, known content-box dimensions and available space.
#[inline(never)]
pub(crate) fn solve(
    viewport: (u32, u32),
    nodes: Vec<(usize, Style)>,
    text_contexts: bool,
    measure: &mut MeasureLeaf<'_>,
) -> Result<crate::PageGeometry, String> {
    let nested = nodes
        .iter()
        .skip(1)
        .any(|(_, s)| s.overflow.y != Overflow::Visible || s.overflow.x != Overflow::Visible);
    let has_sticky = nodes
        .iter()
        .skip(1)
        .any(|(_, s)| s.position == Position::Sticky);
    let mut sticky = crate::interaction::StickyLayout::default();
    let mut tree = TaffyTree::<usize>::new();
    let mut ids = Vec::with_capacity(nodes.len());
    let mut parents = Vec::with_capacity(nodes.len());
    for (i, (parent, mut style)) in nodes.into_iter().enumerate() {
        if has_sticky {
            let mut owner = sticky.owners.get(parent).copied().unwrap_or(0);
            if i > 0 && style.position == Position::Sticky {
                if let Some(top) = style.inset.top.resolve_to_option(0.0, |_, _| 0.0) {
                    sticky.entries.push(crate::interaction::Sticky {
                        node: i,
                        parent,
                        inset: top.round() as i32,
                        bottom_gap: 0,
                        shift: 0,
                    });
                    owner = sticky.entries.len();
                    style.inset.top = auto();
                }
            }
            sticky.owners.push(owner);
        }
        if i == 0 {
            style.size = Size {
                width: length(viewport.0 as f32),
                height: length(viewport.1 as f32),
            };
        }
        let id = if text_contexts {
            tree.new_leaf_with_context(style, i)
        } else {
            tree.new_leaf(style)
        }
        .map_err(|e| e.to_string())?;
        if i > 0 {
            let parent_id = ids
                .get(parent)
                .copied()
                .ok_or("layout parent must precede its child")?;
            tree.add_child(parent_id, id).map_err(|e| e.to_string())?;
        }
        ids.push(id);
        parents.push(parent);
    }
    let root = *ids.first().ok_or("layout requires a root")?;
    let mut failure = None;
    tree.compute_layout_with_measure(
        root,
        Size {
            width: AvailableSpace::Definite(viewport.0 as f32),
            height: AvailableSpace::Definite(viewport.1 as f32),
        },
        |inputs, _, context, style| {
            taffy::compute_leaf_layout(
                inputs,
                style,
                |_, _| 0.,
                |known, space| {
                    let Some(index) = context.as_deref() else {
                        return Size::ZERO;
                    };
                    if failure.is_some() {
                        return Size::ZERO;
                    }
                    measure(*index, known, space).unwrap_or_else(|error| {
                        failure = Some(error);
                        Size::ZERO
                    })
                },
            )
        },
    )
    .map_err(|e| e.to_string())?;
    if let Some(error) = failure {
        return Err(error);
    }
    let mut panes = Vec::new();
    let mut owners = Vec::new();
    let mut scroll_x = 0..=0;
    let mut scroll_y = 0..=0;
    let mut rects = Vec::<[i32; 4]>::with_capacity(ids.len());
    for entry in &mut sticky.entries {
        let parent = tree.layout(ids[entry.parent]).map_err(|e| e.to_string())?;
        let child = tree.layout(ids[entry.node]).map_err(|e| e.to_string())?;
        entry.bottom_gap =
            (parent.padding.bottom + parent.border.bottom + child.margin.bottom).round() as i32;
    }
    for (i, id) in ids.into_iter().enumerate() {
        let l = tree.layout(id).map_err(|e| e.to_string())?;
        let mut owner = owners.get(parents[i]).copied().unwrap_or(0);
        let overflow = tree.style(id).map_err(|e| e.to_string())?.overflow;
        if overflow.x != Overflow::Visible || overflow.y != Overflow::Visible {
            let axes = [
                overflow.x == Overflow::Scroll,
                overflow.y == Overflow::Scroll,
            ];
            let reversed = l.scrollable_overflow_rect.is_reversed();
            let range = |enabled, extent: f32, reverse| {
                let limit = if enabled { extent.round() as i32 } else { 0 };
                if reverse {
                    -limit..=0
                } else {
                    0..=limit
                }
            };
            let range_x = range(axes[0], l.scroll_width(), reversed.x);
            let range = range(axes[1], l.scroll_height(), reversed.y);
            if i == 0 {
                scroll_x = range_x;
                scroll_y = range;
            } else {
                panes.push(crate::geometry::PaneGeometry {
                    node: i,
                    identity: (i, None),
                    axes,
                    range_x,
                    range,
                });
                owner = panes.len();
            }
        }
        if nested {
            owners.push(owner);
        }
        let [px, py, ..] = rects.get(parents[i]).copied().unwrap_or_default();
        rects.push([
            px + l.location.x as i32,
            py + l.location.y as i32,
            l.size.width as i32,
            l.size.height as i32,
        ]);
    }
    // Each child's owner is now known. A pane's own border box belongs to its enclosing pane.
    for pane in panes.iter().rev() {
        owners[pane.node] = owners[parents[pane.node]];
    }
    Ok(crate::PageGeometry {
        boxes: rects,
        sticky,
        owners,
        panes,
        scroll_x,
        scroll_y,
    })
}
