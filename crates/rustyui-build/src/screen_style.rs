//! Resolve the CSS subset for fixed-coordinate screens into native geometry and type.
use std::collections::BTreeMap;

pub(crate) type Declarations = BTreeMap<String, Value>;

#[derive(Clone, Copy)]
pub(crate) enum Value {
    Length(i32),
    Rgb(u32),
    Bold(bool),
    Mono(bool),
    Keyword,
    Alignment(Alignment),
    Padding([i32; 4]),
    Grow(u16),
    Flow,
    Column(bool),
}

/// CSS alignment values supported for fixed-size flex items.
#[derive(Clone, Copy, Default, PartialEq)]
pub(crate) enum Alignment {
    #[default]
    Start,
    Center,
    End,
    Between,
    Stretch,
}

/// Parse the value at a supported property with a bounded magnitude in logical units.
pub(crate) fn value(name: &str, text: &str) -> Result<Value, String> {
    match name {
        "display" if text == "flex" => Ok(Value::Flow),
        "flex-direction" if matches!(text, "row" | "column") => Ok(Value::Column(text == "column")),
        "flex" if text == "none" => Ok(Value::Grow(0)),
        "flex" => text
            .parse::<u16>()
            .ok()
            .filter(|n| *n > 0)
            .map(Value::Grow)
            .ok_or("flex requires none or a positive whole-number weight".into()),
        "padding" => {
            let mut lengths = Vec::new();
            for part in text.split_ascii_whitespace() {
                if let Value::Length(v) = value("gap", part)? {
                    lengths.push(v);
                }
            }
            let edges = match lengths.as_slice() {
                [a] => [*a; 4],
                [a, b] => [*a, *b, *a, *b],
                [a, b, c] => [*a, *b, *c, *b],
                [a, b, c, d] => [*a, *b, *c, *d],
                _ => return Err("padding requires one to four design lengths".into()),
            };
            Ok(Value::Padding(edges))
        }
        "overflow" if text == "hidden" => Ok(Value::Keyword),
        "text-overflow" if text == "ellipsis" => Ok(Value::Keyword),
        "align-items" | "justify-content" => match text {
            "start" | "flex-start" => Ok(Value::Alignment(Alignment::Start)),
            "center" => Ok(Value::Alignment(Alignment::Center)),
            "end" | "flex-end" => Ok(Value::Alignment(Alignment::End)),
            "stretch" if name == "align-items" => Ok(Value::Alignment(Alignment::Stretch)),
            "space-between" if name == "justify-content" => {
                Ok(Value::Alignment(Alignment::Between))
            }
            _ => Err(format!("unsupported {name} alignment '{text}'")),
        },
        "left" | "top" | "width" | "height" | "font-size" | "gap" => {
            let digits = text
                .strip_suffix("rem")
                .or_else(|| (text == "0").then_some("0"));
            let n = digits
                .and_then(|s| s.parse::<i32>().ok())
                .filter(|n| {
                    (-32767..=32767).contains(n)
                        && (*n >= 0 || matches!(name, "left" | "top"))
                        && (*n > 0 || name != "font-size")
                })
                .ok_or_else(|| format!("'{name}' requires integer design units (rem)"))?;
            Ok(Value::Length(n))
        }
        "color" | "background-color" => {
            let rgb = text
                .strip_prefix('#')
                .filter(|s| s.len() == 6 && s.bytes().all(|c| c.is_ascii_hexdigit()))
                .and_then(|s| u32::from_str_radix(s, 16).ok())
                .ok_or_else(|| format!("'{name}' requires #rrggbb"))?;
            Ok(Value::Rgb(rgb))
        }
        "font-family" => match text {
            "monospace" | r#"Menlo, "DejaVu Sans Mono", monospace"# => Ok(Value::Mono(true)),
            "sans-serif" => Ok(Value::Mono(false)),
            _ => Err("supported font families are sans-serif and monospace".into()),
        },
        "font-weight" => match text {
            "400" => Ok(Value::Bold(false)),
            "700" => Ok(Value::Bold(true)),
            _ => Err("supported font weights are 400 and 700".into()),
        },
        _ => Err(format!("unsupported screen CSS property '{name}'")),
    }
}

/// Read a geometry or font-size constant.
pub(crate) fn length(s: &Declarations, key: &str) -> Option<i32> {
    match s.get(key)? {
        Value::Length(v) => Some(*v),
        _ => None,
    }
}

/// Read an opaque color constant.
pub(crate) fn rgb(s: &Declarations, key: &str) -> Option<u32> {
    match s.get(key)? {
        Value::Rgb(v) => Some(*v),
        _ => None,
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Typography {
    pub mono: bool,
    pub bold: bool,
    pub color: u32,
    pub size: i32,
}

impl Typography {
    /// Resolve inherited family, color and size plus the viewport stylesheet's regular weight reset.
    pub fn resolve(self, style: &Declarations) -> Self {
        Self {
            mono: match style.get("font-family") {
                Some(Value::Mono(v)) => *v,
                _ => self.mono,
            },
            bold: matches!(style.get("font-weight"), Some(Value::Bold(true))),
            color: rgb(style, "color").unwrap_or(self.color),
            size: length(style, "font-size").unwrap_or(self.size),
        }
    }

    /// Select the compile-time native font face for this text.
    pub fn face(self) -> &'static str {
        match (self.mono, self.bold) {
            (true, true) => "MonoBold",
            (true, false) => "Mono",
            (false, true) => "Bold",
            (false, false) => "Sans",
        }
    }
}
