//! Prepare monochrome rectangular SVG artwork as integer geometry during the Cargo build.
use super::{raster::Bank, style::Css};
use roxmltree::Node;

pub(super) enum Artwork {
    Rects(Icon),
    Bitmap {
        index: usize,
        aspect: Option<f64>,
        variants: std::collections::BTreeMap<u32, usize>,
    },
}

/// Keep the original rect-only lowering when every presentation attribute fits that fast path.
pub(super) fn prepare(
    n: Node<'_, '_>,
    css: &mut Css,
    bank: &mut Bank,
    ink: u32,
    colors: impl Iterator<Item = u32>,
) -> Result<Artwork, String> {
    let legacy = n.attributes().all(|a| {
        (!crate::svg_art::presentation(a.name()) || a.name() == "fill")
            && !matches!(a.name(), "width" | "height" | "data-scales")
    });
    if legacy {
        if let Ok(icon) = read(n) {
            return Ok(Artwork::Rects(icon));
        }
    }
    let (index, aspect) = bank.prepare(n, css, ink)?;
    let mut variants = std::collections::BTreeMap::new();
    for color in colors.filter(|c| *c != ink) {
        let (variant, _) = bank.prepare(n, css, color)?;
        if variant != index {
            variants.insert(color, variant);
        }
    }
    Ok(Artwork::Bitmap {
        index,
        aspect,
        variants,
    })
}

pub(super) struct Icon {
    pub width: u16,
    pub height: u16,
    pub rects: Vec<[u16; 4]>,
}

/// Validate the supported SVG subset, including bounds and the same stretch and tint rules as the browser.
pub(super) fn read(node: Node<'_, '_>) -> Result<Icon, &'static str> {
    let size = node
        .attribute("viewBox")
        .unwrap_or("")
        .split_ascii_whitespace()
        .map(str::parse::<u16>)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| "invalid SVG viewBox")?;
    let [0, 0, w, h] = size.as_slice() else {
        return Err("use viewBox='0 0 WIDTH HEIGHT'");
    };
    if *w == 0
        || *h == 0
        || node.attribute("preserveAspectRatio") != Some("none")
        || node.attribute("fill") != Some("currentColor")
    {
        return Err(
            "icons require positive dimensions, preserveAspectRatio=none and fill=currentColor",
        );
    }
    let mut rects = Vec::new();
    for child in node
        .children()
        .filter(|c| c.is_element() || c.is_text() && !c.text().unwrap_or("").trim().is_empty())
    {
        if !child.has_tag_name("rect")
            || child
                .children()
                .any(|c| c.is_element() || c.is_text() && !c.text().unwrap_or("").trim().is_empty())
            || child
                .attributes()
                .any(|a| !matches!(a.name(), "x" | "y" | "width" | "height"))
        {
            return Err("supported icon artwork consists of monochrome SVG rect elements");
        }
        let mut r = [0; 4];
        for (i, k) in ["x", "y", "width", "height"].iter().enumerate() {
            r[i] = child
                .attribute(*k)
                .unwrap_or("0")
                .parse::<u16>()
                .map_err(|_| "icon coordinates must be unsigned integers")?;
        }
        if r[2] == 0
            || r[3] == 0
            || u32::from(r[0]) + u32::from(r[2]) > u32::from(*w)
            || u32::from(r[1]) + u32::from(r[3]) > u32::from(*h)
        {
            return Err("icon rectangle exceeds viewBox or has zero area");
        }
        rects.push(r);
    }
    if rects.is_empty() {
        return Err("an icon requires at least one rectangle");
    }
    Ok(Icon {
        width: *w,
        height: *h,
        rects,
    })
}
