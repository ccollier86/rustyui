//! Project the currently mounted controls into viewport geometry and application row identities.
use super::Interaction;
use crate::{AccessibleControl, Activation, Command, ControlRole, Page};
impl Interaction {
    /// Visit controls in the active layer with positive geometry; repeated controls retain their keys.
    pub fn visit_controls(
        &self,
        page: &Page<'_>,
        names: &[(&'static str, Option<&'static str>)],
        mut visit: impl FnMut(AccessibleControl),
    ) {
        if self.top.is_some() {
            return;
        }
        for i in 0..self.button_count(page) {
            let source = self.source_button(i);
            let Some(&(label, label_field)) = names.get(source) else {
                continue;
            };
            let b = page.behavior(source);
            if self.hidden_controls.contains(&i)
                || !b
                    .overlay
                    .map_or_else(|| !self.modal(page), |id| self.is_open(id))
                || !b.within_tab.is_none_or(|tab| self.tab_selected(tab))
            {
                continue;
            }
            let bounds = match self.button_node(page, i) {
                Some(n) if self.is_surface_region(n) => self.visible_bounds(n).unwrap_or_default(),
                Some(n) => self.viewport_box(n).unwrap_or_default(),
                None => page.controls.buttons[source].bounds,
            };
            if bounds[2] <= 0 || bounds[3] <= 0 {
                continue;
            }
            let (role, value) = match b.command {
                Command::Range(spec) => (
                    ControlRole::Slider,
                    Some(
                        self.ranges
                            .iter()
                            .find(|(index, _)| *index == i)
                            .map_or(spec.initial, |(_, v)| *v),
                    ),
                ),
                Command::TextInput => (ControlRole::TextInput, None),
                Command::Select(_) => (ControlRole::Tab, None),
                _ => (ControlRole::Button, None),
            };
            visit(AccessibleControl {
                target: self.row_target(i).unwrap_or(Activation {
                    control: source,
                    key: None,
                }),
                label,
                label_field,
                role,
                bounds,
                enabled: self.eligible(page, i),
                selected: match b.command {
                    Command::Select(t) => Some(self.tab_selected(t)),
                    _ => self.collection.as_ref().and_then(|c| {
                        c.buttons
                            .get(i)
                            .and_then(|(_, node)| c.nodes[*node].selected)
                    }),
                },
                focused: self.focus == Some(i),
                value,
            });
        }
    }
    /// Synchronize fixed-layout visibility for host adapters that enumerate disabled controls.
    pub fn set_control_hidden(&mut self, control: usize, hidden: bool) {
        if hidden {
            self.hidden_controls.insert(control);
        } else {
            self.hidden_controls.remove(&control);
        }
    }
}
