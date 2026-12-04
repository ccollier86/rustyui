//! Export every HTML component in the studio kit at Cargo build time.
/// Track added, renamed and removed templates and generate the public component inventory.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    rustyui_build::export_components("components")
}
