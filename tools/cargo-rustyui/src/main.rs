//! Dispatch the Cargo subcommand for creating projects and inspecting native view output.
mod project;
mod scaffold;
use std::{env, error::Error, path::Path, process::ExitCode};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
const USAGE: &str =
    "cargo rustyui new <directory> [--fixed | --responsive] [--library <RustyUI checkout>]
cargo rustyui new-kit <directory> [--library <RustyUI checkout>]
cargo rustyui check|list [-p package]
cargo rustyui preview [view] [-p package] [--open]
cargo rustyui source [view] [-p package]

New apps and kits use a pinned RustyUI revision from GitHub. Pass --library PATH
while developing RustyUI to use packages from a local checkout.";

/// Parse a direct binary invocation or Cargo's leading subcommand name and carry out the request.
fn run() -> Result<()> {
    let mut args = env::args().skip(1).peekable();
    if args.peek().is_some_and(|s| s == "rustyui") {
        args.next();
    }
    let command = args.next().unwrap_or_else(|| "--help".into());
    if matches!(command.as_str(), "--help" | "-h" | "help") {
        println!("{USAGE}");
        return Ok(());
    }
    let mut package = None;
    let mut library = None;
    let mut open = false;
    let mut scaffold_kind = None;
    let mut value = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-p" | "--package" if package.is_none() => {
                package = Some(args.next().ok_or("expected a package name")?)
            }
            "--library" if library.is_none() => {
                library = Some(args.next().ok_or("expected the RustyUI checkout path")?)
            }
            "--open" if !open => open = true,
            "--fixed" | "--responsive" if scaffold_kind.is_none() && command == "new" => {
                scaffold_kind = Some(if arg == "--fixed" {
                    scaffold::Kind::Fixed
                } else {
                    scaffold::Kind::Responsive
                });
            }
            s if !s.starts_with('-') && value.is_none() => value = Some(arg),
            _ => return Err(format!("unexpected argument '{arg}'\n{USAGE}").into()),
        }
    }
    if matches!(command.as_str(), "new" | "new-kit") && !open && package.is_none() {
        return scaffold::create(
            Path::new(&value.ok_or("expected a new directory name")?),
            library.as_deref().map(Path::new),
            if command == "new-kit" {
                scaffold::Kind::Kit
            } else {
                scaffold_kind.unwrap_or(scaffold::Kind::Responsive)
            },
        );
    }
    if library.is_some() || (open && command != "preview") {
        return Err(USAGE.into());
    }
    if !matches!(command.as_str(), "list" | "check" | "source" | "preview")
        || (matches!(command.as_str(), "list" | "check") && value.is_some())
    {
        return Err(USAGE.into());
    }
    let project = project::Output::build(package.as_deref())?;
    if command == "check" || command == "list" {
        println!("{}", project.names.join("\n"));
        return Ok(());
    }
    let file = project.file(
        value.as_deref(),
        if command == "preview" { "html" } else { "rs" },
    )?;
    println!("{}", file.display());
    if open {
        project::open_preview(&file)?
    }
    Ok(())
}
/// Display a concise actionable error and propagate failure to the shell.
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
