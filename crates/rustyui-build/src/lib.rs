//! Compile HTML components and views into native Rust for a canvas or egui host.
#![deny(missing_docs)]

mod accessibility;
mod binding;
mod cascade;
mod components;
mod css_value;
mod diagnostic;
mod each;
mod emit;
mod markup;
mod model;
mod project;
mod responsive;
mod screen;
mod screen_cascade;
mod screen_conditions;
mod screen_controls;
mod screen_crop;
mod screen_document;
mod screen_edits;
mod screen_flow;
mod screen_lowering;
mod screen_output;
mod screen_range;
mod screen_style;
mod screen_viewport;
mod screen_widgets;
mod stylesheet;
mod svg_art;
mod widget;

use std::{env, fs, path::Path};

pub use diagnostic::Diagnostic;
pub use project::{export_components, ComponentSource, Views};
pub use screen::{compile_screen, translate_screen};

/// Translate an in-memory component and its sibling stylesheet. Paths label diagnostics.
pub fn translate(
    html_path: &Path,
    html: &str,
    css_path: &Path,
    css: &str,
) -> Result<String, Diagnostic> {
    let rules = stylesheet::parse(css_path, css)?;
    let card = markup::parse(html_path, html, &rules)?;
    Ok(emit::component(&card))
}

/// Read a component and its same-stem CSS, track both for Cargo, and write `OUT_DIR/<stem>.rs`.
/// Returns a located diagnostic for invalid source and a path-bearing error for failed I/O.
pub fn compile(path: impl AsRef<Path>) -> Result<(), Box<dyn std::error::Error>> {
    let html = path.as_ref();
    let css = html.with_extension("css");
    for input in [html, &css] {
        println!("cargo::rerun-if-changed={}", input.display());
    }
    let generated = translate(html, &read(html)?, &css, &read(&css)?)?;
    let out = env::var_os("OUT_DIR").ok_or("compile() requires Cargo's OUT_DIR")?;
    let file = html
        .file_name()
        .ok_or("component path requires a filename")?;
    let target = Path::new(&out).join(file).with_extension("rs");
    fs::write(&target, generated).map_err(|e| format!("{}: {e}", target.display()))?;
    Ok(())
}

/// Read UTF-8 and attach the original input path to filesystem errors.
fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}
