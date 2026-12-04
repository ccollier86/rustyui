//! Parse component-private boolean declarations and allocate independent slots per expanded instance.
use super::{
    markup::Origin,
    props::{Arguments, Kind, Parameter, Value},
};
use crate::{binding, Diagnostic};
use std::collections::BTreeMap;

/// Validate initial values and prevent local state from shadowing a public prop.
pub(super) fn parse(
    spec: &str,
    props: &BTreeMap<String, Parameter>,
    at: &Origin,
) -> Result<BTreeMap<String, bool>, Diagnostic> {
    let mut flags = BTreeMap::new();
    for entry in spec.split_ascii_whitespace() {
        let (name, value) = entry
            .split_once('=')
            .ok_or_else(|| at.error("declare component state as name=true or name=false"))?;
        binding::name(name).map_err(|e| at.error(e))?;
        let initial = value
            .parse::<bool>()
            .map_err(|_| at.error(format!("state '{name}' requires true or false")))?;
        if props.contains_key(name) || flags.insert(name.into(), initial).is_some() {
            return Err(at.error(format!("duplicate prop or state name '{name}'")));
        }
    }
    Ok(flags)
}

/// Assign stable compile-time slots for this instance; forwarding a prop preserves the originating slot.
pub(super) fn mount(
    flags: &BTreeMap<String, bool>,
    next: &mut usize,
    args: &mut Arguments,
    depth: usize,
) {
    for (name, &initial) in flags {
        args.insert(
            name.clone(),
            (
                Kind::Bool,
                Value::Local(format!(
                    "{}{}:{initial}",
                    match depth {
                        0 => String::new(),
                        1 => "r".into(),
                        d => format!("r{d}/"),
                    },
                    *next
                )),
            ),
        );
        *next += 1;
    }
}
