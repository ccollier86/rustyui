//! Bind a background directory scan to a resizable native view of an application-owned folder model.
use rustyui_sdl2::Update;
use std::path::PathBuf;
rustyui_sdl2::views!();
use views::files as view;
#[path = "files/model.rs"]
mod model;
#[path = "files/scan.rs"]
mod scan;
#[cfg(test)]
#[path = "files/tests.rs"]
mod tests;

/// Open the supplied folder or show the current working directory; keep I/O outside the draw callback.
fn main() -> Result<(), String> {
    let path = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    rustyui_sdl2::run_frontend(
        model::Folder::new(path),
        |_| views::Route::Files,
        |_| None,
        |m, sender| {
            m.sender = Some(sender);
            m.refresh();
            Ok(())
        },
        |m, event| match event {
            Update::Message(snapshot) => m.finish(snapshot),
            Update::Input(e) => e.action(view::action).is_some_and(|a| m.apply(a)),
        },
        |m, state, painter| {
            view::paint_with_props(
                painter,
                state,
                &view::Props {
                    files: &m.rows,
                    status: Some(&m.status),
                    selection: Some(m.selection()),
                },
            )
        },
    )
}
