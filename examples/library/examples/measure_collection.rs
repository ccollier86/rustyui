//! Measure native set-list synchronization for unchanged keys and for reordered model slices.
rustyui_sdl2::views!();
use rustyui_sdl2::canvas::Interaction;
use std::{hint::black_box, time::Instant};
use views::queue;

/// Sample the full generated layout update, including key lookup and every required native solve.
fn sample(count: usize, reorder: bool) -> Result<(), String> {
    let mut rows: Vec<_> = (0..count)
        .map(|i| queue::CuesItem {
            id: i as u64,
            title: "Cue",
            detail: "Mix",
        })
        .collect();
    let mut state = Interaction::default();
    state.resize(&queue::PAGE, (840, 540))?;
    let mut samples = Vec::new();
    for i in 0..600 {
        if reorder {
            rows.reverse();
        }
        let props = queue::Props {
            cues: black_box(rows.as_slice()),
            ..Default::default()
        };
        let start = Instant::now();
        queue::layout_with_props(black_box(&mut state), black_box(&props))?;
        let elapsed = start.elapsed().as_nanos();
        if i >= 100 {
            samples.push(elapsed);
        }
    }
    samples.sort_unstable();
    println!(
        "{count} rows, {}: median {} ns, p95 {} ns",
        if reorder { "reordered" } else { "unchanged" },
        samples[249],
        samples[474]
    );
    Ok(())
}

/// Compare small and larger collections with identical viewport and paint-independent model data.
fn main() -> Result<(), String> {
    for count in [3, 100] {
        for reorder in [false, true] {
            sample(count, reorder)?;
        }
    }
    Ok(())
}
