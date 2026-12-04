//! Print the actual compiled set-list button rectangles for comparison against the authored browser fixture.
rustyui_sdl2::views!();
use rustyui_sdl2::canvas::{Input, Interaction};
use views::queue;

/// Lay out the requested number of borrowed rows and emit one named rectangle per live button.
fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [flag, w, h, count, tail @ ..] = args.as_slice() else {
        return Err("expected --layout WIDTH HEIGHT ROWS".into());
    };
    if flag != "--layout" || tail.len() > 1 {
        return Err("expected --layout".into());
    }
    let size = (
        w.parse().map_err(|_| "invalid width")?,
        h.parse().map_err(|_| "invalid height")?,
    );
    let count = count.parse::<u64>().map_err(|_| "invalid row count")?;
    let rows: Vec<_> = (1..=count)
        .map(|id| queue::CuesItem {
            id,
            title: "Cue",
            detail: "Mix",
        })
        .collect();
    let mut state = Interaction::default();
    state.resize(&queue::PAGE, size)?;
    queue::layout_with_props(
        &mut state,
        &queue::Props {
            cues: &rows,
            ..Default::default()
        },
    )?;
    if let Some(pixels) = tail.first() {
        state.handle_page(
            &queue::PAGE,
            Input::Scroll(
                pixels
                    .parse()
                    .map_err(|_| "expected a scroll distance in pixels")?,
            ),
        );
    }
    for (i, node) in state.instances().iter().enumerate() {
        let Some(action) = node
            .button
            .and_then(|b| state.row_target(b))
            .and_then(queue::action)
        else {
            continue;
        };
        let label = match action {
            queue::Action::Select { key } => format!("row-{key}"),
            queue::Action::Add => "add".into(),
            queue::Action::Remove => "remove".into(),
            queue::Action::Reverse => "reverse".into(),
        };
        let [x, y, w, h] = state.bounds(i)?;
        println!("{label} {x} {y} {w} {h}");
    }
    Ok(())
}
