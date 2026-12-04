//! Measure CPU time for uncached native grid and flex reflow while resizing the actual Cue Library view.
use std::{hint::black_box, time::Instant};
rustyui_sdl2::views!();

/// Time complete layout solves at a changing viewport after warm-up and report nearest-rank percentiles.
fn main() -> Result<(), String> {
    let mut times = Vec::with_capacity(4000);
    for step in 0..4250 {
        let size = (375 + step % 1143, 560 + step % 243);
        let start = Instant::now();
        black_box(views::library::reflow(black_box(size))?);
        if step >= 250 {
            times.push(start.elapsed());
        }
    }
    times.sort_unstable();
    println!(
        "{} native reflows, p50 {:.2} µs, p95 {:.2} µs",
        times.len(),
        times[times.len() / 2 - 1].as_secs_f64() * 1e6,
        times[times.len() * 95 / 100 - 1].as_secs_f64() * 1e6
    );
    Ok(())
}
