//! Rasterize validated scalable artwork at authored resolutions and intern its static native texture data.
use super::style::Css;
use resvg::{
    tiny_skia::{Pixmap, Transform},
    usvg,
};
use roxmltree::Node;
use std::{collections::BTreeMap, fmt::Write};

#[derive(Default)]
pub(super) struct Bank {
    entries: BTreeMap<(String, Vec<u16>, bool), usize>,
    definitions: String,
}

/// Resolve a concrete design size; built-in SVG width/height attributes also supply CSS layout defaults.
fn dimension(node: Node<'_, '_>, css: &mut Css, key: &str) -> Result<u16, String> {
    let raw = if let Some(v) = css.get(key) {
        v.strip_suffix("px")
    } else {
        node.attribute(key)
            .map(|v| v.strip_suffix("px").unwrap_or(v))
    };
    let px = raw
        .and_then(|v| v.parse::<u16>().ok())
        .filter(|&v| v > 0)
        .ok_or_else(|| {
            format!("raster icon needs a positive whole-pixel {key} in CSS or on the SVG root")
        })?;
    css.entry(key.into()).or_insert_with(|| format!("{px}px"));
    Ok(px)
}

/// Determine whether every potentially painted shape takes its ink exclusively from currentColor.
fn tintable(root: Node<'_, '_>) -> bool {
    root.descendants()
        .filter(|n| n.is_element() && !matches!(n.tag_name().name(), "g" | "svg"))
        .all(|n| {
            [("fill", "black"), ("stroke", "none")]
                .iter()
                .all(|&(attr, default)| {
                    let paint = n
                        .ancestors()
                        .take_while(|a| Some(*a) != root.parent())
                        .find_map(|a| a.attribute(attr))
                        .unwrap_or(default);
                    paint == "none" || paint.eq_ignore_ascii_case("currentColor")
                })
        })
}

/// Build an isolated SVG viewport from validated XML and CSS-resolved ink.
fn document(node: Node<'_, '_>, size: [u16; 2], ink: u32) -> String {
    let mut xml = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" color=\"#{ink:06x}\" preserveAspectRatio=\"none\"",size[0],size[1]);
    for a in node
        .attributes()
        .filter(|a| a.name() == "viewBox" || crate::svg_art::presentation(a.name()))
    {
        write!(xml, " {}=\"{}\"", a.name(), a.value()).unwrap();
    }
    xml.push('>');
    for child in node.children().filter(Node::is_element) {
        xml.push_str(&node.document().input_text()[child.range()]);
    }
    xml.push_str("</svg>");
    xml
}

/// Return ordered unique device scales; the last scale caps any larger host request.
fn scales(node: Node<'_, '_>) -> Result<Vec<u16>, String> {
    let mut values = node
        .attribute("data-scales")
        .unwrap_or("1 2")
        .split_whitespace()
        .map(|s| {
            s.parse::<u16>()
                .ok()
                .filter(|v| (1..=4).contains(v))
                .ok_or("icon data-scales accepts integers 1 through 4")
        })
        .collect::<Result<Vec<_>, _>>()?;
    values.sort_unstable();
    values.dedup();
    if values.is_empty() {
        return Err("icon data-scales needs at least one scale".into());
    }
    Ok(values)
}

/// Encode pixels into a Rust byte string. Alpha masks carry one byte per texel and fixed art uses straight RGBA.
fn pixels(pixmap: &Pixmap, mask: bool) -> String {
    let mut out = String::from("b\"");
    for p in pixmap.pixels() {
        if mask {
            write!(out, "\\x{:02x}", p.alpha()).unwrap();
        } else {
            let c = p.demultiply();
            write!(
                out,
                "\\x{:02x}\\x{:02x}\\x{:02x}\\x{:02x}",
                c.red(),
                c.green(),
                c.blue(),
                c.alpha()
            )
            .unwrap();
        }
    }
    out.push('"');
    out
}

impl Bank {
    /// Resolve the SVG viewBox, bake each density once and return a table index and its fit mode.
    pub fn prepare(
        &mut self,
        node: Node<'_, '_>,
        css: &mut Css,
        ink: u32,
    ) -> Result<(usize, Option<f64>), String> {
        let w = dimension(node, css, "width")?;
        let h = dimension(node, css, "height")?;
        let vb = node
            .attribute("viewBox")
            .ok_or("raster icon requires a viewBox")?
            .parse::<svgtypes::ViewBox>()
            .map_err(|_| "invalid SVG viewBox")?;
        let contain = match node
            .attribute("preserveAspectRatio")
            .unwrap_or("xMidYMid meet")
        {
            "xMidYMid" | "xMidYMid meet" => true,
            "none" => false,
            _ => return Err("icon preserveAspectRatio supports xMidYMid meet or none".into()),
        };
        let aspect = contain.then_some(vb.w / vb.h);
        let size = if contain {
            let ratio = (f64::from(w) / vb.w).min(f64::from(h) / vb.h);
            [
                (vb.w * ratio).round().max(1.0) as u16,
                (vb.h * ratio).round().max(1.0) as u16,
            ]
        } else {
            [w, h]
        };
        let mask = tintable(node);
        let themed = node.descendants().any(|n| {
            n.attributes().any(|a| {
                matches!(a.name(), "fill" | "stroke")
                    && a.value().eq_ignore_ascii_case("currentColor")
            })
        });
        let key = (
            document(node, size, if themed && !mask { ink } else { 0xffffff }),
            scales(node)?,
            mask,
        );
        if let Some(&index) = self.entries.get(&key) {
            return Ok((index, aspect));
        }
        let tree = usvg::Tree::from_str(&key.0, &usvg::Options::default())
            .map_err(|e| format!("invalid SVG: {e}"))?;
        let index = self.entries.len();
        writeln!(
            self.definitions,
            "static SVG_ICON_{index}: &[rustyui_canvas::IconRaster]=&["
        )
        .unwrap();
        for &scale in &key.1 {
            let width = u32::from(size[0]) * u32::from(scale);
            let height = u32::from(size[1]) * u32::from(scale);
            if width > 512 || height > 512 {
                return Err(
                    "icon exceeds 512 physical pixels per edge at an authored scale".into(),
                );
            }
            let mut pixmap = Pixmap::new(width, height).ok_or("invalid icon bitmap size")?;
            resvg::render(
                &tree,
                Transform::from_scale(scale.into(), scale.into()),
                &mut pixmap.as_mut(),
            );
            let kind = if mask { "Alpha" } else { "Rgba" };
            writeln!(self.definitions,"rustyui_canvas::IconRaster{{width:{width},height:{height},pixels:rustyui_canvas::IconPixels::{kind}({})}},",pixels(&pixmap,mask)).unwrap();
        }
        self.definitions.push_str("];\n");
        self.entries.insert(key, index);
        Ok((index, aspect))
    }
    /// Append static texture tables to the generated module once per unique reachable icon.
    pub fn emit(self, out: &mut String) {
        out.push_str(&self.definitions);
    }
}
