//! Apply availability changes to mounted controls without rebuilding layout or disturbing unrelated presses.
use super::Interaction;
use crate::{ModelConditions, Page};

impl Interaction {
    /// Apply the compiled model's disabled bit and cancel captures only for newly unavailable controls.
    pub(super) fn update_row_availability(&mut self, page: &Page<'_>, read: &ModelConditions<'_>) {
        let mut changed = false;
        if let Some(c) = &mut self.collection {
            for node in &mut c.nodes {
                let disabled = read(node).1;
                if node.model.1 == disabled {
                    continue;
                }
                node.model.1 = disabled;
                node.disabled = node.local_disabled || disabled;
                changed = true;
                if let Some(button) = node.button.filter(|_| node.disabled) {
                    for slot in [
                        &mut self.focus,
                        &mut self.pressed,
                        &mut self.space,
                        &mut self.activated,
                    ] {
                        if *slot == Some(button) {
                            *slot = None;
                        }
                    }
                }
            }
        }
        if changed {
            self.hovered = self.pointer.and_then(|p| self.hit(page, p));
        }
    }
}
