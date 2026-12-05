//! Validate authored host media slots and emit the corresponding texture request.
use super::style::Css;
use roxmltree::Node;
use std::fmt::Write;

pub(super) struct Media {
    pub source: String,
    pub(super) alt: String,
    kind: &'static str,
    pub(super) fit: &'static str,
}
impl Media {
    /// Read a responsive image or named live surface and validate its fitting declarations.
    pub fn read(node: Node<'_, '_>, css: &Css) -> Result<Option<Self>, String> {
        let (kind, source, default_fit) = match node.tag_name().name() {
            "img" => {
                if node
                    .children()
                    .any(|c| c.is_element() || c.text().is_some_and(|t| !t.trim().is_empty()))
                {
                    return Err("img must be empty".into());
                }
                if !node.has_attribute("alt") {
                    return Err(
                        "img requires alt (use an empty string for decorative artwork)".into(),
                    );
                }
                if !node.has_attribute("data-rui-src") && !node.has_attribute("src") {
                    return Err("img requires src".into());
                }
                ("Image", node.attribute("src").unwrap_or(""), "fill")
            }
            "surface" => (
                "Surface",
                node.attribute("id")
                    .ok_or("surface requires an id for the host player")?,
                "contain",
            ),
            _ if css.contains_key("object-fit") => {
                return Err("object-fit requires img or surface".into())
            }
            _ => return Ok(None),
        };
        let fit = match css.get("object-fit").map_or(default_fit, String::as_str) {
            "cover" => "Cover",
            "contain" => "Contain",
            "fill" => "Fill",
            _ => return Err("unsupported object-fit".into()),
        };
        Ok(Some(Self {
            source: source.into(),
            kind,
            alt: node.attribute("alt").unwrap_or("").into(),
            fit,
        }))
    }
    /// Emit the slot only when its destination is visible and preserve the uncropped box for fitting.
    pub fn paint(&self, out: &mut String, node: &str, value: &str, radius: u16) {
        writeln!(out,"        if let Some(clip)=state.visible_bounds({node}) {{p.media(rustyui_canvas::MediaSlot{{source:{value},alt:{:?},kind:rustyui_canvas::MediaKind::{},fit:rustyui_canvas::ObjectFit::{},bounds:[x,y,w,h],clip,radius:{radius}}})?;}}",self.alt,self.kind,self.fit).unwrap();
    }
}
