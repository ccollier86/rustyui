//! Compile a responsive component tree into typed native constraints, paint operations and actions.
mod conditions;
mod control_theme;
mod emit;
mod forms;
mod hierarchy;
mod icon;
mod layers;
mod media;
mod model_fields;
mod outline;
mod paint;
mod raster;
mod row_actions;
mod row_api;
mod rows;
pub(crate) mod style;
mod surface_regions;
mod text_layout;
mod values;
mod virtual_rows;
use crate::{binding, stylesheet, Diagnostic};
use roxmltree::Node;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

pub(crate) const SHELL:&str="main [hidden] { display:none!important } html,body,main { width:100%; height:100%; margin:0 } html,body { overflow:hidden } main,main * { box-sizing:border-box; min-width:0; min-height:0; margin:0; padding:0; border:0; font-family:Arial,sans-serif; line-height:1; font-weight:inherit; font-size:inherit; color:inherit } main { font-size:16px;font-weight:400;color:#000000 } main button { appearance:none; cursor:pointer; text-align:left; background:transparent; outline:0 } main p,main h1,main h2,main span,main button { white-space:nowrap; overflow:hidden; text-overflow:ellipsis }";

struct BoxDef {
    input: Option<forms::Field>,
    model: model_fields::Bindings,
    media: Option<media::Media>,
    lines: Option<u16>,
    measures_text: bool,
    intrinsic_button: bool,
    horizontal_flex: bool,
    clip_children: bool,
    visible: Option<conditions::Flag>,
    disabled: Option<conditions::Flag>,
    icon: Option<icon::Artwork>,
    offset: usize,
    parent: usize,
    style: String,
    name: Option<String>,
    background: Option<u32>,
    radius: u16,
    label: String,
    field: Option<String>,
    size: u16,
    ink: u32,
    ink_owner: Option<usize>,
    bold: bool,
    control: Option<Control>,
    group: Option<usize>,
}
impl BoxDef {
    /// Return the fallback for a bound text run or the host resource key of a media slot.
    fn fallback(&self) -> &str {
        self.media
            .as_ref()
            .map_or(self.label.as_str(), |m| &m.source)
    }
}
struct Control {
    fallback: bool,
    name: crate::accessibility::Name,
    toggle: Option<conditions::Flag>,
    action: String,
    theme: control_theme::Theme,
    backgrounds: Vec<(&'static str, u32)>,
}
/// Lower one expanded responsive preview. The browser and native app consume the same resolved component CSS.
pub(super) fn compile(
    path: &Path,
    source: &str,
    title: &str,
    size: (i32, i32),
) -> Result<String, Diagnostic> {
    let xml = source.replacen("<!DOCTYPE html>", "               ", 1);
    let doc = roxmltree::Document::parse(&xml).map_err(|e| {
        Diagnostic::new(
            path,
            e.pos().row as usize,
            e.pos().col as usize,
            e.to_string(),
        )
    })?;
    let root = doc
        .descendants()
        .find(|n| n.has_tag_name("main"))
        .expect("expanded page has main");
    let err = |n: Node<'_, '_>, e: String| Diagnostic::at(path, source, n.range().start, e);
    let sheet = doc
        .descendants()
        .find(|n| n.has_attribute("data-ui"))
        .expect("expanded page has CSS");
    let css = sheet.text().unwrap_or("");
    let offset = sheet.first_child().map_or(0, |n| n.range().start);
    let rules = stylesheet::parse_rules(
        path,
        source,
        offset,
        css,
        style::property,
        stylesheet::CONTROL_PAINT,
    )?;
    let mut virtual_height = None;
    let mut prefix_height = 0i32;
    let virtualized = root.children().any(|c| c.has_attribute("virtual"));
    let mut root_css = style::Css::new();
    let mut boxes = Vec::<BoxDef>::new();
    let mut rasters = raster::Bank::default();
    let mut indices = BTreeMap::new();
    let mut names = BTreeSet::new();
    let mut groups = Vec::<rows::Group>::new();
    for n in root.descendants().filter(Node::is_element) {
        if n.ancestors().skip(1).any(|n| n.has_tag_name("svg")) {
            continue;
        }
        let tag = n.tag_name().name();
        if !matches!(
            tag,
            "main"
                | "svg"
                | "img"
                | "surface"
                | "section"
                | "header"
                | "footer"
                | "article"
                | "aside"
                | "div"
                | "h1"
                | "h2"
                | "p"
                | "span"
                | "button"
                | "input"
        ) {
            return Err(err(n, format!("unsupported responsive element <{tag}>")));
        }
        for a in n.attributes() {
            if !(matches!(
                a.name(),
                "class"
                    | "style"
                    | "id"
                    | "aria-label"
                    | "data-text"
                    | "each"
                    | "key"
                    | "virtual"
                    | "data-rui-if"
                    | "data-if"
                    | "hidden"
                    | "data-fill"
            ) || tag == "input"
                && matches!(
                    a.name(),
                    "type"
                        | "data-value"
                        | "value"
                        | "min"
                        | "max"
                        | "step"
                        | "placeholder"
                        | "data-action"
                        | "data-disabled"
                        | "disabled"
                        | "data-rui-disabled"
                )
                || tag == "img" && matches!(a.name(), "src" | "alt" | "data-rui-src")
                || tag == "surface" && a.name() == "alt"
                || tag == "svg"
                    && (matches!(
                        a.name(),
                        "viewBox" | "width" | "height" | "data-scales" | "preserveAspectRatio"
                    ) || crate::svg_art::presentation(a.name()))
                || tag == "button"
                    && matches!(
                        a.name(),
                        "aria-selected"
                            | "data-focus-fallback"
                            | "data-region"
                            | "disabled"
                            | "data-disabled"
                            | "type"
                            | "data-action"
                            | "data-rui-toggle"
                            | "data-rui-disabled"
                    ))
            {
                return Err(err(
                    n,
                    format!("unsupported responsive attribute '{}'", a.name()),
                ));
            }
        }
        if n.ancestors().skip(1).any(|p| p.has_tag_name("button"))
            && matches!(tag, "button" | "input")
        {
            return Err(err(n, "buttons cannot nest".into()));
        }
        let mut d = style::Css::new();
        let classes: Vec<_> = n
            .attribute("class")
            .unwrap_or("")
            .split_ascii_whitespace()
            .collect();
        for class in &classes {
            if !rules
                .iter()
                .any(|r| r.class.split(':').next() == Some(*class))
            {
                return Err(err(n, format!("undefined responsive class '{class}'")));
            }
        }
        let mut backgrounds = Vec::new();
        let mut theme = control_theme::Theme::default();
        for r in &rules {
            let (name, pseudo) = r.class.split_once(':').unwrap_or((&r.class, ""));
            if !classes.contains(&name) {
                continue;
            }
            if pseudo.is_empty() {
                if r.properties.contains_key("border") {
                    d.remove("border-color");
                }
                d.extend(r.properties.clone());
                continue;
            }
            if !matches!(tag, "button" | "input") {
                return Err(err(n, "interactive state CSS requires a button".into()));
            }
            let color = r
                .properties
                .get("background-color")
                .map(|s| style::fill(s))
                .transpose()
                .map_err(|e| err(n, e))?;
            let predicate = match pseudo {
                "hover" => "hovered",
                "disabled" => "disabled",
                "selected" => "selected",
                "active" => "active",
                "focus-visible" => "focus_visible",
                _ => return Err(err(n, format!("unsupported responsive state :{pseudo}"))),
            };
            theme.add(predicate, &r.properties);
            if let Some(color) = color {
                backgrounds.retain(|&(state, _)| state != predicate);
                backgrounds.push((predicate, color));
            }
        }
        if let Some(inline) = n.attribute("style") {
            let props = stylesheet::declarations(path, inline, 0, inline, style::property)
                .map_err(|e| err(n, e.message().into()))?;
            if props.contains_key("background-color") {
                backgrounds.clear();
            }
            theme.inline(&props);
            if props.contains_key("border") {
                d.remove("border-color");
            }
            d.extend(props);
        }
        if tag != "button"
            && ["border", "border-color", "outline", "outline-offset"]
                .iter()
                .any(|key| d.contains_key(*key) || theme.changes(key))
        {
            return Err(err(
                n,
                "responsive borders and outlines require a button".into(),
            ));
        }
        theme.resolve(&d).map_err(|e| err(n, e))?;
        if n == root && d.contains_key("position") {
            return Err(err(
                n,
                "use sticky positioning on a child inside a scroll container".into(),
            ));
        }
        if n == root {
            root_css = d.clone();
        }
        if n.has_attribute("virtual") {
            virtual_height =
                Some(virtual_rows::validate(n, root, &root_css, &d).map_err(|s| err(n, s.into()))?);
        }
        if virtualized && n.parent_element() == Some(root) && !n.has_attribute("virtual") {
            prefix_height = prefix_height
                .checked_add(i32::from(
                    virtual_rows::stride(n, &d).map_err(|s| err(n, s.into()))?,
                ))
                .ok_or_else(|| err(n, "virtual header exceeds the supported extent".into()))?;
        }
        surface_regions::validate(n, &d).map_err(|e| err(n, e))?;
        let parent = n
            .parent_element()
            .and_then(|p| indices.get(&p.range().start).copied())
            .unwrap_or(0);
        let inherited = boxes.get(parent);
        let inherited_group = inherited.and_then(|p| p.group);
        let group = if let Some(each) = n.attribute("each") {
            let decl = crate::each::Each::parse(each, n.attribute("key").unwrap_or(""))
                .map_err(|e| err(n, e))?;
            let (name, member) = hierarchy::name(&decl, inherited_group.map(|g| &groups[g]))
                .map_err(|e| err(n, e))?;
            let index = groups.len();
            groups.push(rows::Group {
                parent: inherited_group,
                name,
                member,
                decl,
                start: boxes.len(),
                end: boxes.len() + 1,
            });
            Some(index)
        } else {
            inherited_group
        };
        let mut ancestor = group;
        while let Some(index) = ancestor {
            groups[index].end = boxes.len() + 1;
            ancestor = groups[index].parent;
        }
        let size = d
            .get("font-size")
            .map(|s| style::font_size(s))
            .transpose()
            .map_err(|e| err(n, e))?
            .unwrap_or_else(|| inherited.map_or(16, |b| b.size));
        let ink = d
            .get("color")
            .map(|s| style::color(s))
            .transpose()
            .map_err(|e| err(n, e))?
            .unwrap_or_else(|| inherited.map_or(0, |b| b.ink));
        let ink_owner = if theme.changes("color") {
            Some(boxes.len())
        } else if d.contains_key("color") {
            None
        } else {
            inherited.and_then(|p| p.ink_owner)
        };
        let bold = d
            .get("font-weight")
            .map_or_else(|| inherited.is_some_and(|b| b.bold), |s| s == "700");
        let label = n
            .children()
            .filter(|n| n.is_text())
            .filter_map(|n| n.text())
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let media = media::Media::read(n, &d).map_err(|e| err(n, e))?;
        if media.is_some() && (n.has_attribute("data-text") || !label.is_empty()) {
            return Err(err(n, "use a child element for a media caption".into()));
        }
        let lines = d
            .get("-webkit-line-clamp")
            .map(|v| style::line_count(v))
            .transpose()
            .map_err(|e| err(n, e))?;
        let field = n
            .attribute("data-text")
            .or_else(|| n.attribute("data-rui-src"))
            .map(|raw| hierarchy::field(group, &groups, raw))
            .transpose()
            .map_err(|e| err(n, e))?;
        if (!label.is_empty() || field.is_some()) && n.children().any(|c| c.is_element()) {
            return Err(err(n, "put responsive text in a leaf element".into()));
        }
        if lines.is_some() && (media.is_some() || label.is_empty() && field.is_none()) {
            return Err(err(n, "line clamp requires a text leaf".into()));
        }
        let leaf_text = media.is_none() && (!label.is_empty() || field.is_some());
        let fit = d.get("width").is_some_and(|v| v == "fit-content");
        let row_span = tag == "span"
            && leaf_text
            && lines.is_none()
            && inherited.is_some_and(|parent| parent.horizontal_flex);
        if fit && tag != "button" && !row_span {
            return Err(err(
                n,
                "width:fit-content requires a text button or a single-line span in a flex row"
                    .into(),
            ));
        }
        let auto_label = row_span
            && (fit || d.get("width").is_none_or(|v| v == "auto"))
            && !d.contains_key("flex")
            && d.get("flex-basis").is_none_or(|v| v == "auto");
        let intrinsic_button = if tag == "button" {
            !n.has_attribute("data-region")
                && (fit
                    || d.contains_key("max-width") && d.get("width").is_none_or(|v| v == "auto"))
        } else {
            inherited.is_some_and(|b| b.intrinsic_button)
        };
        let auto_height = lines.is_some() && d.get("height").is_none_or(|v| v == "auto");
        let measures_text = leaf_text && (intrinsic_button || auto_height || auto_label);
        if leaf_text {
            if d.contains_key("padding") {
                return Err(err(n, "use a wrapper to pad a single-line label".into()));
            }
            if !auto_height {
                d.entry("height".into()).or_insert_with(|| {
                    format!(
                        "{}px",
                        u32::from(size) * u32::from(lines.unwrap_or(1))
                            + 2 * u32::from(theme.border.map_or(0, |b| b.width))
                    )
                });
            }
        }
        if n == root
            && ["width", "height", "margin"]
                .iter()
                .any(|p| d.contains_key(*p))
        {
            return Err(err(
                n,
                "the responsive root fills its window; put explicit sizing on a child".into(),
            ));
        }
        let name = n.attribute("id").map(str::to_owned);
        if group.is_some() && name.is_some() {
            return Err(err(
                n,
                "an id inside each would be duplicated; use the row key for identity".into(),
            ));
        }
        if name.as_ref().is_some_and(|id| !names.insert(id.clone())) {
            return Err(err(n, "duplicate responsive element id".into()));
        }
        let input = forms::read(n, group).map_err(|e| err(n, e))?;
        if input.is_some() {
            d.entry("height".into()).or_insert_with(|| "32px".into());
        }
        let control = if tag == "button" || input.is_some() {
            if tag == "button" && n.attribute("type") != Some("button") {
                return Err(err(n, "use type=button for an application action".into()));
            }
            let toggle = conditions::read(n, "data-rui-toggle", group, &groups)
                .map_err(|e| err(n, e.into()))?;
            let action = n
                .attribute("data-action")
                .map(binding::variant)
                .transpose()
                .map_err(|e| err(n, e))?
                .unwrap_or_default();
            if tag == "button" && action.is_empty() && toggle.is_none() {
                return Err(err(
                    n,
                    "a responsive button needs data-action or data-toggle".into(),
                ));
            }
            if let Some(value) = n.attribute("data-focus-fallback") {
                if value != "true"
                    || group.is_some()
                    || boxes
                        .iter()
                        .any(|b| b.control.as_ref().is_some_and(|c| c.fallback))
                {
                    return Err(err(
                        n,
                        "use data-focus-fallback=true on one non-repeated button per page".into(),
                    ));
                }
            }
            Some(Control {
                fallback: n.has_attribute("data-focus-fallback"),
                name: crate::accessibility::Name::read(n),
                action,
                toggle,
                theme,
                backgrounds,
            })
        } else {
            None
        };
        let background = d
            .get("background-color")
            .map(|s| style::fill(s))
            .transpose()
            .map_err(|e| err(n, e))?;
        if tag == "surface" && background.is_some_and(|c| c as u8 != 255) {
            return Err(err(n, "a live surface needs an opaque fallback".into()));
        }
        let background = background.or_else(|| media.as_ref().map(|_| 255));
        let radius = d
            .get("border-radius")
            .map(|v| style::radius(v))
            .transpose()
            .map_err(|e| err(n, e))?
            .unwrap_or_default();
        if tag == "surface" && radius > 0 {
            return Err(err(
                n,
                "border-radius on a host surface is unsupported".into(),
            ));
        }
        if n.has_attribute("data-region") {
            d.insert("display".into(), "none".into());
        }
        let icon = if tag == "svg" {
            let colors = ink_owner
                .into_iter()
                .filter_map(|i| boxes[i].control.as_ref())
                .flat_map(|c| c.theme.colors());
            Some(icon::prepare(n, &mut d, &mut rasters, ink, colors).map_err(|e| err(n, e))?)
        } else {
            None
        };
        let native = style::native(&d).map_err(|e| err(n, e))?;
        indices.insert(n.range().start, boxes.len());
        let model = model_fields::Bindings::read(n, |raw| hierarchy::field(group, &groups, raw))
            .map_err(|e| err(n, e))?;
        if model.fill.is_some()
            && (background.is_none()
                || n.children().any(|c| c.is_element())
                || !label.is_empty()
                || media.is_some()
                || control.is_some())
        {
            return Err(err(
                n,
                "data-fill requires a painted, empty progress element".into(),
            ));
        }
        boxes.push(BoxDef {
            input,
            model,
            media,
            lines,
            measures_text,
            intrinsic_button,
            horizontal_flex: d.get("display").is_some_and(|v| v == "flex")
                && d.get("flex-direction")
                    .is_none_or(|v| matches!(v.as_str(), "row" | "row-reverse")),
            clip_children: inherited.is_some_and(|p| p.clip_children)
                || (n != root && (d.contains_key("overflow-y") || d.contains_key("overflow-x"))),
            visible: conditions::read(n, "data-rui-if", group, &groups)
                .map_err(|s| err(n, s.into()))?,
            disabled: conditions::read(n, "data-rui-disabled", group, &groups)
                .map_err(|s| err(n, s.into()))?,
            icon,
            offset: n.range().start,
            parent,
            style: native,
            name,
            background,
            radius,
            label,
            field,
            size,
            ink,
            ink_owner,
            bold,
            control,
            group,
        });
    }
    if virtual_height.is_some() && groups.len() != 1 {
        return Err(err(
            root,
            "a virtual page supports one repeated block".into(),
        ));
    }
    let stateful = boxes.iter().any(|n| {
        n.input.is_some()
            || n.model.used()
            || n.visible.is_some()
            || n.disabled.is_some()
            || n.control.as_ref().is_some_and(|c| c.toggle.is_some())
    });
    let mut output = if groups.is_empty() && !stateful {
        emit::module(&boxes, title, size)
    } else {
        rows::module(&boxes, &groups, title, size, virtual_height, prefix_height)
            .map_err(|(i, message)| Diagnostic::at(path, source, boxes[i].offset, message))?
    };
    rasters.emit(&mut output);
    Ok(output)
}
