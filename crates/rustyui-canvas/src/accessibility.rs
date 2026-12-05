//! Expose native control semantics to embedding hosts without selecting an OS accessibility backend.
use crate::Activation;
/// Native role of an interactive leaf.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ControlRole {
    /// Activatable button or disclosure.
    Button,
    /// Tab controlling a panel.
    Tab,
    /// Stepped numerical input.
    Slider,
    /// Single-line text entry or search field.
    TextInput,
}
/// Host accessibility information for a mounted control in the active page.
pub struct AccessibleControl {
    /// Stable authored control and optional application row key.
    pub target: Activation,
    /// Authored accessible name or literal button text.
    pub label: &'static str,
    /// Model text field supplying the name when the button has a bound label.
    pub label_field: Option<&'static str>,
    /// Interactive role supplied by this control.
    pub role: ControlRole,
    /// Logical bounds in the viewport. Responsive controls are clipped to the window and enclosing scroll panes.
    pub bounds: [i32; 4],
    /// Whether the control accepts input.
    pub enabled: bool,
    /// Selection reported by a tab or model-owned responsive control.
    pub selected: Option<bool>,
    /// Whether the control currently has keyboard or pointer focus.
    pub focused: bool,
    /// Current range value for a slider.
    pub value: Option<i32>,
}
