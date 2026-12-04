//! Launch the native poster demo or its display-independent CPU comparison.
mod app;
mod artwork;
mod measure;

#[cfg(feature = "handwritten")]
#[path = "handwritten.rs"]
mod poster;

#[cfg(not(feature = "handwritten"))]
mod poster {
    include!(concat!(env!("OUT_DIR"), "/poster.rs"));
}

/// Use the same process entry point, host and assets for both implementations.
fn main() -> eframe::Result {
    if std::env::args().nth(1).as_deref() == Some("--measure") {
        measure::run();
        return Ok(());
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([300.0, 420.0]),
        ..Default::default()
    };
    eframe::run_native(
        "RustyUI · Library",
        options,
        Box::new(|cc| Ok(Box::new(app::Library::new(&cc.egui_ctx)))),
    )
}
