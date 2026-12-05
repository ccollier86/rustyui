//! Verify rounded dynamic textures, their original crop and host hit geometry through responsive scrolling and resizing.
use rustyui_sdl2::{
    canvas::{Input, Interaction, MediaPainter, MediaSlot, ObjectFit},
    SdlPainter,
};
use sdl2::{
    pixels::PixelFormatEnum,
    render::{Texture, TextureCreator},
    video::WindowContext,
};
rustyui_sdl2::views!();
use views::{contact_strip as contacts, photo_proof as proof};

/// Upload a nonuniform opaque texture once so a changed crop or a stretched clipped frame becomes visible.
fn cached_photo(creator: &TextureCreator<WindowContext>) -> Result<Texture<'_>, String> {
    let mut tex = creator
        .create_texture_static(PixelFormatEnum::RGB24, 72, 48)
        .map_err(|e| e.to_string())?;
    let pixels: Vec<_> = (0..48u8)
        .flat_map(|y| (0..72u8).flat_map(move |x| [x * 3, y * 5, 180]))
        .collect();
    tex.update(None, &pixels, 72 * 3)
        .map_err(|e| e.to_string())?;
    Ok(tex)
}

/// Read a physical framebuffer pixel without relying on the renderer's logical-to-output conversion.
fn rgb(frame: &[u8], width: usize, x: usize, y: usize) -> [u8; 3] {
    let at = (y * width + x) * 3;
    frame[at..at + 3].try_into().unwrap()
}

/// Draw a whole pointer gesture at a logical position and decode the keyed action returned by Rust.
fn choose(ui: &mut Interaction, x: i32, y: i32) -> Option<contacts::Action> {
    for ev in [Input::Down(x, y), Input::Up(x, y)] {
        ui.handle_page(&contacts::PAGE, ev);
    }
    ui.take_action().and_then(contacts::action)
}

#[test]
/// A partial scroll clips the original portrait without re-rounding its new edge or taking away the button corners.
fn portraits_share_the_host_texture_through_scroll() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    for scale in [1, 2] {
        rustyui_sdl2::with_canvas("People", (112 * scale, 64 * scale), |_, p| {
            p.canvas
                .set_logical_size(112, 64)
                .map_err(|e| e.to_string())?;
            let creator = p.canvas.texture_creator();
            let texture = cached_photo(&creator)?;
            let rows = [1, 2, 3].map(|id| contacts::ContactsItem {
                id,
                photo: "shared",
            });
            let props = contacts::Props { contacts: &rows };
            let mut ui = Interaction::default();
            ui.resize(&contacts::PAGE, contacts::SIZE)?;
            for offset in [0, 12] {
                if offset > 0 {
                    ui.handle_page(
                        &contacts::PAGE,
                        Input::PanAt {
                            x: 28,
                            y: 28,
                            dx: offset as f32,
                            dy: 0.,
                        },
                    );
                }
                let mut seen = 0;
                contacts::paint_with_props(
                    &mut MediaPainter::new(p, &mut |p, slot| {
                        assert_eq!((slot.source, slot.radius), ("shared", 20));
                        if seen == 0 {
                            assert_eq!(slot.bounds, [8 - offset, 8, 40, 40]);
                            assert_eq!(slot.clip, [8, 8, 40 - offset, 40]);
                            assert!(!slot.contains(7, 28));
                            assert_eq!(slot.contains(8, 14), offset > 0);
                            assert!(slot.contains(27 - offset, 9));
                        }
                        seen += 1;
                        p.paint_texture(slot, &texture)
                    }),
                    &mut ui,
                    &props,
                )?;
                assert_eq!(seen, if offset == 0 { 2 } else { 3 });
                let frame = p.canvas.read_pixels(None, PixelFormatEnum::RGB24)?;
                let sample = |x, y| {
                    rgb(
                        &frame,
                        (112 * scale) as usize,
                        (x * scale) as usize,
                        (y * scale) as usize,
                    )
                };
                assert_eq!(sample(7, 28), [21, 37, 54]);
                assert_eq!(sample(88, 28), [21, 37, 54]);
                if offset == 0 {
                    assert_eq!(sample(8, 8), [52, 86, 120]);
                    assert_eq!(
                        choose(&mut ui, 8, 8),
                        Some(contacts::Action::Choose { key: 1 })
                    );
                } else {
                    assert_eq!(sample(8, 14)[2], 180);
                    assert_eq!(choose(&mut ui, 7, 28), None);
                    assert_eq!(
                        choose(&mut ui, 9, 28),
                        Some(contacts::Action::Choose { key: 1 })
                    );
                }
            }
            Ok(())
        })?;
    }
    Ok(())
}

/// Render the authored image slot from the retained texture and capture both the rounded output and the original rect blit.
fn compare_proof(
    p: &mut SdlPainter<'_>,
    texture: &Texture<'_>,
    ui: &Interaction,
    width: u32,
    scale: u32,
) -> Result<(), String> {
    let mut bounds = [0; 4];
    let props = proof::Props {
        photo: Some("proof"),
    };
    proof::paint_with_props(
        &mut MediaPainter::new(p, &mut |p, slot| {
            assert_eq!(slot.fit, ObjectFit::Cover);
            assert_eq!(slot.radius, 12);
            bounds = slot.bounds;
            p.paint_texture(slot, texture)
        }),
        ui,
        &props,
    )?;
    assert_eq!(bounds, [8, 8, width as i32 - 16, 40]);
    let shaped = p.canvas.read_pixels(None, PixelFormatEnum::RGB24)?;
    let slot = MediaSlot {
        bounds,
        clip: bounds,
        radius: 12,
        source: "proof",
        alt: "",
        fit: ObjectFit::Cover,
        kind: rustyui_sdl2::canvas::MediaKind::Image,
    };
    proof::paint_with_props(p, ui, &props)?;
    p.paint_texture(MediaSlot { radius: 0, ..slot }, texture)?;
    let rect = p.canvas.read_pixels(None, PixelFormatEnum::RGB24)?;
    let (physical_w, _) = p.canvas.output_size()?;
    for y in 8 * scale..48 * scale {
        for x in 8 * scale..(width - 8) * scale {
            let sample = |data: &[u8]| rgb(data, physical_w as usize, x as usize, y as usize);
            let expected = if slot.contains((x / scale) as i32, (y / scale) as i32) {
                sample(&rect)
            } else {
                [21, 37, 54]
            };
            assert_eq!(
                sample(&shaped),
                expected,
                "physical ({x},{y}), width {width}, scale {scale}"
            );
        }
    }
    Ok(())
}

#[test]
/// Compare every covered and excluded pixel with the rectangular cover path after resize, using one retained texture.
fn resized_proof_keeps_exact_cover_sampling() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    for scale in [1, 2] {
        rustyui_sdl2::with_canvas("Proof", (112 * scale, 64 * scale), |_, p| {
            p.canvas
                .set_logical_size(112, 64)
                .map_err(|e| e.to_string())?;
            let creator = p.canvas.texture_creator();
            let mut texture = cached_photo(&creator)?;
            let mut ui = Interaction::default();
            for width in [112, 76, 112] {
                ui.resize(&proof::PAGE, (width, 64))?;
                compare_proof(p, &texture, &ui, width, scale)?;
            }
            texture.set_alpha_mod(0);
            texture.set_blend_mode(sdl2::render::BlendMode::Blend);
            compare_proof(p, &texture, &ui, 112, scale)?;
            assert_eq!(texture.alpha_mod(), 0);
            assert_eq!(texture.blend_mode(), sdl2::render::BlendMode::Blend);
            Ok(())
        })?;
    }
    Ok(())
}
