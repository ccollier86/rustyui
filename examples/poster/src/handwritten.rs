//! Independently authored native baseline for the poster comparison.

/// Inputs to the handwritten view.
pub struct Props<'a> {
    pub cover: egui::TextureId,
    pub title: &'a str,
    pub started: bool,
    pub progress: u8,
}

/// Application action raised by the card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Resume,
}

/// Draw the reference view using the same styles, assets and egui controls as the template.
pub fn show(ui: &mut egui::Ui, props: &Props<'_>) -> Option<Event> {
    use egui::{Button, Color32, Frame, Image, ProgressBar, RichText};
    let mut event = None;
    Frame::NONE
        .fill(Color32::from_rgb(26, 28, 38))
        .corner_radius(14)
        .inner_margin(16)
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(224.0);
                ui.spacing_mut().item_spacing.y = 8.0;
                ui.add(
                    Image::from_texture((props.cover, egui::vec2(224.0, 224.0)))
                        .alt_text(props.title)
                        .corner_radius(8),
                );
                ui.label(
                    RichText::new("IN YOUR LIBRARY")
                        .size(11.0)
                        .color(Color32::from_rgb(185, 192, 210)),
                );
                ui.label(
                    RichText::new(props.title)
                        .size(24.0)
                        .color(Color32::from_rgb(255, 248, 232)),
                );
                let amber = Color32::from_rgb(255, 193, 121);
                if props.started {
                    ui.add(
                        ProgressBar::new(f32::from(props.progress.min(100)) / 100.0)
                            .desired_width(224.0)
                            .desired_height(6.0)
                            .fill(amber),
                    );
                }
                if ui
                    .add(
                        Button::new(
                            RichText::new("Resume")
                                .size(16.0)
                                .color(Color32::from_rgb(32, 27, 25)),
                        )
                        .fill(amber),
                    )
                    .clicked()
                {
                    event = Some(Event::Resume);
                }
            });
        });
    event
}
