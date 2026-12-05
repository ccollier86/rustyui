//! Resolve typed model projections for responsive conditions, selection and progress.

use roxmltree::Node;

/// A page or row property read by generated Rust.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Scalar {
    Text,
    Bool,
    Ratio,
    Rect,
    Number,
}
impl Scalar {
    /// Return the Rust type for a generated method or borrowed field.
    pub fn ty(self, lifetime: bool) -> &'static str {
        match self {
            Self::Text if lifetime => "&'a str",
            Self::Text => "&str",
            Self::Bool => "bool",
            Self::Ratio => "f32",
            Self::Rect => "[i32;4]",
            Self::Number => "i32",
        }
    }
}

/// Model reads used at layout, input and paint time.
#[derive(Default)]
pub(super) struct Bindings {
    pub visible: Option<String>,
    pub disabled: Option<String>,
    pub selected: Option<String>,
    pub fill: Option<String>,
    pub region: Option<String>,
    pub hidden: bool,
    pub inert: bool,
    pub chosen: Option<bool>,
}
impl Bindings {
    /// Resolve row scope once and distinguish literal HTML booleans from application properties.
    pub fn read(
        n: Node<'_, '_>,
        resolve: impl Fn(&str) -> Result<String, String>,
    ) -> Result<Self, String> {
        let field = |attr| n.attribute(attr).map(&resolve).transpose();
        let selected = n.attribute("aria-selected");
        Ok(Self {
            visible: field("data-if")?,
            disabled: field("data-disabled")?,
            selected: match selected {
                Some("true" | "false") | None => None,
                Some(s) => Some(resolve(s)?),
            },
            fill: field("data-fill")?,
            region: field("data-region")?,
            hidden: n.has_attribute("hidden"),
            inert: n.has_attribute("disabled"),
            chosen: selected.and_then(|value| value.parse().ok()),
        })
    }
    /// Indicate whether this box requires the model-aware page entry point.
    pub fn used(&self) -> bool {
        self.hidden || self.inert || self.chosen.is_some() || self.fields().next().is_some()
    }
    /// Visit typed projections without allocating a per-node field list.
    pub fn fields(&self) -> impl Iterator<Item = (&str, Scalar)> {
        [
            (self.visible.as_deref(), Scalar::Bool),
            (self.disabled.as_deref(), Scalar::Bool),
            (self.selected.as_deref(), Scalar::Bool),
            (self.fill.as_deref(), Scalar::Ratio),
            (self.region.as_deref(), Scalar::Rect),
        ]
        .into_iter()
        .filter_map(|(name, ty)| Some((name?, ty)))
    }
}
