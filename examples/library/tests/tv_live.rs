//! Verify frame replacement, fallback, captions, clipping and reuse of a host playback session.
use rustyui_sdl2::canvas::{Input, Interaction, MediaKind, MediaPainter, MediaSlot, Painter};
use sdl2::{pixels::PixelFormatEnum, rect::Rect};
rustyui_sdl2::views!();
use views::{tv_fullscreen as full, tv_live as guide};

/// Sample an actual software renderer pixel in logical window coordinates.
fn pixel(p: &rustyui_sdl2::SdlPainter<'_>, x: i32, y: i32) -> Result<Vec<u8>, String> {
    p.canvas
        .read_pixels(Rect::new(x, y, 1, 1), PixelFormatEnum::RGB24)
}
#[test]
/// Run one synthetic player inline, full screen and inline again, including playback errors and resize.
fn measured_player_stays_below_controls() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    rustyui_sdl2::with_canvas("Live TV", guide::SIZE, |_, p| {
        let mut inline = Interaction::default();
        let mut fullscreen = Interaction::default();
        inline.resize(&guide::PAGE, guide::SIZE)?;
        fullscreen.resize(&full::PAGE, full::SIZE)?;
        let mut frames = 0;
        let mut rects = Vec::new();
        for (expanded, playing) in [
            (false, false),
            (false, true),
            (true, true),
            (false, true),
            (false, false),
        ] {
            let mut render = |host: &mut rustyui_sdl2::SdlPainter<'_>, slot: MediaSlot<'_>| {
                assert_eq!(slot.kind, MediaKind::Surface);
                assert_eq!(slot.source, "channel");
                rects.push((slot.bounds, slot.clip));
                if playing {
                    frames += 1;
                    let [x, y, w, h] = slot.bounds;
                    host.rect(x, y, w as u32, h as u32, 0x55aa00 + frames)?;
                }
                Ok(())
            };
            let mut host = MediaPainter::new(p, &mut render);
            if expanded {
                full::paint_with_props(&mut host, &fullscreen, &full::Props::default())?;
            } else {
                guide::paint_with_props(
                    &mut host,
                    &inline,
                    &guide::Props {
                        caption: Some(if playing { "Full screen" } else { "Retry" }),
                    },
                )?;
            }
            let (bounds, clip) = *rects.last().unwrap();
            assert_eq!(
                pixel(p, 3, clip[1] + 4)?,
                if playing {
                    [85, 170, frames as u8]
                } else {
                    [16, 18, 22]
                }
            );
            assert_eq!(
                pixel(p, bounds[2] - 10, bounds[1] + bounds[3] - 4)?,
                [35, 69, 103],
                "caption covers the frame"
            );
            if !expanded && frames == 1 {
                inline.handle_page(
                    &guide::PAGE,
                    Input::ScrollAt {
                        x: 60,
                        y: 75,
                        pixels: 60.0,
                    },
                );
            }
            if expanded {
                inline.resize(&guide::PAGE, (320, 200))?;
            }
        }
        assert_eq!(frames, 3);
        assert_eq!(rects[0], ([0, 36, 300, 100], [0, 36, 300, 100]));
        assert_eq!(rects[2], ([0, 0, 400, 200], [0, 0, 400, 200]));
        assert_eq!(rects[3], ([0, -24, 240, 100], [0, 0, 240, 76]));
        Ok(())
    })
}
