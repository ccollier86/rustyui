//! Dispatch native page input against visible controls, preserving overlay ownership and focus.
mod accessibility;
mod availability;
mod collection;
mod directional;
mod nested;
pub use directional::NavigationKey;
mod horizontal;
#[cfg(feature = "responsive")]
mod measured_text;
#[cfg(feature = "responsive")]
pub use measured_text::TextLeaf;
mod outline;
mod overlay;
mod panes;
pub(crate) use panes::intersect;
mod sticky;
mod surface;
mod text;
mod top_layer;
pub(crate) use sticky::{Sticky, StickyLayout};
mod scroll;
mod scrollbar;
use crate::{Command, Controls, Input, Page, Tab};

/// Per-page pointer, focus, overlay and tab selection state.
#[derive(Default)]
pub struct Interaction {
    #[cfg(feature = "responsive")]
    measured: Option<Box<measured_text::Measured>>,
    activated: Option<usize>,
    open: Option<&'static str>,
    opener: Option<usize>,
    top: Option<Box<top_layer::Modal>>,
    trapped: bool,
    open_edits: (Option<&'static str>, Option<&'static str>),
    selected: Vec<Tab>,
    flipped: Vec<usize>,
    nested: Option<Box<nested::Index>>,
    row_state: crate::row_state::RowState,
    unavailable: Vec<usize>,
    hidden_controls: std::collections::BTreeSet<usize>,
    text_pointer: Option<(i32, bool)>,
    editor: Option<Box<crate::text_entry::Session>>,
    ranges: Vec<(usize, i32)>,
    change: Option<(usize, i32)>,
    pointer: Option<(i32, i32)>,
    hovered: Option<usize>,
    focus: Option<usize>,
    directional: bool,
    focus_anchor: Option<i64>,
    keyboard: bool,
    focus_edge: Option<bool>,
    pressed: Option<usize>,
    space: Option<usize>,
    outside_down: bool,
    viewport: Option<(u32, u32)>,
    rectangles: Vec<[i32; 4]>,
    scroll: scroll::ScrollAxis,
    horizontal: scroll::ScrollAxis,
    panes: panes::Panes,
    sticky: StickyLayout,
    thumb_grab: Option<f64>,
    collection: Option<Box<crate::collection::Collection>>,
}

/// Test a logical point using the same half-open edges as a painted rectangle.
fn contains([x, y, w, h]: [i32; 4], point: (i32, i32)) -> bool {
    (x..x.saturating_add(w)).contains(&point.0) && (y..y.saturating_add(h)).contains(&point.1)
}

/// Visit button indexes once, starting after the current index and wrapping.
fn cycle(count: usize, from: Option<usize>, backwards: bool) -> impl Iterator<Item = usize> {
    (0..count).map(move |step| {
        if backwards {
            (from.unwrap_or(count) + count - 1 - step) % count
        } else {
            (from.map_or(0, |i| i + 1) + step) % count
        }
    })
}

impl Interaction {
    /// Recalculate responsive boxes after a size change and cancel pointer captures from the old geometry.
    pub fn resize(&mut self, page: &Page<'_>, size: (u32, u32)) -> Result<(), String> {
        if let Some(reflow) = page.reflow {
            if self.viewport != Some(size) {
                let geometry = match &self.collection {
                    Some(c) => c.geometry(size)?,
                    None => reflow(size)?,
                };
                self.install_geometry(geometry);
                self.viewport = Some(size);
                self.pressed = None;
                self.outside_down = false;
                if self.focus.is_some_and(|i| !self.eligible(page, i)) {
                    self.focus = None;
                    self.space = None;
                }
                self.reveal_focus(page);
                self.hovered = self.pointer.and_then(|p| self.hit(page, p));
            }
        }
        Ok(())
    }
    /// Read the current viewport-relative rectangle, accounting for native scrolling.
    pub fn bounds(&self, node: usize) -> Result<[i32; 4], String> {
        self.viewport_box(node)
            .ok_or_else(|| "responsive page requires resize before drawing".into())
    }
    /// Record the value supplied by Rust so keyboard increments start at the value on screen.
    pub fn set_range_value(&mut self, control: usize, value: i32) {
        if let Some((_, current)) = self.ranges.iter_mut().find(|(i, _)| *i == control) {
            *current = value;
        } else {
            self.ranges.push((control, value));
        }
    }
    /// Consume the current event's range change and dispatch it to the app's typed view handler.
    pub fn take_change(&mut self) -> Option<(usize, i32)> {
        self.change.take()
    }

    /// Produce a model edit only when a pointer or key would change the displayed value.
    fn edit_range(&mut self, i: usize, spec: crate::Range, value: impl FnOnce(i32) -> i32) -> bool {
        let current = self
            .ranges
            .iter()
            .find(|(index, _)| *index == i)
            .map_or(spec.initial, |(_, v)| *v);
        let next = spec.snap(value(current));
        if next == current {
            return false;
        }
        self.change = Some((self.source_button(i), next));
        true
    }
    /// Keep delivering slider drags to the captured control even after the pointer leaves its bounds.
    fn drag_range(&mut self, page: &Page<'_>, x: i32) -> bool {
        let Some(i) = self.pressed else {
            return false;
        };
        let Command::Range(spec) = page.behavior(self.source_button(i)).command else {
            return false;
        };
        let bounds = self
            .button_node(page, i)
            .and_then(|node| self.viewport_box(node))
            .unwrap_or(page.controls.buttons[self.source_button(i)].bounds);
        self.edit_range(i, spec, |_| spec.at(x, bounds))
    }
    /// Return whether the named top-layer panel is currently open.
    pub fn is_open(&self, id: &str) -> bool {
        self.open == Some(id)
    }
    /// Return whether pointer hover styling applies to this button.
    pub fn hovered(&self, button: usize) -> bool {
        self.hovered == Some(button)
    }
    /// Return whether a pointer press over its original button or an armed Space key is active.
    pub fn active(&self, button: usize) -> bool {
        self.space == Some(button) || (self.pressed == Some(button) && self.hovered == Some(button))
    }
    /// Report whether the last pointer position is over an enabled visible control.
    pub fn has_hovered_control(&self) -> bool {
        self.hovered.is_some()
    }
    /// Return whether keyboard focus styling applies to this button.
    pub fn focus_visible(&self, button: usize) -> bool {
        self.keyboard && self.focus == Some(button)
    }
    /// Return whether this control is hidden or disabled by the application model.
    pub fn unavailable(&self, button: usize) -> bool {
        self.unavailable.binary_search(&button).is_ok()
    }
    /// Read effective input suppression for styling a mounted control.
    pub fn disabled(&self, button: usize) -> bool {
        self.unavailable(button)
            || self
                .collection
                .as_ref()
                .and_then(|c| c.buttons.get(button).map(|(_, n)| c.nodes[*n].disabled))
                .unwrap_or(false)
    }
    /// Synchronize a control with the model before painting and cancel obsolete captures or focus.
    pub fn set_available(&mut self, page: &Page<'_>, button: usize, available: bool) {
        match (self.unavailable.binary_search(&button), available) {
            (Ok(i), true) => {
                self.unavailable.remove(i);
            }
            (Err(i), false) => {
                self.unavailable.insert(i, button);
                if self.opener == Some(button) {
                    self.dismiss();
                }
                for slot in [
                    &mut self.focus,
                    &mut self.space,
                    &mut self.pressed,
                    &mut self.activated,
                ] {
                    if *slot == Some(button) {
                        *slot = None;
                    }
                }
            }
            _ => return,
        }
        self.hovered = self.pointer.and_then(|p| self.hit(page, p));
    }
    /// Read a component-private flag using its declared initial value until toggled.
    pub fn local_flag(&self, slot: usize, initial: bool) -> bool {
        initial ^ self.flipped.contains(&slot)
    }
    /// Resolve a tab panel against this page instance's chosen tab or its authored default.
    pub fn tab_selected(&self, tab: Tab) -> bool {
        self.selected
            .iter()
            .find(|item| item.group == tab.group)
            .map_or(tab.initial, |item| item.panel == tab.panel)
    }
    /// Select a panel, returning whether its visible content changed.
    pub fn select_tab(&mut self, tab: Tab) -> bool {
        if self.tab_selected(tab) {
            return false;
        }
        self.selected.retain(|item| item.group != tab.group);
        if !tab.initial {
            self.selected.push(tab)
        }
        true
    }
    /// Consume the last activated button before dispatching another input event.
    pub fn take_activation(&mut self) -> Option<usize> {
        self.take_action().and_then(|a| usize::try_from(a).ok())
    }
    /// Determine whether an open dialog makes the surrounding page inert.
    fn modal(&self, page: &Page<'_>) -> bool {
        self.open.is_some_and(|id| page.modals.contains(&id))
    }
    /// Test the currently open overlay's bounds.
    fn on_panel(&self, page: &Page<'_>, at: (i32, i32)) -> bool {
        page.controls
            .popovers
            .iter()
            .any(|p| self.is_open(p.id) && contains(p.bounds, at))
    }
    /// Resolve modal, popover and tab-panel visibility before handling any button.
    fn eligible(&self, page: &Page<'_>, i: usize) -> bool {
        if self.top.is_some() {
            return false;
        }
        let b = page.behavior(self.source_button(i));
        let visible = self.button_node(page, i).is_none_or(|node| {
            if self.is_surface_region(node) {
                return self.visible_bounds(node).is_some();
            }
            self.rectangles
                .get(node)
                .is_some_and(|r| r[2] > 0 && r[3] > 0)
        });
        visible
            && !self.hidden_controls.contains(&i)
            && !self.disabled(i)
            && b.overlay
                .map_or_else(|| !self.modal(page), |id| self.is_open(id))
            && b.within_tab.is_none_or(|tab| self.tab_selected(tab))
    }
    /// Only the selected tab in each group participates in sequential focus.
    fn tabbable(&self, page: &Page<'_>, i: usize) -> bool {
        self.eligible(page, i)
            && match page.behavior(self.source_button(i)).command {
                Command::Select(tab) => self.tab_selected(tab),
                _ => true,
            }
    }
    /// Test the top layer first and prevent background hits through the panel or modal backdrop.
    fn hit(&self, page: &Page<'_>, at: (i32, i32)) -> Option<usize> {
        if self
            .viewport
            .is_some_and(|(w, h)| at.0 < 0 || at.1 < 0 || at.0 as u32 >= w || at.1 as u32 >= h)
        {
            return None;
        }
        if self.thumb_grab.is_some() || self.over_scrollbar(at) {
            return None;
        }
        let panel = self.on_panel(page, at);
        (0..self.button_count(page)).rev().find(|&i| {
            let source = self.source_button(i);
            self.eligible(page, i)
                && page.behavior(source).overlay.is_some() == panel
                && contains(
                    self.button_node(page, i)
                        .and_then(|node| self.clipped_box(node))
                        .unwrap_or(page.controls.buttons[source].bounds),
                    at,
                )
        })
    }
    /// Close the overlay and restore focus to its invoker; clear pending keyboard activation.
    fn dismiss(&mut self) {
        if self.open.take().is_some() {
            self.pressed = None;
            self.outside_down = false;
            self.focus = self.opener.take();
        }
        self.space = None;
    }
    /// Open a top layer and move focus inside a dialog or an interactively opened keyboard popover.
    fn show(&mut self, page: &Page<'_>, id: &'static str, button: Option<usize>) {
        self.pressed = None;
        self.space = None;
        self.outside_down = false;
        self.open = Some(id);
        self.opener = button;
        if self.modal(page) || self.keyboard {
            let first = (0..self.button_count(page)).find(|i| {
                page.behavior(self.source_button(*i)).overlay == Some(id) && self.tabbable(page, *i)
            });
            self.focus = first.or(button.filter(|_| !self.modal(page)));
        }
    }
    /// Apply the selected button's compiled command and record its application activation.
    fn activate(&mut self, page: &Page<'_>, button: usize) -> bool {
        if !self.eligible(page, button)
            || matches!(
                page.behavior(self.source_button(button)).command,
                Command::Range(_) | Command::TextInput
            )
        {
            return false;
        }
        self.activated = Some(button);
        match page.behavior(self.source_button(button)).command {
            Command::ToggleRow { group, slot } => {
                if let Some(key) = self
                    .collection
                    .as_ref()
                    .and_then(|c| c.owning_key(c.buttons.get(button)?.1, group))
                {
                    self.row_state.toggle(group, key, slot);
                    return true;
                }
            }
            Command::Toggle(slot) => {
                self.row_state.dirty = true;
                if let Some(i) = self.flipped.iter().position(|s| *s == slot) {
                    self.flipped.swap_remove(i);
                } else {
                    self.flipped.push(slot);
                }
                return true;
            }
            Command::Select(tab) => return self.select_tab(tab),
            Command::Show(id) => self.show(page, id, Some(button)),
            Command::Close(id) if self.is_open(id) => self.dismiss(),
            Command::Button => {
                if let Some(id) = page.controls.buttons[self.source_button(button)].target {
                    if self.is_open(id) {
                        self.dismiss()
                    } else {
                        self.show(page, id, Some(button))
                    }
                } else if page.behavior(self.source_button(button)).overlay.is_none()
                    && self.open.is_some()
                {
                    self.dismiss();
                    self.focus = Some(button)
                }
            }
            _ => (),
        }
        false
    }
    /// Apply an event to a legacy single page containing ordinary buttons and popovers.
    pub fn handle(&mut self, controls: &Controls, input: Input) -> bool {
        self.handle_page(&Page::new("", (0, 0), controls), input)
    }
    /// Apply an event to the generated page and report whether it needs a repaint.
    pub fn handle_page(&mut self, page: &Page<'_>, input: Input) -> bool {
        if let Some(layer) = self.top.as_mut() {
            // A host retaining the covered page may still forward a window-wide blur.
            return matches!(input, Input::Blur) && layer.blur();
        }
        if !matches!(input, Input::Vertical(_)) {
            self.focus_anchor = None;
        }
        self.activated = None;
        self.change = None;
        if matches!(input, Input::Blur) {
            self.text_pointer = None;
            self.compose_text("");
        }
        self.open_edits = (None, None);
        let before = self.visual_state();
        if let Some(moved) = self.scrollbar_input(input) {
            if moved {
                self.clear_clipped_region_focus(page);
            }
            self.hovered = self.pointer.and_then(|p| self.hit(page, p));
            return moved || before != self.visual_state();
        }
        let mut changed = false;
        match input {
            Input::PanAt { x, y, dx, dy } => {
                self.pointer = Some((x, y));
                changed = self.pan(dx, dy);
            }
            Input::ScrollAt { x, y, pixels } => {
                self.pointer = Some((x, y));
                changed = self.wheel(pixels);
            }
            Input::Scroll(pixels) => changed = self.wheel(pixels),
            Input::PageDown | Input::PageUp => changed = self.scroll_key(page, input),
            Input::Move(x, y) => {
                self.pointer = Some((x, y));
                changed = self.drag_range(page, x);
                if self.pressed.is_some() && self.pressed == self.focus && self.editing_text(page) {
                    self.text_pointer = Some((x, true));
                    changed = true;
                }
            }
            Input::Down(x, y) => {
                self.pointer = Some((x, y));
                self.pressed = self.hit(page, (x, y));
                if self.pressed.is_some() || !(self.trapped || self.modal(page)) {
                    self.focus = self.pressed;
                    self.keyboard = false;
                }
                self.text_pointer = self.editing_text(page).then_some((x, false));
                self.space = None;
                self.outside_down = !self.on_panel(page, (x, y));
                changed = self.drag_range(page, x);
            }
            Input::Up(x, y) => {
                self.pointer = Some((x, y));
                let hit = self.hit(page, (x, y));
                if self.pressed.is_some_and(|i| {
                    matches!(
                        page.behavior(self.source_button(i)).command,
                        Command::Range(_)
                    )
                }) {
                    changed = self.drag_range(page, x);
                    self.pressed = None;
                } else if let Some(b) = self.pressed.take().filter(|b| Some(*b) == hit) {
                    changed = self.activate(page, b)
                } else if self.outside_down
                    && !self.trapped
                    && !self.modal(page)
                    && !self.on_panel(page, (x, y))
                    && hit.is_none()
                {
                    self.dismiss();
                    self.focus = None
                }
                self.outside_down = false;
            }
            Input::Leave => self.pointer = None,
            Input::Blur => {
                self.thumb_grab = None;
                self.pointer = None;
                self.pressed = None;
                self.space = None;
                self.outside_down = false;
                self.keyboard = false;
            }
            Input::Tab(back) => {
                self.keyboard = true;
                self.space = None;
                let next = cycle(self.button_count(page), self.focus, back)
                    .find(|i| self.tabbable(page, *i));
                if self.virtual_wrap(back, next) {
                    self.focus_edge = Some(back);
                    self.focus = None;
                    changed = self.move_to_root_edge(back);
                } else {
                    self.focus = next;
                    changed = self.reveal_focus(page);
                }
            }
            Input::Arrow(_) | Input::Vertical(_) | Input::TabEdge(_) => {
                if let Some(f) = self.focus {
                    if let Command::Range(spec) = page.behavior(self.source_button(f)).command {
                        self.keyboard = true;
                        changed = self.edit_range(f, spec, |v| match input {
                            Input::Arrow(true) | Input::Vertical(false) => {
                                v.saturating_sub(spec.step)
                            }
                            Input::Arrow(false) | Input::Vertical(true) => {
                                v.saturating_add(spec.step)
                            }
                            Input::TabEdge(false) => spec.min,
                            Input::TabEdge(true) => spec.max,
                            _ => v,
                        });
                    } else if let Command::Select(current) =
                        page.behavior(self.source_button(f)).command
                    {
                        let (start, back) = match input {
                            Input::Arrow(back) => (Some(f), back),
                            Input::TabEdge(last) => (None, last),
                            _ => return false,
                        };
                        let target = cycle(self.button_count(page), start, back).find(|i| {
                            self.eligible(page,*i)
                                && matches!(page.behavior(self.source_button(*i)).command, Command::Select(t) if t.group == current.group)
                        });
                        if let Some(i) = target {
                            self.keyboard = true;
                            self.focus = Some(i);
                            changed = self.activate(page, i)
                        }
                    } else if self.directional && NavigationKey::from_input(input).is_some() {
                        changed = self.move_direction(page, input);
                    } else {
                        changed = self.scroll_key(page, input);
                    }
                } else if self.directional && NavigationKey::from_input(input).is_some() {
                    changed = self.move_direction(page, input);
                } else {
                    changed = self.scroll_key(page, input);
                }
            }
            Input::Enter => {
                self.keyboard = true;
                if let Some(i) = self.focus {
                    if matches!(
                        page.behavior(self.source_button(i)).command,
                        Command::TextInput
                    ) {
                        self.activated = Some(i);
                    } else {
                        changed = self.activate(page, i)
                    }
                }
            }
            Input::SpaceDown => {
                self.keyboard = true;
                self.space = self.focus;
            }
            Input::SpaceUp => {
                if let Some(i) = self.space.take().filter(|i| Some(*i) == self.focus) {
                    changed = self.activate(page, i)
                }
            }
            Input::Escape => self.dismiss(),
        }
        if changed {
            self.clear_clipped_region_focus(page);
        }
        self.hovered = self.pointer.and_then(|p| self.hit(page, p));
        if before.0 != self.open {
            self.open_edits = (before.0, self.open);
        }
        changed || before != self.visual_state()
    }

    /// Snapshot the visual interaction owners used to decide whether an input event needs a frame.
    fn visual_state(&self) -> (Option<&'static str>, [Option<usize>; 4]) {
        (
            self.open,
            [
                self.hovered,
                self.focus.filter(|_| self.keyboard),
                self.pressed,
                self.space,
            ],
        )
    }
}
