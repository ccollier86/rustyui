//! Compile the responsive cue page and its reusable selection cards.
/// Compile all views and report authored file locations through Cargo.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    rustyui_kit::views().library(studio_kit::COMPONENTS).build()
}
