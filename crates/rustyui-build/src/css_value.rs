//! Define and validate numeric and color constants accepted by the proof target.
#[derive(Clone, Copy)]
pub(crate) enum Value {
    Pixels(u16),
    Color([u8; 3]),
}

pub(crate) type Style = std::collections::BTreeMap<String, Value>;

/// Validate property-specific ranges and color syntax while the CSS source is available.
pub(crate) fn parse_value(key: &str, text: &str) -> Result<Value, String> {
    let max = match key {
        "width" | "height" | "gap" => 4096,
        "font-size" => 512,
        "border-radius" => 255,
        "padding" => 127,
        "background-color" | "color" | "accent-color" => {
            let hex = text
                .strip_prefix('#')
                .filter(|s| s.len() == 6 && s.bytes().all(|b| b.is_ascii_hexdigit()))
                .ok_or_else(|| format!("'{key}' requires #rrggbb"))?;
            let packed =
                u32::from_str_radix(hex, 16).map_err(|_| format!("invalid color '{text}'"))?;
            return Ok(Value::Color([
                (packed >> 16) as u8,
                (packed >> 8) as u8,
                packed as u8,
            ]));
        }
        _ => return Err(format!("unsupported CSS property '{key}'")),
    };
    let magnitude = if text == "0" {
        "0"
    } else {
        text.strip_suffix("px").unwrap_or("")
    };
    let n = magnitude
        .parse::<u16>()
        .ok()
        .filter(|n| *n <= max && magnitude.bytes().all(|b| b.is_ascii_digit()))
        .ok_or_else(|| format!("'{key}' requires integer pixels from 0 to {max}"))?;
    if key == "font-size" && n == 0 {
        return Err("'font-size' must be positive".into());
    }
    Ok(Value::Pixels(n))
}
