//! Scaffold a standalone component library from the same template used by the Cue Library application.
use super::{dependency::Source, output};
use crate::Result;
use std::path::Path;

pub(super) const BUILD: &str = include_str!("../../../../examples/studio-kit/build.rs");
pub(super) const LIB: &str = include_str!("../../../../examples/studio-kit/src/lib.rs");
pub(super) const CARD: &str =
    include_str!("../../../../examples/studio-kit/components/action-card.html");

/// Create an independent Cargo library whose exported components are discovered by filename at build time.
pub(super) fn create(dest: &Path, name: &str, source: &Source) -> Result<()> {
    let manifest = manifest(name, source)?;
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
pub(super) fn manifest(name: &str, source: &Source) -> Result<String> {
    Ok(format!(
        include_str!("../../templates/kit.toml.in"),
        name = name,
        compiler = source.dependency("rustyui-build")?,
    ))
}
