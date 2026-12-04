//! Check HTML range inputs and generate typed Rust edits for their application-owned values.
use crate::binding;
use roxmltree::Node;

pub(crate) struct Slider<'a> {
    pub field: &'a str,
    pub spec: String,
    pub initial: i32,
}

/// Read a whole-number slider whose step grid includes both endpoints.
pub(crate) fn read<'a>(n: Node<'a, '_>, bounds: [i32; 4]) -> Result<Slider<'a>, String> {
    if bounds[2] <= 12 || bounds[3] < 18 {
        return Err("a range needs width greater than 12rem and height of at least 18rem".into());
    }
    definition(n)
}
/// Validate the stepped numeric model independently of the host layout mode.
pub(crate) fn definition<'a>(n: Node<'a, '_>) -> Result<Slider<'a>, String> {
    if n.attribute("type") != Some("range") {
        return Err("supported input type is range".into());
    }
    if n.children()
        .any(|c| c.is_element() || c.is_text() && !c.text().unwrap_or("").trim().is_empty())
        || n.ancestors().skip(1).any(|a| a.has_tag_name("button"))
    {
        return Err("use a childless range input outside a button".into());
    }
    if n.attribute("aria-label").unwrap_or("").trim().is_empty() {
        return Err("a range requires an accessible name in aria-label".into());
    }
    let integer = |attr: &str, default: i32| -> Result<i32, String> {
        n.attribute(attr).map_or(Ok(default), |s| {
            s.parse::<i32>()
                .map_err(|_| format!("range {attr} requires a whole number"))
        })
    };
    let min = integer("min", 0)?;
    let max = integer("max", 100)?;
    let step = integer("step", 1)?;
    let width = i64::from(max) - i64::from(min);
    if width <= 0 || step <= 0 || width % i64::from(step) != 0 {
        return Err("a range requires min < max and a positive step dividing the interval".into());
    }
    let midpoint = i64::from(min) + (width / i64::from(step) + 1) / 2 * i64::from(step);
    let initial = integer("value", midpoint as i32)?;
    if !(min..=max).contains(&initial)
        || (i64::from(initial) - i64::from(min)) % i64::from(step) != 0
    {
        return Err("range value must lie on a step between min and max".into());
    }
    let field = binding::name(
        n.attribute("data-value")
            .ok_or("a range requires data-value naming its Rust field")?,
    )?;
    Ok(Slider {
        field,
        spec: format!(
            "rustyui_canvas::Range {{ min: {min}, max: {max}, step: {step}, initial: {initial} }}"
        ),
        initial,
    })
}
