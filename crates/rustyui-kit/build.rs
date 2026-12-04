//! Discover the standard component kit shipped with RustyUI.
/// Embed the public tags and track folder changes for consuming Cargo builds.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    rustyui_build::export_components("components")
}
