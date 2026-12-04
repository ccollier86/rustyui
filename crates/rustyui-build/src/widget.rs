//! Lower typed element styles to native egui widget expressions.
use crate::{
    binding::rust_name,
    css_value::{Style, Value},
    model::{Caption, Widget},
};

/// Resolve a text operand to safe generated Rust. Literal escaping is performed by Rust itself.
fn caption(value: &Caption) -> String {
    match value {
        Caption::Literal(s) => format!("{s:?}"),
        Caption::Field(f) => format!("props.{}", rust_name(f)),
    }
}

/// Read a validated absolute length.
pub(crate) fn px(style: &Style, key: &str) -> Option<u16> {
    match style.get(key)? {
        Value::Pixels(v) => Some(*v),
        _ => None,
    }
}

/// Render a compile-time RGB constant as an ordinary egui color constructor.
pub(crate) fn color(style: &Style, key: &str) -> Option<String> {
    match style.get(key)? {
        Value::Color([r, g, b]) => Some(format!("egui::Color32::from_rgb({r}, {g}, {b})")),
        _ => None,
    }
}

/// Emit only builder calls requested by source declarations.
pub(crate) fn builder(mut expr: String, calls: &[(&str, Option<String>)]) -> String {
    for (method, arg) in calls {
        if let Some(value) = arg {
            expr.push_str(&format!(".{method}({value})"));
        }
    }
    expr
}

/// Lower the text styling shared by a label and a button caption.
fn rich(value: &Caption, style: &Style) -> String {
    builder(
        format!("egui::RichText::new({})", caption(value)),
        &[
            ("size", px(style, "font-size").map(|n| format!("{n}.0"))),
            ("color", color(style, "color")),
        ],
    )
}

/// Generate one native widget expression at its source position.
pub(crate) fn widget(w: &Widget, s: &Style) -> String {
    match w {
        Widget::Image { field, alt } => {
            let field = rust_name(field);
            let width = px(s, "width").expect("validated image width");
            let height = px(s, "height").expect("validated image height");
            let expr = builder(
                format!(
                    "egui::Image::from_texture((props.{field}, egui::vec2({width}.0, {height}.0)))"
                ),
                &[
                    ("alt_text", Some(caption(alt))),
                    (
                        "corner_radius",
                        px(s, "border-radius").map(|n| format!("{n}u8")),
                    ),
                ],
            );
            format!("ui.add({expr});")
        }
        Widget::Text(text) => format!("ui.label({});", rich(text, s)),
        Widget::Progress(field) => {
            let field = rust_name(field);
            let expr = builder(
                format!("egui::ProgressBar::new(f32::from(props.{field}.min(100)) / 100.0)"),
                &[
                    ("desired_width", px(s, "width").map(|n| format!("{n}.0"))),
                    ("desired_height", px(s, "height").map(|n| format!("{n}.0"))),
                    ("fill", color(s, "accent-color")),
                ],
            );
            format!("ui.add({expr});")
        }
        Widget::Button { caption, event } => {
            let expr = builder(
                format!("egui::Button::new({})", rich(caption, s)),
                &[("fill", color(s, "background-color"))],
            );
            format!("if ui.add({expr}).clicked() {{ event = Some(Event::{event}); }}")
        }
    }
}
