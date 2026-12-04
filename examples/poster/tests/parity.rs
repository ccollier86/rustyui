//! Compare generated and independent native views with equal input, mesh and click sequences.
#![cfg(not(feature = "handwritten"))]

mod generated {
    include!(concat!(env!("OUT_DIR"), "/poster.rs"));
}
#[path = "../src/handwritten.rs"]
mod reference;

/// Locate the visible Resume text so input follows the painted button at any font scale.
fn resume_center(shape: &egui::Shape) -> Option<egui::Pos2> {
    match shape {
        egui::Shape::Text(text) if text.galley.job.text == "Resume" => {
            Some(text.visual_bounding_rect().center())
        }
        egui::Shape::Vec(shapes) => shapes.iter().find_map(resume_center),
        _ => None,
    }
}

/// Run a view with fixed input and return its full tessellated geometry and actions per frame.
fn trace(hand: bool) -> Vec<(String, bool)> {
    use egui::{
        CentralPanel, Context, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, TextureId,
        Vec2,
    };
    let ctx = Context::default();
    let mut frames = Vec::new();
    let mut target = Pos2::ZERO;
    for step in 0..6 {
        let mut events = vec![];
        if step >= 3 {
            events.push(Event::PointerMoved(target));
        }
        if step == 4 || step == 5 {
            events.push(Event::PointerButton {
                pos: target,
                button: PointerButton::Primary,
                pressed: step == 4,
                modifiers: Modifiers::NONE,
            });
        }
        let mut clicked = false;
        let input = RawInput {
            time: Some(f64::from(step) / 60.0),
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(320.0, 480.0))),
            events,
            ..Default::default()
        };
        let out = ctx.run(input, |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                let cover = TextureId::User(42);
                let started = step != 0;
                let progress = if step == 1 { 100 } else { 35 };
                let title = "Ridge at Dusk";
                clicked = if hand {
                    reference::show(
                        ui,
                        &reference::Props {
                            cover,
                            title,
                            started,
                            progress,
                        },
                    )
                    .is_some()
                } else {
                    generated::show(
                        ui,
                        &generated::Props {
                            cover,
                            title,
                            started,
                            progress,
                        },
                    )
                    .is_some()
                };
            });
        });
        target = out
            .shapes
            .iter()
            .find_map(|s| resume_center(&s.shape))
            .expect("visible Resume button");
        frames.push((
            format!("{:?}", ctx.tessellate(out.shapes, out.pixels_per_point)),
            clicked,
        ));
    }
    frames
}

#[test]
/// Both implementations must paint identically and emit exactly one action on pointer release.
fn geometry_and_actions_match() {
    let expected = trace(true);
    assert_eq!(
        expected.iter().map(|(_, v)| *v).collect::<Vec<_>>(),
        [false, false, false, false, false, true]
    );
    assert_eq!(expected, trace(false));
}
