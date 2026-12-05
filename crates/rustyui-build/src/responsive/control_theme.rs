//! Compile responsive control paint declarations to constants and per-property state choices.
use super::{style, BoxDef};
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
pub(super) struct Stroke {
    pub width: u16,
    pub color: Option<u32>,
}

/// Read a uniform solid stroke with an optional color and whole-pixel width in any order.
pub(super) fn stroke(value: &str) -> Result<Stroke, String> {
    if matches!(value, "0" | "0px" | "none") {
        return Ok(Stroke {
            width: 0,
            color: None,
        });
    }
    let mut width = None;
    let mut color = None;
    let mut solid = false;
    for token in value.split_ascii_whitespace() {
        if token == "solid" && !solid {
            solid = true;
        } else if width.is_none() && (token.ends_with("px") || token == "0") {
            width = Some(
                style::radius(token)
                    .map_err(|_| format!("expected a whole-pixel stroke width in '{value}'"))?,
            );
        } else if color.is_none() {
            color = Some(stroke_color(token)?);
        } else {
            return Err(format!("unsupported solid stroke '{value}'"));
        }
    }
    match (solid, width) {
        (true, Some(width)) => Ok(Stroke {
            width,
            color: color.flatten(),
        }),
        _ => Err(format!("expected a pixel width and solid in '{value}'")),
    }
}
/// Parse a literal RGBA or a color resolved from the control's current foreground.
pub(super) fn stroke_color(value: &str) -> Result<Option<u32>, String> {
    if value.eq_ignore_ascii_case("currentColor") {
        Ok(None)
    } else if value == "transparent" {
        Ok(Some(0))
    } else {
        style::fill(value).map(Some)
    }
}
/// Parse a signed whole-pixel gap between the control border and the outline.
pub(super) fn offset(value: &str) -> Result<i16, String> {
    if value == "0" {
        return Ok(0);
    }
    value
        .strip_suffix("px")
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| format!("expected a signed whole-pixel outline-offset in '{value}'"))
}
/// Resolve a compiled RGBA literal or the control's already cascaded foreground expression.
pub(super) fn rgba(color: Option<u32>, ink: &str) -> String {
    color.map_or_else(
        || format!("(({ink})<<8)|255u32"),
        |c| format!("0x{c:08x}u32"),
    )
}

#[derive(Default)]
pub(super) struct Theme {
    choices: BTreeMap<String, Vec<(&'static str, String)>>,
    pub border: Option<Stroke>,
    pub outline: Option<Stroke>,
    pub offset: i16,
}
impl Theme {
    /// Record equal-specificity selectors in source order independently for each property.
    pub fn add(&mut self, state: &'static str, properties: &style::Css) {
        for (key, value) in properties {
            if key == "background-color" {
                continue;
            }
            let choices = self.choices.entry(key.clone()).or_default();
            choices.retain(|(s, _)| *s != state);
            choices.push((state, value.clone()));
        }
    }
    /// Remove state alternatives superseded by an inline declaration or border shorthand.
    pub fn inline(&mut self, properties: &style::Css) {
        for key in properties.keys() {
            self.choices.remove(key);
            if key == "border" {
                self.choices.remove("border-color");
            }
        }
    }
    /// Resolve the base stroke width, color, and outline offset after static declarations cascade.
    pub fn resolve(&mut self, base: &style::Css) -> Result<(), String> {
        self.border = base.get("border").map(|s| stroke(s)).transpose()?;
        if let (Some(b), Some(c)) = (&mut self.border, base.get("border-color")) {
            b.color = stroke_color(c)?;
        }
        self.outline = base.get("outline").map(|s| stroke(s)).transpose()?;
        self.offset = base
            .get("outline-offset")
            .map(|s| offset(s))
            .transpose()?
            .unwrap_or(0);
        Ok(())
    }
    /// Enumerate the finite authored foregrounds for build-time mixed-color artwork.
    pub fn colors(&self) -> impl Iterator<Item = u32> + '_ {
        self.choices
            .get("color")
            .into_iter()
            .flatten()
            .map(|(_, v)| style::color(v).expect("validated foreground"))
    }
    /// Test whether a state can independently change a property at paint time.
    pub fn changes(&self, key: &str) -> bool {
        self.choices.contains_key(key)
    }
    /// Emit a paint-time choice with later matching selectors winning for this property.
    pub fn expression(
        &self,
        key: &str,
        base: String,
        index: &str,
        selected: &str,
        lower: impl Fn(&str) -> String,
    ) -> String {
        self.choices
            .get(key)
            .into_iter()
            .flatten()
            .fold(base, |rest, (state, value)| {
                let cond = if *state == "selected" {
                    selected.to_owned()
                } else {
                    format!("state.{state}({index})")
                };
                format!("if {cond} {{ {} }} else {{ {rest} }}", lower(value))
            })
    }
}

/// Generate the foreground for a node using its nearest stateful color source and live row ancestry.
pub(super) fn ink(nodes: &[BoxDef], i: usize, mounted: bool) -> String {
    let base = format!("0x{:06x}u32", nodes[i].ink);
    let Some(owner) = nodes[i].ink_owner else {
        return base;
    };
    let mut at = i;
    let mut source = String::from("node");
    while mounted && at != owner {
        source = format!("state.instances()[{source}.parent]");
        at = nodes[at].parent;
    }
    let index = if mounted {
        format!("{source}.button.expect(\"compiled control\")")
    } else {
        nodes[..owner]
            .iter()
            .filter(|n| n.control.is_some())
            .count()
            .to_string()
    };
    let selected = if mounted {
        format!("{source}.selected.unwrap_or(false)")
    } else {
        "false".into()
    };
    nodes[owner]
        .control
        .as_ref()
        .unwrap()
        .theme
        .expression("color", base, &index, &selected, |v| {
            format!("0x{:06x}u32", style::color(v).unwrap())
        })
}
