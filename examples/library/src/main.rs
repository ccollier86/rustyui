//! Drive an HTML-authored responsive cue library with a native Rust selection.
use rustyui_sdl2::{canvas, AppEvent};
rustyui_sdl2::views!();
use views::library;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod window_test;

/// Apply a generated selection action and repaint only when the selected cue changes.
fn update(selected: &mut &'static str, event: AppEvent<'_>) -> bool {
    let next = match event.action(library::action) {
        Some(library::Action::Transit) => "Midnight Transit",
        Some(library::Action::Still) => "Still Air",
        Some(library::Action::ReturnCue) => "Long Return",
        None => return false,
    };
    let changed = *selected != next;
    *selected = next;
    changed
}
/// Borrow the selected cue title while painting using the current window's native box geometry.
fn draw(
    selected: &str,
    state: &canvas::Interaction,
    p: &mut impl canvas::Painter,
) -> Result<(), String> {
    library::paint_with_props(
        p,
        state,
        &library::Props {
            selected: Some(selected),
        },
    )
}
/// Open the resizable application or output its native rectangles for a browser comparison.
fn main() -> Result<(), String> {
    if std::env::args().nth(1).as_deref() == Some("--layout") {
        let mut args = std::env::args().skip(2);
        let size = |v: Option<String>| {
            v.and_then(|s| s.parse::<u32>().ok())
                .filter(|v| *v > 0)
                .ok_or_else(|| "expected --layout WIDTH HEIGHT".to_owned())
        };
        let boxes = library::reflow((size(args.next())?, size(args.next())?))?;
        for &(name, i) in library::REGIONS {
            let [x, y, w, h] = boxes[i];
            println!("{name} {x} {y} {w} {h}");
        }
        return Ok(());
    }
    rustyui_sdl2::run_app(
        "Midnight Transit",
        |_| &library::PAGE,
        |_| None,
        update,
        |m, s, p| draw(m, s, p),
    )
}
