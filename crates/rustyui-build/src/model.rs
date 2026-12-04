//! Typed build-time component model shared by validation and Rust emission.
use crate::css_value::Style;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Prop {
    Text,
    Image,
    Percent,
    Flag,
}

#[derive(Debug)]
pub(crate) enum Caption {
    Literal(String),
    Field(String),
}

pub(crate) enum Widget {
    Image { field: String, alt: Caption },
    Text(Caption),
    Progress(String),
    Button { caption: Caption, event: String },
}

pub(crate) struct Child {
    pub widget: Widget,
    pub condition: Option<String>,
    pub style: Style,
}

#[derive(Default)]
pub(crate) struct Component {
    pub style: Style,
    pub children: Vec<Child>,
    pub props: BTreeMap<String, Prop>,
    pub events: BTreeSet<String>,
}
