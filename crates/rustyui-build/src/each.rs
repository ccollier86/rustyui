//! Parse the author-facing keyed iteration declaration shared by component expansion and native lowering.
use crate::binding;

pub(crate) struct Each {
    pub list: String,
    pub alias: String,
    pub key: String,
}
impl Each {
    /// Validate a list name, local row alias and stable key projection at the declaration site.
    pub fn parse(each: &str, key: &str) -> Result<Self, String> {
        let mut words = each.split_ascii_whitespace();
        let list = words.next().unwrap_or("");
        if words.next() != Some("as") {
            return Err("use each=\"tracks as track\" with key=\"track.id\"".into());
        }
        let alias = words.next().unwrap_or("");
        if words.next().is_some() {
            return Err("each expects a collection and one row alias".into());
        }
        for part in list.split('.') {
            binding::name(part)?;
        }
        binding::name(alias)?;
        let (owner, field) = key
            .split_once('.')
            .ok_or_else(|| format!("key must name a field on {alias}, such as {alias}.id"))?;
        if owner != alias {
            return Err(format!("key must name a field on {alias}"));
        }
        Ok(Self {
            list: list.into(),
            alias: alias.into(),
            key: binding::name(field)?.into(),
        })
    }
}

/// Validate a text projection in its enclosing row or resolve a page-level field.
pub(crate) fn text_field(raw: &str, row: Option<&Each>) -> Result<String, String> {
    let Some((owner, field)) = raw.split_once('.') else {
        return Ok(binding::rust_name(binding::name(raw)?));
    };
    let row = row
        .filter(|r| r.alias == owner)
        .ok_or_else(|| format!("unknown row alias '{owner}'"))?;
    if row.key == field {
        return Err(format!(
            "row key '{field}' is numeric; supply a text field for its displayed label"
        ));
    }
    Ok(format!(
        "{owner}.{}",
        binding::rust_name(binding::name(field)?)
    ))
}
