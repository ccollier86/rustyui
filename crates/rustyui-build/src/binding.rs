//! Validate public names and infer the Rust type required by each binding site.
use crate::model::{Caption, Component, Prop};

/// Accept lowercase ASCII words separated by underscores, suitable for raw Rust identifiers.
pub(crate) fn name(input: &str) -> Result<&str, String> {
    if matches!(input, "self" | "super" | "crate")
        || !input
            .split('_')
            .all(|word| !word.is_empty() && word.bytes().all(|b| b.is_ascii_lowercase()))
    {
        return Err(format!(
            "invalid name '{input}'; use lowercase words separated by underscores"
        ));
    }
    Ok(input)
}

/// Record a prop use and reject incompatible types before emitting Rust.
pub(crate) fn register(card: &mut Component, field: &str, kind: Prop) -> Result<String, String> {
    let field = name(field)?;
    if card
        .props
        .insert(field.to_owned(), kind)
        .is_some_and(|old| old != kind)
    {
        return Err(format!("'{field}' is used with incompatible prop types"));
    }
    Ok(field.to_owned())
}

/// Require a single named binding in braces at a typed value site.
pub(crate) fn field(card: &mut Component, value: &str, kind: Prop) -> Result<String, String> {
    let inner = value
        .strip_prefix('{')
        .and_then(|s| s.strip_suffix('}'))
        .ok_or_else(|| format!("expected a prop binding in braces, found '{value}'"))?;
    register(card, inner, kind)
}

/// Accept either literal single-line text or one whole-text binding.
pub(crate) fn caption(card: &mut Component, value: &str) -> Result<Caption, String> {
    let value = value.trim();
    if value.is_empty() || value.contains(['\r', '\n']) {
        return Err("expected nonempty single-line text".to_owned());
    }
    if value.contains(['{', '}']) {
        return field(card, value, Prop::Text).map(Caption::Field);
    }
    Ok(Caption::Literal(value.to_owned()))
}

/// Map validated snake case event names to Rust enum variants.
pub(crate) fn variant(input: &str) -> Result<String, String> {
    let name = name(input)?;
    let mut result = String::new();
    for word in name.split('_') {
        result.push_str(&word[..1].to_ascii_uppercase());
        result.push_str(&word[1..]);
    }
    if result == "Self" {
        return Err("'Self' is reserved in Rust".into());
    }
    Ok(result)
}

/// Preserve ordinary field names and escape Rust keywords used by the author.
pub(crate) fn rust_name(name: &str) -> String {
    match name {
        "as" | "async" | "await" | "abstract" | "become" | "box" | "break" | "const"
        | "continue" | "do" | "dyn" | "else" | "enum" | "extern" | "false" | "final" | "fn"
        | "for" | "gen" | "if" | "impl" | "in" | "let" | "loop" | "macro" | "match" | "mod"
        | "move" | "mut" | "override" | "priv" | "pub" | "ref" | "return" | "static" | "struct"
        | "trait" | "true" | "try" | "type" | "typeof" | "unsafe" | "unsized" | "use"
        | "virtual" | "where" | "while" | "yield" => format!("r#{name}"),
        _ => name.to_owned(),
    }
}
