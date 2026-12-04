//! Solve flex rows and columns for a known logical viewport using Taffy at build time.
use crate::{
    screen_cascade,
    screen_style::{length, Alignment, Declarations, Typography, Value},
    stylesheet::Rule,
    Diagnostic,
};
use roxmltree::Node;
use std::path::Path;
use taffy::prelude::*;

/// Native coordinates and sizes resolved for one flex item relative to its containing box.
#[derive(Clone, Copy)]
pub(crate) struct Placement {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// Map a declared cross-axis alignment to Taffy, using CSS stretch as the default.
fn align(style: &Declarations) -> AlignItems {
    match style.get("align-items") {
        Some(Value::Alignment(Alignment::Start)) => AlignItems::START,
        Some(Value::Alignment(Alignment::Center)) => AlignItems::CENTER,
        Some(Value::Alignment(Alignment::End)) => AlignItems::END,
        _ => AlignItems::STRETCH,
    }
}
/// Translate the main-axis alignment, including distribution of free space between items.
fn justify(style: &Declarations) -> JustifyContent {
    match style.get("justify-content") {
        Some(Value::Alignment(Alignment::Center)) => JustifyContent::CENTER,
        Some(Value::Alignment(Alignment::End)) => JustifyContent::END,
        Some(Value::Alignment(Alignment::Between)) => JustifyContent::SPACE_BETWEEN,
        _ => JustifyContent::START,
    }
}
/// Resolve CSS padding for both flex-basis sizing and the nested content area.
fn padding(style: &Declarations) -> Rect<LengthPercentage> {
    let [top, right, bottom, left] = match style.get("padding") {
        Some(Value::Padding(edges)) => *edges,
        _ => [0; 4],
    };
    let len = |v: i32| LengthPercentage::from_length(v as f32);
    Rect {
        top: len(top),
        right: len(right),
        bottom: len(bottom),
        left: len(left),
    }
}
/// Build a single item's style from its declared or intrinsic dimensions and flex weight.
fn item(
    n: Node<'_, '_>,
    s: &Declarations,
    column: bool,
    stretch: bool,
    font: Typography,
) -> Result<Style, &'static str> {
    if n.has_attribute("hidden")
        || n.has_attribute("data-if")
        || n.has_attribute("data-fill")
        || n.attribute("role") == Some("tabpanel")
        || crate::screen_widgets::overlay(n)
    {
        return Err(
            "wrap changing flow content in a stable item, or put overlays directly under the page",
        );
    }
    let weight = match s.get("flex") {
        Some(Value::Grow(v)) => *v,
        _ => 0,
    };
    let single_line = matches!(n.tag_name().name(), "p" | "span" | "h1" | "h2");
    let width = length(s, "width");
    let mut height = length(s, "height");
    if height.is_none() && single_line && (column || !stretch) {
        height = Some(font.resolve(s).size);
    }
    if width.is_none() && !(if column { stretch } else { weight > 0 }) {
        return Err("supply a width for intrinsic horizontal content, give it a flex weight, or stretch it across a column");
    }
    if height.is_none() && !(if column { weight > 0 } else { stretch }) {
        return Err("supply a height, give this item a flex weight, or stretch it across a row");
    }
    let dim = |v: Option<i32>| v.map_or(Dimension::AUTO, |n| Dimension::from_length(n as f32));
    Ok(Style {
        size: Size {
            width: dim(width),
            height: dim(height),
        },
        min_size: Size {
            width: zero(),
            height: zero(),
        },
        padding: padding(s),
        flex_grow: f32::from(weight),
        flex_shrink: if weight > 0 { 1.0 } else { 0.0 },
        flex_basis: if weight > 0 {
            Dimension::from_length(0.0)
        } else {
            Dimension::AUTO
        },
        ..Default::default()
    })
}
/// Resolve direct children once. Nested containers receive their parent's allocated size on descent.
pub(crate) fn placements(
    path: &Path,
    source: &str,
    rules: &[Rule<Value>],
    n: Node<'_, '_>,
    style: &Declarations,
    size: (Option<i32>, Option<i32>),
    font: Typography,
) -> Result<Vec<Placement>, Diagnostic> {
    let fail =
        |at: Node<'_, '_>, message: &str| Diagnostic::at(path, source, at.range().start, message);
    if style.contains_key("flex")
        && !n
            .parent_element()
            .is_some_and(|p| p.has_attribute("data-flow"))
    {
        return Err(fail(
            n,
            "flex weights belong on children of a row or column",
        ));
    }
    let Some(direction) = n.attribute("data-flow") else {
        if [
            "display",
            "flex-direction",
            "padding",
            "gap",
            "align-items",
            "justify-content",
        ]
        .iter()
        .any(|p| style.contains_key(*p))
        {
            return Err(fail(
                n,
                "use a flex container in a composed view, or data-flow on a standalone document",
            ));
        }
        return Ok(Vec::new());
    };
    if !matches!(n.tag_name().name(), "main" | "section" | "div")
        || !matches!(direction, "row" | "column")
        || n.has_attribute("data-samples")
    {
        return Err(fail(n, "use a flex row or column on a layout container"));
    }
    let (w, h) = size.0.zip(size.1).ok_or_else(|| {
        fail(
            n,
            "a flex container needs a size from its parent or its style",
        )
    })?;
    let column = direction == "column";
    if matches!(style.get("flex-direction"),Some(Value::Column(css_column)) if *css_column!=column)
    {
        return Err(fail(n, "data-flow must agree with CSS flex-direction"));
    }
    let items_align = align(style);
    let gap = length(style, "gap").unwrap_or(0) as f32;
    let [top, right, bottom, left] = match style.get("padding") {
        Some(Value::Padding(edges)) => *edges,
        _ => [0; 4],
    };
    if top + bottom > h || left + right > w {
        return Err(fail(n, "flow padding exceeds its allocated dimensions"));
    }
    let style = Style {
        display: Display::Flex,
        flex_direction: if column {
            FlexDirection::Column
        } else {
            FlexDirection::Row
        },
        size: Size {
            width: Dimension::from_length(w as f32),
            height: Dimension::from_length(h as f32),
        },
        padding: padding(style),
        gap: Size {
            width: LengthPercentage::from_length(gap),
            height: LengthPercentage::from_length(gap),
        },
        align_items: items_align,
        justify_content: justify(style),
        ..Default::default()
    };
    let mut tree = TaffyTree::<()>::new();
    let native_error = |e: taffy::TaffyError| fail(n, &e.to_string());
    let mut ids = Vec::new();
    for child in n
        .children()
        .filter(Node::is_element)
        .filter(|child| !crate::screen_widgets::overlay(*child))
    {
        let child_style = screen_cascade::style(path, source, rules, child)?;
        let child_style = item(
            child,
            &child_style,
            column,
            items_align == AlignItems::STRETCH,
            font,
        )
        .map_err(|e| fail(child, e))?;
        ids.push(tree.new_leaf(child_style).map_err(native_error)?);
    }
    let root = tree.new_with_children(style, &ids).map_err(native_error)?;
    tree.compute_layout(root, Size::MAX_CONTENT)
        .map_err(native_error)?;
    ids.into_iter()
        .map(|id| {
            let layout = tree.layout(id).map_err(native_error)?;
            Ok(Placement {
                x: layout.location.x as i32,
                y: layout.location.y as i32,
                w: layout.size.width as i32,
                h: layout.size.height as i32,
            })
        })
        .collect()
}
