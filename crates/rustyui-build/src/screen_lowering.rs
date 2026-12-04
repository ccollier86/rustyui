//! Lower validated fixed-screen geometry and bindings to ordered native paint operations.
use crate::{
    screen_controls::{self, Controls},
    screen_style::{self, Typography, Value},
    stylesheet::Rule,
    Diagnostic,
};
use roxmltree::Node;
use std::{collections::BTreeSet, path::Path};

/// Emit one native module for a parsed document, optionally cropping a complete subtree.
pub(crate) fn generate(
    path: &Path,
    source: &str,
    main: Node<'_, '_>,
    title: &str,
    rules: Vec<Rule<Value>>,
    viewport: (i32, i32),
    section: Option<&str>,
) -> Result<String, Diagnostic> {
    let widgets = crate::screen_widgets::Widgets::read(main, path, source)?;
    let mut builder = Lowering {
        widgets,
        path,
        source,
        rules,
        viewport,
        section,
        ids: BTreeSet::new(),
        size: None,
        lines: String::new(),
        overlays: String::new(),
        availability: String::new(),
        chart_rows: None,
        controls: Controls::default(),
        fields: Default::default(),
    };
    let default_type = Typography {
        size: 1,
        color: 0,
        mono: false,
        bold: false,
    };
    builder.visit(main, (0, 0, None), default_type, None, false, 0)?;
    let (w, h) = builder.size.ok_or_else(|| {
        Diagnostic::at(
            path,
            source,
            main.range().start,
            "requested screen section was not found",
        )
    })?;
    let controls = builder
        .controls
        .emit(section.unwrap_or(title))
        .map_err(|m| builder.error(main, m))?;
    let borrowed = builder.fields.values().any(|ty| ty.starts_with("&'a "));
    let controls = controls + &builder.controls.edits.emit(borrowed);
    builder
        .availability
        .push_str(&builder.controls.edits.sync());
    builder.lines.push_str(&builder.overlays);
    Ok(crate::screen_output::module(
        (w, h),
        &controls,
        &builder.fields,
        &builder.lines,
        &builder.availability,
    ))
}

struct Lowering<'s> {
    widgets: crate::screen_widgets::Widgets,
    path: &'s Path,
    source: &'s str,
    rules: Vec<Rule<Value>>,
    viewport: (i32, i32),
    section: Option<&'s str>,
    ids: BTreeSet<String>,
    size: Option<(i32, i32)>,
    lines: String,
    overlays: String,
    availability: String,
    chart_rows: Option<String>,
    controls: Controls,
    fields: std::collections::BTreeMap<String, &'static str>,
}

impl Lowering<'_> {
    /// Register a typed property, preserving conflicts as source-located compilation errors.
    fn field(
        &mut self,
        n: Node<'_, '_>,
        field: &str,
        ty: &'static str,
    ) -> Result<String, Diagnostic> {
        let name =
            crate::binding::rust_name(crate::binding::name(field).map_err(|m| self.error(n, m))?);
        if self
            .fields
            .insert(name.clone(), ty)
            .is_some_and(|prior| prior != ty)
        {
            return Err(self.error(n, format!("incompatible types for prop '{field}'")));
        }
        Ok(name)
    }
    /// Attach a validation failure to a source element.
    fn error(&self, n: Node<'_, '_>, message: impl Into<String>) -> Diagnostic {
        Diagnostic::at(self.path, self.source, n.range().start, message)
    }

    /// Resolve this subtree and write native calls only for the requested view and its descendants.
    fn visit(
        &mut self,
        n: Node<'_, '_>,
        parent: (i32, i32, Option<i32>),
        inherited: Typography,
        allocation: Option<crate::screen_flow::Placement>,
        inside: bool,
        depth: usize,
    ) -> Result<(), Diagnostic> {
        if depth > 128 {
            return Err(self.error(n, "screen nesting exceeds 128 levels"));
        }
        let tag = n.tag_name().name();
        let is_text = matches!(tag, "p" | "h1" | "h2" | "span");
        if !is_text
            && !matches!(
                tag,
                "main" | "section" | "dialog" | "div" | "i" | "button" | "input"
            )
        {
            return Err(self.error(n, format!("unsupported screen element <{tag}>")));
        }
        for a in n.attributes() {
            if a.namespace().is_some()
                || !(matches!(
                    a.name(),
                    "style"
                        | "class"
                        | "id"
                        | "aria-label"
                        | "role"
                        | "data-if"
                        | "data-rui-if"
                        | "hidden"
                        | "data-flow"
                        | "data-place"
                ) || tag == "button"
                    && matches!(
                        a.name(),
                        "type"
                            | "disabled"
                            | "data-disabled"
                            | "data-rui-disabled"
                            | "data-rui-toggle"
                            | "popovertarget"
                            | "data-action"
                            | "command"
                            | "commandfor"
                            | "aria-controls"
                            | "aria-selected"
                    )
                    || crate::screen_widgets::overlay(n) && a.name() == "data-open"
                    || is_text && a.name() == "data-text"
                    || tag == "input"
                        && matches!(
                            a.name(),
                            "min"
                                | "max"
                                | "step"
                                | "value"
                                | "type"
                                | "data-value"
                                | "disabled"
                                | "data-disabled"
                                | "data-rui-disabled"
                        )
                    || tag == "i" && a.name() == "data-fill"
                    || tag == "div" && a.name() == "data-samples"
                    || tag == "section" && a.name() == "popover")
            {
                return Err(self.error(n, format!("unsupported screen attribute '{}'", a.name())));
            }
        }
        screen_controls::validate(n).map_err(|m| self.error(n, m))?;
        crate::screen_conditions::validate(n).map_err(|m| self.error(n, m))?;
        let id = n.attribute("id");
        if let Some(id) = id {
            if !self.ids.insert(id.to_owned()) {
                return Err(self.error(n, format!("duplicate screen id '{id}'")));
            }
        }
        let s = crate::screen_cascade::style(self.path, self.source, &self.rules, n)?;
        let ty = inherited.resolve(&s);
        let w = allocation
            .map(|a| a.w)
            .or_else(|| screen_style::length(&s, "width"));
        let h = allocation
            .map(|a| a.h)
            .or_else(|| screen_style::length(&s, "height"));
        let mut placements =
            crate::screen_flow::placements(self.path, self.source, &self.rules, n, &s, (w, h), ty)?
                .into_iter();
        if n.has_attribute("data-samples")
            && (h.is_none()
                || !n
                    .children()
                    .filter(|c| c.is_element())
                    .all(|c| c.has_tag_name("i") && !c.children().any(|d| d.is_element())))
        {
            return Err(self.error(
                n,
                "data-samples requires a fixed-height chart with only leaf bars",
            ));
        }
        let truncate = s.contains_key("overflow") || s.contains_key("text-overflow");
        if truncate
            && !(is_text
                && w.is_some()
                && s.contains_key("overflow")
                && s.contains_key("text-overflow"))
        {
            return Err(self.error(n,"single-line ellipsis requires a text element with width, overflow:hidden and text-overflow:ellipsis"));
        }
        if depth == 0 && (w, h) != (Some(self.viewport.0), Some(self.viewport.1)) {
            return Err(self.error(n, "main must match its declared logical viewport"));
        }
        let selected = match self.section {
            Some(wanted) => id == Some(wanted),
            None => depth == 0,
        };
        let placed = crate::screen_widgets::placed_origin(
            n,
            self.viewport,
            (w, h),
            s.contains_key("left") || s.contains_key("top"),
        )
        .map_err(|m| self.error(n, m))?;
        let (x, y) = if selected {
            self.size = Some(w.zip(h).filter(|(w, h)| *w > 0 && *h > 0).ok_or_else(|| {
                self.error(n, "selected section requires a positive width and height")
            })?);
            (0, 0)
        } else if let Some(origin) = placed {
            origin
        } else {
            (
                parent
                    .0
                    .checked_add(allocation.map_or(0, |a| a.x))
                    .and_then(|x| x.checked_add(screen_style::length(&s, "left").unwrap_or(0)))
                    .ok_or_else(|| self.error(n, "horizontal coordinate overflow"))?,
                parent
                    .1
                    .checked_add(allocation.map_or(0, |a| a.y))
                    .and_then(|y| y.checked_add(screen_style::length(&s, "top").unwrap_or(0)))
                    .ok_or_else(|| self.error(n, "vertical coordinate overflow"))?,
            )
        };
        let draw = inside || selected;
        for name in ["data-if", "data-disabled"]
            .into_iter()
            .filter_map(|attr| n.attribute(attr))
        {
            crate::binding::name(name).map_err(|m| self.error(n, m))?;
            if draw {
                self.field(n, name, "bool")?;
            }
        }
        if selected && self.section.is_some() {
            crate::screen_crop::validate(self.path, self.source, n)?;
        }
        let fill = n.attribute("data-fill");
        if fill.is_some()
            && (parent.2.is_none()
                || w.is_none()
                || h.is_none()
                || screen_style::rgb(&s, "background-color").is_none()
                || n.children().any(|c| c.is_element()))
        {
            return Err(self.error(
                n,
                "data-fill requires a painted leaf inside a fixed-width track",
            ));
        }
        let bounds = [x, y, w.unwrap_or(0), h.unwrap_or(0)];
        let target = n.attribute("popovertarget");
        let panel = crate::screen_widgets::overlay(n);
        if (tag == "button" || panel)
            && (bounds[2] <= 0
                || bounds[3] <= 0
                || screen_style::rgb(&s, "background-color").is_none())
        {
            return Err(self.error(
                n,
                "buttons and popovers require positive width, height and a background-color",
            ));
        }
        let action = n
            .attribute("data-action")
            .map(crate::binding::variant)
            .transpose()
            .map_err(|m| self.error(n, m))?;
        let slider = if tag == "input" {
            Some(crate::screen_range::read(n, bounds).map_err(|e| self.error(n, e))?)
        } else {
            None
        };
        let button = (matches!(tag, "button" | "input") && draw).then(|| {
            self.controls.button(
                crate::accessibility::Name::read(n),
                target,
                action,
                bounds,
                self.widgets
                    .behavior(n, slider.as_ref().map(|s| s.spec.as_str())),
            )
        });
        if let Some((button, test)) = button.zip(crate::screen_conditions::available(n)) {
            self.availability.push_str(&format!(
                "    state.set_available(&PAGE, {button}, {test});\n"
            ));
        }
        if let Some(i) = button {
            let checks = n
                .ancestors()
                .filter_map(crate::screen_conditions::visible)
                .collect::<Vec<_>>();
            if !checks.is_empty() {
                self.availability.push_str(&format!(
                    "    state.set_control_hidden({i}, !({}));\n",
                    checks.join(" && ")
                ));
            }
        }
        let visibility = crate::screen_conditions::visible(n).filter(|_| draw);
        if let Some(test) = &visibility {
            self.lines.push_str(&format!("    if {test} {{\n"));
        }
        if let Some(field) = n.attribute("data-open") {
            crate::binding::variant(field).map_err(|e| self.error(n, e))?;
            if draw {
                self.field(n, field, "bool")?;
                if self
                    .controls
                    .edits
                    .panels
                    .iter()
                    .any(|(_, name)| name == field)
                {
                    return Err(
                        self.error(n, "each controlled overlay requires its own boolean field")
                    );
                }
                self.controls
                    .edits
                    .panels
                    .push((id.expect("validated overlay ID").into(), field.into()));
            }
        }
        let previous = if panel && inside {
            let id = id.expect("validated popover id");
            self.controls.panel(id, bounds, n.has_tag_name("dialog"));
            let lines = std::mem::take(&mut self.lines);
            self.lines
                .push_str(&format!("    if state.is_open({id:?}) {{\n"));
            if n.has_tag_name("dialog") {
                self.lines.push_str("    p.backdrop(SIZE)?;\n");
            }
            Some(lines)
        } else {
            None
        };
        let tab = self.widgets.tab(n);
        let tab_panel = draw && n.attribute("role") == Some("tabpanel");
        if tab_panel {
            self.lines.push_str(&format!(
                "    if state.tab_selected({}) {{\n",
                tab.expect("validated tabpanel")
            ));
        }
        if n.parent_element()
            .is_some_and(|parent| parent.has_attribute("data-samples"))
            && (w.is_none()
                || h.is_none()
                || fill.is_some()
                || screen_style::rgb(&s, "background-color").is_none())
        {
            return Err(self.error(
                n,
                "each chart bar requires fixed width, height and background color",
            ));
        }
        if let Some(rgb) = screen_style::rgb(&s, "background-color") {
            let (w, h) = w
                .zip(h)
                .ok_or_else(|| self.error(n, "colored boxes require width and height"))?;
            if draw && ((w > 0 || fill.is_some()) && h > 0 || self.chart_rows.is_some()) {
                let inline_background = n
                    .attribute("style")
                    .unwrap_or("")
                    .split(';')
                    .filter_map(|d| d.split_once(':'))
                    .any(|(k, _)| k.trim() == "background-color");
                let color = match button.filter(|_| !inline_background) {
                    Some(b) => screen_controls::background(
                        rgb,
                        b,
                        &self.rules,
                        n.attribute("class").unwrap_or(""),
                        n.has_attribute("data-disabled")
                            || n.has_attribute("data-rui-disabled")
                            || n.has_attribute("disabled"),
                    ),
                    None => format!("0x{rgb:06x}"),
                };
                let w = if let Some(field) = fill {
                    let name = self.field(n, field, "f32")?;
                    format!(
                        "props.{name}.map_or({w}, |v| (v.clamp(0.0, 1.0) * {}.0).round() as u32)",
                        parent.2.unwrap()
                    )
                } else {
                    w.to_string()
                };
                if let Some(rows) = &mut self.chart_rows {
                    rows.push_str(&format!("        ({x}, {y}, {w}, {h}, {color}),\n"));
                } else {
                    self.lines
                        .push_str(&format!("    p.rect({x}, {y}, {w}, {h}, {color})?;\n"));
                }
            }
        }
        if let Some((slider, index)) = slider.zip(button) {
            let field = self.field(n, slider.field, "i32")?;
            crate::binding::variant(slider.field).map_err(|e| self.error(n, e))?;
            self.controls
                .edits
                .ranges
                .push((index, slider.field.into()));
            let spec = &slider.spec;
            let value = format!("props.{field}.unwrap_or({})", slider.initial);
            self.availability.push_str(&format!(
                "    state.set_range_value({index}, ({spec}).snap({value}));\n"
            ));
            let thumb = ty.color;
            self.lines.push_str(&format!("    ({spec}).paint(p, {bounds:?}, {value}, 0x707967, 0x{thumb:06x}, state.focus_visible({index}))?;\n"));
        }
        if is_text {
            if n.children().any(|c| c.is_element()) {
                return Err(self.error(n, "rich or nested screen text is unsupported"));
            }
            let label = n
                .children()
                .filter(|c| c.is_text())
                .filter_map(|c| c.text())
                .collect::<String>();
            if label.contains(['\r', '\n', '\t']) {
                return Err(self.error(n, "screen labels must fit one source line"));
            }
            let field = n
                .attribute("data-text")
                .map(crate::binding::name)
                .transpose()
                .map_err(|m| self.error(n, m))?;
            if draw {
                let value = if let Some(field) = field {
                    let name = self.field(n, field, "&'a str")?;
                    format!("props.{name}.unwrap_or({label:?})")
                } else {
                    format!("{label:?}")
                };
                let call = if truncate {
                    format!("ellipsized(({x}, {y}, {})", w.unwrap())
                } else {
                    format!("text({x}, {y}")
                };
                self.lines.push_str(&format!(
                    "    p.{call}, rustyui_canvas::Face::{}, {}, 0x{:06x}, {value})?;\n",
                    ty.face(),
                    ty.size,
                    ty.color
                ));
            }
        } else {
            let chart = n.attribute("data-samples").filter(|_| draw);
            if chart.is_some() {
                self.chart_rows = Some(String::new());
            }
            for c in n.children() {
                if c.is_element() {
                    let placed = if crate::screen_widgets::overlay(c) {
                        None
                    } else {
                        placements.next()
                    };
                    self.visit(c, (x, y, w), ty, placed, draw, depth + 1)?;
                } else if c.is_text() && !c.text().unwrap_or("").trim().is_empty() {
                    return Err(self.error(c, "place screen text in a text element"));
                }
            }
            if let Some(field) = chart {
                let rows = self.chart_rows.take().expect("chart initialized above");
                let name = self.field(n, field, "&'a [f32]")?;
                let limit = h.expect("validated chart height");
                self.lines
                    .push_str(&crate::screen_output::chart(&name, &rows, y + limit, limit));
            }
        }
        if draw && n.attribute("role") == Some("tab") {
            let tab = self.widgets.tab(n).expect("validated tab");
            let [x, y, w, h] = bounds;
            let line = h.min(3);
            self.lines.push_str(&format!(
                "    if state.tab_selected({tab}) {{ p.rect({x}, {}, {w}, {line}, 0xcafa7a)?; }}\n",
                y + h - line
            ));
        }
        if tab_panel {
            self.lines.push_str("    }\n");
        }
        if visibility.is_some() {
            self.lines.push_str("    }\n");
        }
        if let Some(previous) = previous {
            self.overlays.push_str(&self.lines);
            self.overlays.push_str("    }\n");
            self.lines = previous;
        }
        Ok(())
    }
}
