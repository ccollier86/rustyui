//! Run generated CSS box constraints in native Rust and return absolute paint and hit regions.
/// Layout vocabulary used in generated source; HTML and CSS parsing stay in the build compiler.
pub use taffy::prelude::*;
pub use taffy::{geometry::Point, style::Overflow};
/// Solve the generated tree at the actual viewport size. Children follow their parent in document order.
pub fn resolve(viewport: (u32, u32), nodes: Vec<(usize, Style)>) -> Result<Vec<[i32; 4]>, String> {
    Ok(resolve_page(viewport, nodes)?.boxes)
}

/// Solve the page once and retain Taffy's reachable root scroll extent alongside its boxes.
pub fn resolve_page(
    viewport: (u32, u32),
    nodes: Vec<(usize, Style)>,
) -> Result<crate::PageGeometry, String> {
    let scrollable = nodes
        .first()
        .is_some_and(|(_, style)| style.overflow.y == Overflow::Scroll);
    let mut tree = TaffyTree::<()>::new();
    let mut ids = Vec::with_capacity(nodes.len());
    let mut parents = Vec::with_capacity(nodes.len());
    for (i, (parent, mut style)) in nodes.into_iter().enumerate() {
        if i == 0 {
            style.size = Size {
                width: length(viewport.0 as f32),
                height: length(viewport.1 as f32),
            };
        }
        let id = tree.new_leaf(style).map_err(|e| e.to_string())?;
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
    tree.compute_layout(
        root,
        Size {
            width: AvailableSpace::Definite(viewport.0 as f32),
            height: AvailableSpace::Definite(viewport.1 as f32),
        },
    )
    .map_err(|e| e.to_string())?;
    let mut rects = Vec::<[i32; 4]>::with_capacity(ids.len());
    for (i, id) in ids.into_iter().enumerate() {
        let l = tree.layout(id).map_err(|e| e.to_string())?;
        let [px, py, ..] = rects.get(parents[i]).copied().unwrap_or_default();
        rects.push([
            px + l.location.x as i32,
            py + l.location.y as i32,
            l.size.width as i32,
            l.size.height as i32,
        ]);
    }
    let root = tree.layout(root).map_err(|e| e.to_string())?;
    let limit = if scrollable {
        root.scroll_height().round() as i32
    } else {
        0
    };
    let scroll_y = if root.scrollable_overflow_rect.is_reversed().y {
        -limit..=0
    } else {
        0..=limit
    };
    Ok(crate::PageGeometry {
        boxes: rects,
        scroll_y,
    })
}
