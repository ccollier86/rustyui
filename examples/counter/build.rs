//! Compile this app's views with the independently packaged UI kit.
/// Surface authoring diagnostics directly from Cargo.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    rustyui_kit::build()
}
