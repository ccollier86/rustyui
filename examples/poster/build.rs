//! Generate the poster module as part of a normal Cargo build.
use std::process::ExitCode;

/// Translate the component or surface a located compiler error to Cargo.
fn main() -> ExitCode {
    println!("cargo::rerun-if-changed=build.rs");
    if std::env::var_os("CARGO_FEATURE_HANDWRITTEN").is_some() {
        return ExitCode::SUCCESS;
    }
    match rustyui_build::compile("ui/poster.html") {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
