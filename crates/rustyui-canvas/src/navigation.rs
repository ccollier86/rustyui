//! Keep application-selected route state in a small typed native history stack.
use crate::{Interaction, Page};
use std::{cell::Cell, rc::Rc};
#[derive(Default)]
struct Mount {
    retain: Cell<bool>,
    saved: Cell<Option<Box<Interaction>>>,
}
struct Entry<R, S> {
    route: R,
    state: S,
    mount: Rc<Mount>,
}
impl<R, S> Entry<R, S> {
    /// Allocate a distinct identity even for another visit to the same record.
    fn new(route: R, state: S) -> Self {
        Self {
            route,
            state,
            mount: Rc::default(),
        }
    }
}

/// Implemented by the generated views::Route enum.
pub trait Destination: Eq {
    /// Return the compiled descriptor for this destination.
    fn page(&self) -> &'static Page<'static>;
    /// Save transient UI state on departure when this entry requests retention.
    fn suspend(&self, _state: Interaction) {}
    /// Restore the entry's native UI or start with a fresh interaction context.
    fn resume(&self) -> Interaction {
        Interaction::default()
    }
}

/// Navigation history; each entry owns exactly the view state the application supplies.
pub struct History<R, S = ()> {
    current: Entry<R, S>,
    back: Vec<Entry<R, S>>,
}
impl<R, S> History<R, S> {
    /// Open the initial destination with its optional view model.
    pub fn new(route: R, state: S) -> Self {
        Self {
            current: Entry::new(route, state),
            back: Vec::new(),
        }
    }
    /// Borrow the active typed destination.
    pub fn route(&self) -> &R {
        &self.current.route
    }
    /// Borrow the retained view model.
    pub fn state(&self) -> &S {
        &self.current.state
    }
    /// Edit the active view model before leaving or after coming back.
    pub fn state_mut(&mut self) -> &mut S {
        &mut self.current.state
    }
    /// Retain this entry's scroll, component flags and focus when the host navigates away.
    pub fn retain_ui(&mut self) {
        self.current.mount.retain.set(true);
    }
    /// Select this history entry for run_frontend, carrying its optional native UI state.
    pub fn screen(&self) -> Screen<R>
    where
        R: Clone,
    {
        Screen(self.current.route.clone(), self.current.mount.clone())
    }
    /// Push a destination and retain the current entry for Back.
    pub fn push(&mut self, route: R, state: S) {
        self.back.push(std::mem::replace(
            &mut self.current,
            Entry::new(route, state),
        ));
    }
    /// Restore the previous destination and its retained state, returning false at the root.
    pub fn back(&mut self) -> bool {
        if let Some(previous) = self.back.pop() {
            self.current = previous;
            true
        } else {
            false
        }
    }
}

/// One active route together with the optional native-state storage of this history entry.
pub struct Screen<R>(R, Rc<Mount>);
impl<R: PartialEq> PartialEq for Screen<R> {
    /// Compare destinations and distinguish retained entries for the same route.
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.1, &other.1)
    }
}
impl<R: Eq> Eq for Screen<R> {}
impl<R: Destination> Destination for Screen<R> {
    /// Resolve the underlying view descriptor.
    fn page(&self) -> &'static Page<'static> {
        self.0.page()
    }
    /// Move the outgoing UI into this entry if retention was enabled.
    fn suspend(&self, state: Interaction) {
        if self.1.retain.get() {
            self.1.saved.set(Some(Box::new(state)));
        }
    }
    /// Move the saved UI back to the host on arrival.
    fn resume(&self) -> Interaction {
        self.1.saved.take().map(|ui| *ui).unwrap_or_default()
    }
}
