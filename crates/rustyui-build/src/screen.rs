//! Compile a fixed-coordinate presentation or a named section into direct native paint calls.
use crate::{screen_document, Diagnostic};
use roxmltree::Document;
use std::{env, fs, path::Path};

/// Compile a browser-openable HTML document to `OUT_DIR/<stem>.rs`. A section ID selects a cropped view.
pub fn compile_screen(
    path: impl AsRef<Path>,
    section: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    let path = path.as_ref();
    println!("cargo::rerun-if-changed={}", path.display());
    let source = super::read(path)?;
    let rust = translate_screen(path, &source, section)?;
    let out = env::var_os("OUT_DIR").ok_or("compile_screen requires Cargo's OUT_DIR")?;
    let target = Path::new(&out)
        .join(path.file_name().ok_or("expected a component filename")?)
        .with_extension("rs");
    fs::write(&target, rust).map_err(|e| format!("{}: {e}", target.display()))?;
    Ok(())
}

/// Translate a fixed screen or selected section without file I/O. All coordinate resolution occurs here.
pub fn translate_screen(
    path: &Path,
    source: &str,
    section: Option<&str>,
) -> Result<String, Diagnostic> {
    // Keep byte positions stable while allowing the inert HTML5 doctype and rejecting DTDs.
    let xml = source.replacen("<!DOCTYPE html>", "               ", 1);
    let doc = Document::parse(&xml).map_err(|e| {
        Diagnostic::new(
            path,
            e.pos().row as usize,
            e.pos().col as usize,
            e.to_string(),
        )
    })?;
    let parts = screen_document::parts(path, source, doc.root_element())?;
    let main = parts.main;
    crate::screen_lowering::generate(
        path,
        source,
        main,
        parts.title,
        parts.rules,
        parts.viewport,
        section,
    )
}
