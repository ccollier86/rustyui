//! Measure native UI construction and tessellation for deterministic equivalent inputs.
use crate::{artwork, poster};
use std::{hint::black_box, time::Instant};

/// Submit one card, returning its tessellated output for one logical 320 by 480 viewport.
fn frame(
    ctx: &egui::Context,
    cover: egui::TextureId,
    step: u32,
    changing: bool,
) -> Vec<egui::ClippedPrimitive> {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(320.0, 480.0),
        )),
        time: Some(f64::from(step) / 60.0),
        ..Default::default()
    };
    let progress = if changing { (step % 101) as u8 } else { 38 };
    let output = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let props = poster::Props {
                cover,
                title: "Ridge at Dusk",
                started: progress != 0,
                progress,
            };
            black_box(poster::show(ui, &props));
        });
    });
    ctx.tessellate(output.shapes, output.pixels_per_point)
}

/// Warm the text/texture caches, then report nearest-rank CPU latencies in nanoseconds.
fn sample(changing: bool) {
    const WARMUP: u32 = 120;
    const COUNT: u32 = 600;
    let ctx = egui::Context::default();
    let cover = artwork::load(&ctx);
    for i in 0..WARMUP {
        black_box(frame(&ctx, cover.id(), i, changing));
    }
    let mut times = Vec::with_capacity(COUNT as usize);
    for i in WARMUP..WARMUP + COUNT {
        let start = Instant::now();
        black_box(frame(&ctx, cover.id(), i, changing));
        times.push(start.elapsed().as_nanos());
    }
    times.sort_unstable();
    let mode = if changing { "update" } else { "steady" };
    println!(
        "{mode} {} {}",
        times[times.len() / 2 - 1],
        times[(times.len() * 95).div_ceil(100) - 1]
    );
}

/// Print two whitespace-delimited rows for scripts/compare. Window setup and GPU submission are excluded.
pub fn run() {
    sample(false);
    sample(true);
}
