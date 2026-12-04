//! Prepare monochrome rectangular SVG artwork as integer geometry during the Cargo build.
use roxmltree::Node;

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
