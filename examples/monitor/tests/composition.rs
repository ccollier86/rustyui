//! Compare the composed and standalone native views at the module, action and RGB framebuffer levels.
#![cfg(all(feature = "verify-composition", not(feature = "section")))]
use rustyui_canvas::Interaction;
use sdl2::pixels::PixelFormatEnum;
rustyui_canvas::views!();
use views::midnight as composed;
#[allow(dead_code)]
mod standalone {
    include!(concat!(env!("OUT_DIR"), "/midnight.rs"));
}

#[test]
/// Both authoring styles must produce identical Rust, controls and visible pixels through live updates.
fn signal_desk_is_identical_through_both_entry_points() {
    assert_eq!(
        include_bytes!(concat!(env!("OUT_DIR"), "/midnight.rs")).as_slice(),
        include_bytes!(concat!(env!("OUT_DIR"), "/rustyui/pages/midnight.rs")).as_slice()
    );
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    rustyui_sdl2::with_canvas("composition parity", composed::SIZE, |_, p| {
        use rustyui_canvas::Input::*;
        let (mut a, mut b) = (Interaction::default(), Interaction::default());
        for (frame, inputs) in [
            vec![],
            vec![Move(1050, 30)],
            vec![Down(1050, 30), Up(1050, 30)],
            vec![Escape],
            vec![Down(90, 646), Up(90, 646)],
            vec![Tab(false), Enter],
            vec![Tab(false), SpaceDown, SpaceUp],
        ]
        .into_iter()
        .enumerate()
        {
            for input in inputs {
                assert_eq!(
                    a.handle(&composed::CONTROLS, input),
                    b.handle(&standalone::CONTROLS, input)
                );
                let action_a = a.take_activation().and_then(composed::action);
                let action_b = b.take_activation().and_then(standalone::action);
                assert_eq!(format!("{action_a:?}"), format!("{action_b:?}"));
            }
            let title = format!("Verification mix {frame}");
            let history = [0.12 * frame as f32; 60];
            macro_rules! draw {
                ($module:ident,$state:expr) => {{
                    let props = $module::Props {
                        session_title: Some(&title),
                        history: Some(&history),
                        left_fill: Some(0.13 * frame as f32),
                        right_fill: Some(0.82),
                        source_label: Some("WAV · 2.4 MiB"),
                        ..Default::default()
                    };
                    $module::paint_with_props(p, $state, &props)?;
                    p.canvas.read_pixels(None, PixelFormatEnum::RGB24)?
                }};
            }
            let actual = draw!(composed, &a);
            let reference = draw!(standalone, &b);
            assert!(actual == reference, "RGB mismatch on frame {frame}");
        }
        Ok(())
    })
    .unwrap();
}
