//! Validate popover links and emit immutable native hit regions and button-state colors.
use crate::{
    screen_style::{rgb, Value},
    stylesheet::Rule,
};
use roxmltree::Node;

/// Check the source control structure before selecting or emitting a view.
pub(crate) fn validate(n: Node<'_, '_>) -> Result<(), &'static str> {
    if n.has_attribute("popover")
        && (!n.has_tag_name("section")
            || n.attribute("popover") != Some("auto")
            || !n.parent_element().is_some_and(|p| p.has_tag_name("main"))
            || n.attribute("id").unwrap_or("").is_empty())
    {
        return Err("use a direct child <section id=\"…\" popover=\"auto\">");
    }
    if n.has_tag_name("button") {
        if n.attribute("type") != Some("button")
            || n.ancestors().skip(1).any(|a| a.has_tag_name("button"))
        {
            return Err("use type=\"button\" outside other buttons");
        }
        let Some(target) = n.attribute("popovertarget") else {
            return (n.has_attribute("data-action")
                || n.has_attribute("data-rui-toggle")
                || n.has_attribute("command")
                || n.attribute("role") == Some("tab"))
            .then_some(())
            .ok_or("button requires a popovertarget or data-action");
        };
        if n.ancestors().skip(1).any(crate::screen_widgets::overlay) {
            return Err("nested popover triggers are unsupported");
        }
        if !n
            .document()
            .descendants()
            .any(|p| p.attribute("id") == Some(target) && p.attribute("popover") == Some("auto"))
        {
            return Err("popovertarget must name an auto popover in this document");
        }
    }
    Ok(())
}

/// Collect lookup data in the same logical coordinate space as the painting operations.
#[derive(Default)]
pub(crate) struct Controls {
    buttons: Vec<Button>,
    panels: Vec<(String, [i32; 4])>,
    modals: Vec<String>,
    pub(crate) edits: crate::screen_edits::Sites,
}

struct Button {
    name: crate::accessibility::Name,
    target: Option<String>,
    action: Option<String>,
    behavior: Option<String>,
    bounds: [i32; 4],
}

impl Controls {
    /// Append this trigger in document order and return its native state index.
    pub fn button(
        &mut self,
        name: crate::accessibility::Name,
        target: Option<&str>,
        action: Option<String>,
        bounds: [i32; 4],
        behavior: Option<String>,
    ) -> usize {
        let index = self.buttons.len();
        self.buttons.push(Button {
            name,
            target: target.map(str::to_owned),
            action,
            bounds,
            behavior,
        });
        index
    }

    /// Record the bounds of a panel that can be opened in this view.
    pub fn panel(&mut self, id: &str, bounds: [i32; 4], modal: bool) {
        if modal {
            self.modals.push(id.to_owned());
        }
        self.panels.push((id.to_owned(), bounds));
    }

    /// Serialize compiled geometry, rejecting a crop that omits a button's target.
    pub fn emit(&self, title: &str) -> Result<String, &'static str> {
        let mut buttons = String::new();
        let mut panels = String::new();
        let mut variants = std::collections::BTreeSet::new();
        let mut arms = String::new();
        for (
            index,
            Button {
                target,
                bounds,
                action,
                ..
            },
        ) in self.buttons.iter().enumerate()
        {
            if target
                .as_ref()
                .is_some_and(|t| !self.panels.iter().any(|(id, _)| id == t))
            {
                return Err("selected section omits a button's popover");
            }
            if let Some(name) = action {
                variants.insert(name);
                arms.push_str(&format!("        {index} => Some(Action::{name}),\n"));
            }
            buttons.push_str(&format!(
                "        rustyui_canvas::Button {{ bounds: {bounds:?}, target: {target:?} }},\n"
            ));
        }
        for (id, bounds) in &self.panels {
            panels.push_str(&format!(
                "        rustyui_canvas::Popover {{ bounds: {bounds:?}, id: {id:?} }},\n"
            ));
        }
        let mut output=format!("/// Hit regions and targets compiled from the document.\npub const CONTROLS: rustyui_canvas::Controls = rustyui_canvas::Controls {{\n    buttons: &[\n{buttons}    ],\n    popovers: &[\n{panels}    ],\n}};\n");
        if !variants.is_empty() {
            output.push_str("/// Application actions declared by buttons in this view.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum Action {\n");
            for name in variants {
                output.push_str(&format!("    /// Emit the {name} action.\n    {name},\n"));
            }
            output.push_str(&format!("}}\n/// Resolve an activated button to its typed application action.\npub fn action(button: usize) -> Option<Action> {{\n    match button {{\n{arms}        _ => None,\n    }}\n}}\n"));
        }
        let behavior = if self.buttons.iter().any(|b| b.behavior.is_some()) {
            self.buttons
                .iter()
                .map(|b| {
                    b.behavior
                        .as_deref()
                        .unwrap_or("rustyui_canvas::Behavior::PLAIN")
                })
                .collect::<Vec<_>>()
                .join(",\n")
        } else {
            String::new()
        };
        output.push_str(&format!("/// Title, canvas size and interaction metadata for the native host.\npub static PAGE: rustyui_canvas::Page<'static> = rustyui_canvas::Page {{ title: {title:?}, size: SIZE, controls: &CONTROLS, behaviors: &[{behavior}], reflow: None, button_nodes: &[], modals: &{:?} }};\n", self.modals));

        output.push_str(&crate::accessibility::emit(
            self.buttons.iter().map(|b| &b.name),
        ));
        Ok(output)
    }
}

/// Resolve state-rule order at build time and emit only the tests this button uses.
pub(crate) fn background(
    base: u32,
    button: usize,
    rules: &[Rule<Value>],
    classes: &str,
    can_disable: bool,
) -> String {
    let mut expression = String::new();
    let mut emitted = std::collections::BTreeSet::new();
    for rule in rules.iter().rev() {
        let Some((name, state)) = rule.class.split_once(':') else {
            continue;
        };
        if classes.split_ascii_whitespace().any(|c| c == name) {
            if let Some(rgb) = rgb(&rule.properties, "background-color") {
                let method = match state {
                    "disabled" if can_disable => "unavailable",
                    "disabled" => continue,
                    "hover" => "hovered",
                    "active" => "active",
                    _ => "focus_visible",
                };
                if emitted.insert(state) {
                    expression.push_str(&format!(
                        "if state.{method}({button}) {{ 0x{rgb:06x} }} else "
                    ));
                }
            }
        }
    }
    if expression.is_empty() {
        format!("0x{base:06x}")
    } else {
        format!("{expression}{{ 0x{base:06x} }}")
    }
}
