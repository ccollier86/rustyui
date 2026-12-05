//! Compile authored Grid and Flexbox rules to native Taffy style construction for resizable pages.
use super::values::{dim, edges, number, size, tracks};
use std::collections::BTreeMap;
pub(super) type Css = BTreeMap<String, String>;

/// Validate a CSS property and return the native style field assignment where it affects layout.
fn field(key: &str, v: &str) -> Result<Option<String>, String> {
    let assignment = match key {
        "position" if v == "sticky" => "position: Position::Sticky".into(),
        "top" if v == "0" || v.ends_with("px") => format!(
            "inset: Rect {{ top:{}, left:auto(),right:auto(),bottom:auto() }}",
            dim(v, false)?
        ),
        "overflow-x" | "overflow-y" if matches!(v, "auto" | "scroll" | "hidden") => {
            return Ok(None)
        }
        "display" => format!(
            "display: Display::{}",
            match v {
                "grid" => "Grid",
                "flex" => "Flex",
                "block" => "Block",
                "none" => "None",
                _ => return Err(format!("unsupported display '{v}'")),
            }
        ),
        "flex-direction" => format!(
            "flex_direction: FlexDirection::{}",
            match v {
                "row" => "Row",
                "column" => "Column",
                "row-reverse" => "RowReverse",
                "column-reverse" => "ColumnReverse",
                _ => return Err(format!("unsupported flex-direction '{v}'")),
            }
        ),
        "flex-wrap" => format!(
            "flex_wrap: FlexWrap::{}",
            match v {
                "wrap" => "Wrap",
                "nowrap" => "NoWrap",
                "wrap-reverse" => "WrapReverse",
                _ => return Err(format!("unsupported flex-wrap '{v}'")),
            }
        ),
        "align-items" | "justify-content" => {
            let keyword = match v {
                "start" => "START",
                "end" => "END",
                "flex-start" => "FLEX_START",
                "flex-end" => "FLEX_END",
                "center" => "CENTER",
                "stretch" => "STRETCH",
                "space-between" if key == "justify-content" => "SPACE_BETWEEN",
                "space-around" if key == "justify-content" => "SPACE_AROUND",
                "space-evenly" if key == "justify-content" => "SPACE_EVENLY",
                _ => return Err(format!("unsupported {key}: {v}")),
            };
            let (field, ty) = if key == "align-items" {
                ("align_items", "AlignItems")
            } else {
                ("justify_content", "JustifyContent")
            };
            format!("{field}: {ty}::{keyword}")
        }
        "gap" => {
            let parts: Vec<_> = v.split_ascii_whitespace().collect();
            let (row, col) = match parts.as_slice() {
                [a] => (a, a),
                [a, b] => (a, b),
                _ => return Err("gap requires one or two lengths".into()),
            };
            format!(
                "gap: Size {{width:{}, height:{}}}",
                dim(col, false)?,
                dim(row, false)?
            )
        }
        "padding" | "margin" => format!("{key}: {}", edges(v, key == "margin")?),
        "grid-template-columns" | "grid-template-rows" => {
            format!("{}: {}", key.replace('-', "_"), tracks(v, true)?)
        }
        "grid-auto-rows" | "grid-auto-columns" => {
            format!("{}: {}", key.replace('-', "_"), tracks(v, false)?)
        }
        "flex-grow" | "flex-shrink" => format!("{}: {}", key.replace('-', "_"), number(v)?),
        "flex-basis" => format!("flex_basis: {}", dim(v, true)?),
        "flex" => format!(
            "flex_grow: {}, flex_shrink: 1.0, flex_basis: percent(0.0)",
            number(v)?
        ),
        "width" if v == "fit-content" => return Ok(None),
        "width" | "height" | "min-width" | "min-height" | "max-width" | "max-height" => {
            dim(v, true)?;
            return Ok(None);
        }
        "background-color" => {
            fill(v)?;
            return Ok(None);
        }
        "border" => {
            let stroke = super::control_theme::stroke(v)?;
            format!("border: {}", edges(&format!("{}px", stroke.width), false)?)
        }
        "outline" => {
            super::control_theme::stroke(v)?;
            return Ok(None);
        }
        "border-color" => {
            super::control_theme::stroke_color(v)?;
            return Ok(None);
        }
        "outline-offset" => {
            super::control_theme::offset(v)?;
            return Ok(None);
        }
        "border-radius" => {
            radius(v)?;
            return Ok(None);
        }
        "color" => {
            color(v)?;
            return Ok(None);
        }
        "object-fit" if matches!(v, "cover" | "contain" | "fill") => return Ok(None),
        "line-clamp" | "-webkit-line-clamp" => {
            line_count(v)?;
            return Ok(None);
        }
        "font-size" => {
            font_size(v)?;
            return Ok(None);
        }
        "font-weight" if matches!(v, "400" | "700") => return Ok(None),
        _ => return Err(format!("unsupported responsive CSS '{key}: {v}'")),
    };
    Ok(Some(assignment))
}
/// Parse a solid CSS background into RGBA bytes in CSS order.
pub(super) fn fill(v: &str) -> Result<u32, String> {
    if let Some(raw) = v
        .strip_prefix('#')
        .filter(|s| s.len() == 8 && s.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        return u32::from_str_radix(raw, 16).map_err(|e| e.to_string());
    }
    color(v).map(|rgb| rgb << 8 | 255)
}
/// Parse a uniform whole-pixel radius for a painted background.
pub(super) fn radius(v: &str) -> Result<u16, String> {
    if v == "0" {
        return Ok(0);
    }
    v.strip_suffix("px")
        .and_then(|v| v.parse().ok())
        .ok_or_else(|| format!("expected a nonnegative pixel border-radius for '{v}'"))
}
/// Convert a complete opaque authored sRGB color to the native paint word.
pub(super) fn color(v: &str) -> Result<u32, String> {
    v.strip_prefix('#')
        .filter(|s| s.len() == 6)
        .and_then(|s| u32::from_str_radix(s, 16).ok())
        .ok_or_else(|| format!("expected an opaque #rrggbb color for '{v}'"))
}
/// Validate the positive number of visible lines of a bounded text slot.
pub(super) fn line_count(v: &str) -> Result<u16, String> {
    v.parse::<u16>()
        .ok()
        .filter(|n| *n > 0)
        .ok_or_else(|| format!("expected a positive whole line count for '{v}'"))
}
/// Convert a single-line native font size to CSS pixels.
pub(super) fn font_size(v: &str) -> Result<u16, String> {
    v.strip_suffix("px")
        .and_then(|s| s.parse().ok())
        .filter(|n| *n > 0)
        .ok_or_else(|| format!("expected a positive whole pixel font-size for '{v}'"))
}
/// Validate a property when its source declaration is parsed, including declarations on unused classes.
pub(crate) fn property(k: &str, v: &str) -> Result<String, String> {
    field(k, v)?;
    Ok(v.into())
}
/// Emit a statically typed style expression with CSS block display as its initial mode.
pub(super) fn native(d: &Css) -> Result<String, String> {
    if d.contains_key("top") != d.contains_key("position") {
        return Err("top-sticky layout requires both position:sticky and a pixel top inset".into());
    }
    let mut fields = vec![format!("size: {}", size(d, "width", "height")?)];
    let minimum = |axis: &str| dim(d.get(axis).map_or("0", String::as_str), true);
    fields.push(format!(
        "min_size: Size {{ width:{}, height:{} }}",
        minimum("min-width")?,
        minimum("min-height")?
    ));
    if d.contains_key("max-width") || d.contains_key("max-height") {
        fields.push(format!("max_size: {}", size(d, "max-width", "max-height")?));
    }
    if d.contains_key("overflow-x") || d.contains_key("overflow-y") {
        let axis = |name: &str| {
            if d.get(name)
                .is_some_and(|v| matches!(v.as_str(), "auto" | "scroll"))
            {
                "Scroll"
            } else {
                "Hidden"
            }
        };
        fields.push(format!(
            "overflow: Point {{x:Overflow::{},y:Overflow::{}}}",
            axis("overflow-x"),
            axis("overflow-y")
        ));
    }
    if !d.contains_key("display") {
        fields.push("display: Display::Block".into());
    }
    if d.contains_key("flex")
        && ["flex-grow", "flex-shrink", "flex-basis"]
            .iter()
            .any(|k| d.contains_key(*k))
    {
        return Err("choose flex or its longhands within the same responsive item".into());
    }
    for (k, v) in d {
        if let Some(s) = field(k, v)? {
            fields.push(s);
        }
    }
    Ok(format!(
        "Style {{\n            {},\n            ..Default::default()\n        }}",
        fields.join(",\n            ")
    ))
}
