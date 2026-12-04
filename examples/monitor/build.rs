//! Compile the composed Signal Desk page or the original independent comparison section.
/// Build the selected view and surface compiler diagnostics through Cargo.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo::rerun-if-changed=build.rs");
    if std::env::var_os("CARGO_FEATURE_HANDWRITTEN").is_some() {
        return Ok(());
    }
    if std::env::var_os("CARGO_FEATURE_SECTION").is_some() {
        return rustyui_build::compile_screen("reference/stereo.html", Some("stereo"));
    }
    if std::env::var_os("CARGO_FEATURE_VERIFY_COMPOSITION").is_some() {
        rustyui_build::compile_screen("ui/midnight.html", None)?;
    }
    rustyui_build::Views::new("views")
        .library(rustyui_kit::COMPONENTS)
        .build()
}
