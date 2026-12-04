//! Select an application or kit scaffold and provide the fixed-layout counter template.
mod dependency;
mod kit;
mod output;
mod responsive;
use super::Result;
use dependency::Source;
use std::path::Path;
const RELEASE_PROFILE: &str = include_str!("../templates/app-release.toml");
const BUILD: &str = include_str!("../../../examples/counter/build.rs");
const MAIN: &str = include_str!("../../../examples/counter/src/main.rs");
const TESTS: &str = include_str!("../../../examples/counter/src/tests.rs");
const VIEW: &str = include_str!("../../../examples/counter/views/home.html");
const THEME: &str = include_str!("../../../examples/counter/views/theme.css");

pub(super) enum Kind {
    Fixed,
    Responsive,
    Kit,
}

/// Write a runnable project into a new directory, cleaning just the files created if a write fails.
pub(super) fn create(dest: &Path, checkout: Option<&Path>, kind: Kind) -> Result<()> {
    let name = dest
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("expected a new package directory")?;
    if !name.starts_with(|c: char| c.is_ascii_lowercase())
        || !name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
    {
        return Err("choose a package name starting with a lowercase letter and using letters, digits, - or _".into());
    }
    let source = Source::new(checkout)?;
    match kind {
        Kind::Kit => return kit::create(dest, name, &source),
        Kind::Responsive => return responsive::create(dest, name, &source),
        Kind::Fixed => {}
    }
    let manifest = format!(
        include_str!("../templates/fixed.toml.in"),
        name = name,
        host = source.dependency("rustyui-sdl2")?,
        builtin = source.dependency("rustyui-kit")?,
        profile = RELEASE_PROFILE,
    );
    output::write(
        dest,
        &["src", "views"],
        &[
            ("Cargo.toml", manifest.as_str()),
            ("build.rs", BUILD),
            ("src/main.rs", MAIN),
            ("src/tests.rs", TESTS),
            ("views/home.html", VIEW),
            ("views/theme.css", THEME),
            (".gitignore", "# Local Cargo build output.\n/target/\n"),
        ],
    )?;
    println!(
        "Created {}. Run cargo run in that directory.",
        dest.display()
    );
    Ok(())
}
