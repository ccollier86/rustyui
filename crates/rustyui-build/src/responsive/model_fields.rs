//! Resolve typed model projections for responsive conditions, selection and progress.
use crate::each::{text_field, Each};
use roxmltree::Node;

/// A page or row property read by generated Rust.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Scalar {
    Text,
    Bool,
    Ratio,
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
    pub hidden: bool,
    pub inert: bool,
    pub chosen: Option<bool>,
}
impl Bindings {
    /// Resolve row scope once and distinguish literal HTML booleans from application properties.
    pub fn read(n: Node<'_, '_>, row: Option<&Each>) -> Result<Self, String> {
        let field = |attr| n.attribute(attr).map(|s| text_field(s, row)).transpose();
        let selected = n.attribute("aria-selected");
        Ok(Self {
            visible: field("data-if")?,
            disabled: field("data-disabled")?,
            selected: match selected {
                Some("true" | "false") | None => None,
                Some(s) => Some(text_field(s, row)?),
            },
            fill: field("data-fill")?,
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
        ]
        .into_iter()
        .filter_map(|(name, ty)| Some((name?, ty)))
    }
}
