//! Own the demo state, present its card and handle typed user actions.
use crate::{artwork, poster};

pub struct Library {
    cover: egui::TextureHandle,
    progress: u8,
}

impl Library {
    /// Create the demo's assets and resume position in the host context.
    pub fn new(ctx: &egui::Context) -> Self {
        Self {
            cover: artwork::load(ctx),
            progress: 38,
        }
    }

    /// Draw one frame and advance the demo position when the user activates Resume.
    pub fn draw(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            let props = poster::Props {
                cover: self.cover.id(),
                title: "Ridge at Dusk",
                started: self.progress > 0,
                progress: self.progress,
            };
            if let Some(poster::Event::Resume) = poster::show(ui, &props) {
                self.progress = (self.progress + 10) % 101;
            }
        });
    }
}

impl eframe::App for Library {
    /// Render a requested native window frame.
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.draw(ctx);
    }
}
