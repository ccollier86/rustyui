//! Translate supported CSS dimensions, edges and Grid track expressions into typed Rust constructors.
use std::collections::BTreeMap;

/// Accept a finite numeric literal and emit it as an unambiguous Rust f32 constant.
pub(super) fn number(s: &str) -> Result<String, String> {
    Ok(format!("{:?}f32", magnitude(s)?))
}
/// Read a finite nonnegative CSS scalar for build-time arithmetic.
fn magnitude(s: &str) -> Result<f32, String> {
    let n = s
        .parse::<f32>()
        .map_err(|_| format!("invalid CSS number '{s}'"))?;
    if !n.is_finite() || n < 0.0 {
        return Err(format!("expected a finite nonnegative number, got '{s}'"));
    }
    Ok(n)
}
/// Translate CSS pixels, percentages and automatic sizes without retaining the CSS string.
pub(super) fn dim(s: &str, auto: bool) -> Result<String, String> {
    if s == "auto" && auto {
        return Ok("auto()".into());
    }
    if s == "0" {
        return Ok("zero()".into());
    }
    if let Some(n) = s.strip_suffix("px") {
        return Ok(format!("length({})", number(n)?));
    }
    if let Some(n) = s.strip_suffix('%') {
        return Ok(format!("percent({:?}f32)", magnitude(n)? / 100.0));
    }
    Err(format!(
        "expected px{} or % in '{s}'",
        if auto { ", auto" } else { "" }
    ))
}
/// Expand a CSS edge shorthand into top, right, bottom and left values in that order.
pub(super) fn four_edges<T>(parts: &[T]) -> Result<[&T; 4], String> {
    match parts {
        [a] => Ok([a, a, a, a]),
        [a, b] => Ok([a, b, a, b]),
        [a, b, c] => Ok([a, b, c, b]),
        [a, b, c, d] => Ok([a, b, c, d]),
        _ => Err("expected one to four edge values".into()),
    }
}

/// Expand one-to-four CSS spacing values into the four Taffy edge fields.
pub(super) fn edges(s: &str, auto: bool) -> Result<String, String> {
    let parts = s
        .split_ascii_whitespace()
        .map(|v| dim(v, auto))
        .collect::<Result<Vec<_>, _>>()?;
    let [t, r, b, l] = four_edges(&parts)?;
    Ok(format!(
        "Rect {{ top:{t}, right:{r}, bottom:{b}, left:{l} }}"
    ))
}
/// Split CSS tokens at a delimiter outside parentheses, retaining nested track expressions.
fn split(s: &str, separator: char) -> Result<Vec<&str>, String> {
    let mut depth = 0;
    let mut start = 0;
    let mut result = Vec::new();
    for (i, c) in s.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                if depth == 0 {
                    return Err("unbalanced track expression".into());
                }
                depth -= 1;
            }
            _ => {}
        }
        if depth == 0 && (c == separator || separator == ' ' && c.is_ascii_whitespace()) {
            let token = s[start..i].trim();
            if !token.is_empty() {
                result.push(token);
            } else if separator == ',' {
                return Err("empty track argument".into());
            }
            start = i + c.len_utf8();
        }
    }
    if depth != 0 {
        return Err("unbalanced grid track expression".into());
    }
    let tail = s[start..].trim();
    if !tail.is_empty() {
        result.push(tail);
    } else if separator == ',' {
        return Err("empty track argument".into());
    }
    Ok(result)
}
/// Compile a CSS track breadth, allowing fractional units only where the track grammar permits them.
fn breadth(s: &str, fractional: bool) -> Result<String, String> {
    if let Some(v) = s.strip_suffix("fr") {
        if !fractional {
            return Err("a minimum grid breadth cannot be fractional".into());
        }
        return Ok(format!("fr({})", number(v)?));
    }
    match s {
        "min-content" | "max-content" => Err(format!(
            "intrinsic text measurement for {s} tracks is unsupported"
        )),
        _ => dim(s, true),
    }
}
/// Emit a nested track list using the native grid algorithm's repeat and minmax types.
pub(super) fn tracks(s: &str, allow_repeat: bool) -> Result<String, String> {
    let mut result = Vec::new();
    for track in split(s, ' ')? {
        let value = if let Some(args) = track
            .strip_prefix("repeat(")
            .and_then(|s| s.strip_suffix(')'))
        {
            if !allow_repeat {
                return Err("nested repeat is unsupported".into());
            }
            let args = split(args, ',')?;
            let [count, children] = args.as_slice() else {
                return Err("repeat needs a count and tracks".into());
            };
            let count = match *count {
                "auto-fit" | "auto-fill" => format!("{count:?}"),
                s => format!(
                    "{}u16",
                    s.parse::<u16>()
                        .ok()
                        .filter(|n| *n > 0)
                        .ok_or("expected a positive repeat count, auto-fill or auto-fit")?
                ),
            };
            format!("repeat({count}, {})", tracks(children, false)?)
        } else if let Some(args) = track
            .strip_prefix("minmax(")
            .and_then(|s| s.strip_suffix(')'))
        {
            let args = split(args, ',')?;
            let [min, max] = args.as_slice() else {
                return Err("minmax needs two breadths".into());
            };
            format!("minmax({}, {})", breadth(min, false)?, breadth(max, true)?)
        } else {
            breadth(track, true)?
        };
        result.push(value);
    }
    if result.is_empty() {
        return Err("expected at least one grid track".into());
    }
    Ok(format!("vec![{}]", result.join(", ")))
}
/// Construct a pair of dimensions, using CSS auto values for missing axes.
pub(super) fn size(d: &BTreeMap<String, String>, x: &str, y: &str) -> Result<String, String> {
    Ok(format!(
        "Size {{ width:{}, height:{} }}",
        dim(d.get(x).map_or("auto", String::as_str), true)?,
        dim(d.get(y).map_or("auto", String::as_str), true)?
    ))
}
