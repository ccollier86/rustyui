//! Scaffold a standalone component library from the same template used by the Cue Library application.
use super::output;
use crate::Result;
use std::path::Path;

pub(super) const BUILD: &str = include_str!("../../../../examples/studio-kit/build.rs");
pub(super) const LIB: &str = include_str!("../../../../examples/studio-kit/src/lib.rs");
pub(super) const CARD: &str =
    include_str!("../../../../examples/studio-kit/components/action-card.html");

/// Create an independent Cargo library whose exported components are discovered by filename at build time.
pub(super) fn create(dest: &Path, name: &str, checkout: &Path) -> Result<()> {
    let manifest = manifest(name, checkout)?;
    output::write(
        dest,
        &["src", "components"],
        &[
            ("Cargo.toml", &manifest),
            ("build.rs", BUILD),
            ("src/lib.rs", LIB),
            ("components/action-card.html", CARD),
            (".gitignore", "# Local Cargo output.\n/target/\n"),
        ],
    )?;
    println!(
        "Created {}. Add HTML templates under components/ to export more tags.",
        dest.display()
    );
    Ok(())
}

/// Describe a standalone Cargo kit whose template files ship with its library and build script.
pub(super) fn manifest(name: &str, checkout: &Path) -> Result<String> {
    let compiler = checkout.join("crates/rustyui-build");
    if !compiler.join("Cargo.toml").is_file() {
        return Err(format!("missing RustyUI compiler in {}", checkout.display()).into());
    }
    let path = serde_json::to_string(compiler.to_str().ok_or("checkout path requires UTF-8")?)?;
    let manifest = format!("# Reusable HTML components for native Rust applications.\n[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\nrust-version = \"1.88\"\ninclude = [\"src/**\",\"components/**\",\"build.rs\",\"Cargo.toml\"]\n\n[workspace]\n\n[dependencies]\nrustyui-build = {{ path = {path} }}\n\n[build-dependencies]\nrustyui-build = {{ path = {path} }}\n");
    Ok(manifest)
}
