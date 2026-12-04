//! Build-time controls, tab and overlay components shared across independently built Rust apps.
use rustyui_build::ComponentSource;
/// Register this kit with Views::library in the consuming app's build script.
pub static COMPONENTS: &[ComponentSource] = rustyui_build::component_library!();

/// Start a conventional application build with the standard controls and optional additional kits.
pub fn views() -> rustyui_build::Views {
    rustyui_build::Views::new("views").library(COMPONENTS)
}

/// Compile the conventional views directory with the standard kit during a Cargo build.
pub fn build() -> Result<(), Box<dyn std::error::Error>> {
    views().build()
}
