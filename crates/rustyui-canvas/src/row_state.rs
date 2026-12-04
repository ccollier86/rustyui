//! Describe compiled boolean readers and keep private row edits keyed to model identity.
use std::collections::BTreeSet;

/// A compiled read of a component's private boolean.
#[derive(Clone, Copy)]
pub struct Flag {
    /// Slot allocated to this declaration by the view compiler.
    pub slot: usize,
    /// Which repeated block owns the flag, if any.
    pub group: Option<usize>,
    /// Value at first mount.
    pub initial: bool,
}

/// Optional features compiled into a particular collection layout.
#[derive(Default)]
pub struct RowRules {
    /// Native row height in a windowed list.
    pub virtual_height: Option<u16>,
    /// Combined height of static content above the virtual rows.
    pub prefix_height: i32,
    /// Sorted pairs of template node and the flag that controls its layout participation.
    pub visibility: &'static [(usize, Flag)],
    /// Sorted pairs of template button node and the flag that disables its input.
    pub disabled: &'static [(usize, Flag)],
}

#[derive(Default)]
pub(crate) struct RowState {
    changed: BTreeSet<(usize, u64, usize)>,
    pub dirty: bool,
}

impl RowState {
    /// Read a row's sparse deviation from its declared initial value.
    pub fn read(&self, group: usize, key: u64, slot: usize, initial: bool) -> bool {
        initial ^ self.changed.contains(&(group, key, slot))
    }
    /// Toggle one mounted instance, removing the record when its initial value is restored.
    pub fn toggle(&mut self, group: usize, key: u64, slot: usize) {
        if !self.changed.remove(&(group, key, slot)) {
            self.changed.insert((group, key, slot));
        }
        self.dirty = true;
    }
    /// Drop deviations whose owning record has left its model.
    pub fn retain(&mut self, exists: impl Fn(usize, u64) -> bool) {
        self.changed.retain(|(group, key, _)| exists(*group, *key));
    }
}
