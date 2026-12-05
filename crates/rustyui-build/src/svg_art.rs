//! Validate static icon shapes and presentation before the SVG rasterizer can silently discard unsupported input.
use svgtypes::{Color, PathParser, Transform};

/// Identify the SVG presentation attributes that apply to groups and drawn shapes.
pub(crate) fn presentation(name: &str) -> bool {
    matches!(
        name,
        "fill"
            | "fill-opacity"
            | "fill-rule"
            | "stroke"
            | "stroke-width"
            | "stroke-linecap"
            | "stroke-linejoin"
            | "stroke-miterlimit"
            | "stroke-opacity"
            | "opacity"
            | "transform"
    )
}

/// Accept finite numbers, supported SVG paint and geometry, returning a diagnostic for every other value.
pub(crate) fn attribute(tag: &str, name: &str, v: &str) -> Result<(), String> {
    let number = v.parse::<f32>().ok().filter(|n| n.is_finite());
    let valid = match name {
        "fill" | "stroke" => {
            v == "none" || v.eq_ignore_ascii_case("currentColor") || v.parse::<Color>().is_ok()
        }
        "opacity" | "fill-opacity" | "stroke-opacity" => {
            number.is_some_and(|n| (0.0..=1.0).contains(&n))
        }
        "stroke-width" => number.is_some_and(|n| n >= 0.0),
        "stroke-miterlimit" => number.is_some_and(|n| n >= 1.0),
        "stroke-linecap" => matches!(v, "round" | "butt" | "square"),
        "stroke-linejoin" => matches!(v, "round" | "bevel" | "miter"),
        "fill-rule" => matches!(v, "nonzero" | "evenodd"),
        "transform" => !v.trim().is_empty() && v.parse::<Transform>().is_ok(),
        "d" if tag == "path" => !v.trim().is_empty() && PathParser::from(v).all(|p| p.is_ok()),
        "points" if matches!(tag, "polyline" | "polygon") => {
            let mut coords = svgtypes::NumberListParser::from(v);
            let mut pairs = 0;
            while let Some(Ok(_)) = coords.next() {
                if !matches!(coords.next(), Some(Ok(_))) {
                    return Err(format!("invalid SVG {name}='{v}'"));
                }
                pairs += 1;
            }
            pairs >= 2 && svgtypes::NumberListParser::from(v).all(|x| x.is_ok())
        }
        "x" | "y" if tag == "rect" => number.is_some(),
        "width" | "height" if tag == "rect" => number.is_some_and(|n| n >= 0.0),
        "rx" | "ry" if matches!(tag, "rect" | "ellipse") => number.is_some_and(|n| n >= 0.0),
        "cx" | "cy" if matches!(tag, "circle" | "ellipse") => number.is_some(),
        "r" if tag == "circle" => number.is_some_and(|n| n >= 0.0),
        "x1" | "x2" | "y1" | "y2" if tag == "line" => number.is_some(),
        _ => return Err(format!("unsupported SVG attribute '{name}' on <{tag}>")),
    };
    if valid {
        Ok(())
    } else {
        Err(format!("invalid SVG {name}='{v}' on <{tag}>"))
    }
}
