//! Describe a compiled page and its interactive layers without coupling it to a window system.
use crate::Controls;

/// Generated native layout function. Rectangles are in document order and logical window pixels.
pub type Reflow = fn((u32, u32)) -> Result<crate::PageGeometry, String>;

/// Static metadata for a native page. A routed host switches painting and hit testing together.
pub struct Page<'a> {
    /// Window title authored on the page.
    pub title: &'a str,
    /// Logical canvas dimensions.
    pub size: (u32, u32),
    /// Button geometry and overlay bounds.
    pub controls: &'a Controls,
    /// Context for each button, in the same order as controls.buttons. Empty for simple pages.
    pub behaviors: &'a [Behavior],
    /// IDs of modal overlays, including drawers.
    pub modals: &'a [&'static str],
    /// Native layout for a resizable page, when its window determines the geometry.
    pub reflow: Option<Reflow>,
    /// Node indexes for responsive button rectangles in keyboard order.
    pub button_nodes: &'a [usize],
}
impl<'a> Page<'a> {
    /// Describe a single legacy screen with ordinary buttons and auto popovers.
    pub const fn new(title: &'a str, size: (u32, u32), controls: &'a Controls) -> Self {
        Self {
            title,
            size,
            controls,
            behaviors: &[],
            modals: &[],
            reflow: None,
            button_nodes: &[],
        }
    }
    /// Look up a compiled button's optional layer and command.
    pub(crate) fn behavior(&self, index: usize) -> Behavior {
        self.behaviors.get(index).copied().unwrap_or_default()
    }
}
/// One tab and the content panel it selects.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Tab {
    /// ID of the tablist.
    pub group: &'static str,
    /// ID of the corresponding tabpanel.
    pub panel: &'static str,
    /// Whether the panel starts selected.
    pub initial: bool,
}
/// Native behavior in addition to an optional application action.
#[derive(Default, Clone, Copy)]
pub enum Command {
    /// An ordinary action or a standard popover toggle.
    #[default]
    Button,
    /// Flip the private boolean slot of this component instance.
    Toggle(usize),
    /// Toggle a declaration owned by the activated record of a repeated block.
    ToggleRow {
        /// Repeated block index.
        group: usize,
        /// Private state slot.
        slot: usize,
    },
    /// Open the named modal.
    Show(&'static str),
    /// Close the named modal.
    Close(&'static str),
    /// Select a panel in a tablist.
    Select(Tab),
    /// Adjust the associated whole-number field with pointer or keyboard input.
    Range(crate::Range),
    /// Edit a single-line, application-owned text field.
    TextInput,
}
/// Context required for hit testing and keyboard navigation on an interactive page.
#[derive(Default, Clone, Copy)]
pub struct Behavior {
    /// Owning popover or modal, when the button is inside one.
    pub overlay: Option<&'static str>,
    /// Owning tab panel, when its contents include a button.
    pub within_tab: Option<Tab>,
    /// Command performed by this button.
    pub command: Command,
}

impl Behavior {
    /// Plain button used in a static table alongside more specialized controls.
    pub const PLAIN: Self = Self {
        overlay: None,
        within_tab: None,
        command: Command::Button,
    };
}
