//! Resolve a literal prefix and suffix around one scoped text binding during component expansion.
use super::{
    markup::{Child, Element},
    props::{Kind, Value},
    scope::Scope,
};
use crate::Diagnostic;

pub(super) struct Label {
    prefix: String,
    value: Value,
    suffix: String,
}
impl Label {
    /// Recognize mixed leaf text, validate its one placeholder, and resolve it in the author's scope.
    pub fn read(element: &Element, scope: &Scope) -> Result<Option<Self>, Diagnostic> {
        let [Child::Text(raw)] = element.children.as_slice() else {
            return Ok(None);
        };
        if !raw.contains('{') {
            return Ok(None);
        }
        let text = raw.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
        let Some((prefix, rest)) = text.split_once('{') else {
            return Ok(None);
        };
        let invalid = || {
            element
                .origin
                .error("responsive label text accepts one {field} with optional literal text")
        };
        let (field, suffix) = rest.split_once('}').ok_or_else(invalid)?;
        if prefix.contains('}') || field.contains('{') || suffix.contains(['{', '}']) {
            return Err(invalid());
        }
        if prefix.is_empty() && suffix.is_empty() {
            return Ok(None);
        }
        let value = scope.argument(&format!("{{{field}}}"), Kind::Text, &element.origin)?;
        Ok(Some(Self {
            prefix: prefix.into(),
            value,
            suffix: suffix.into(),
        }))
    }

    /// Fold literal component props and keep the affixes and binding for a dynamic label and its preview.
    pub fn apply(self, element: &mut Element) -> Result<(), Diagnostic> {
        let text = match self.value {
            Value::Literal(value) => format!("{}{value}{}", self.prefix, self.suffix),
            Value::Missing => format!("{}{}", self.prefix, self.suffix),
            Value::Binding(field) => {
                let fallback = format!("{}{}", self.prefix, self.suffix);
                element.attrs.insert("data-text".into(), field);
                element.attrs.insert("data-rui-prefix".into(), self.prefix);
                element.attrs.insert("data-rui-suffix".into(), self.suffix);
                fallback
            }
            Value::Local(_) => {
                return Err(element
                    .origin
                    .error("a boolean flag cannot supply label text"))
            }
        };
        element.children = vec![Child::Text(text)];
        Ok(())
    }
}
