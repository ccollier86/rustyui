//! Check build-prepared SVG artwork, density selection and responsive input on a real SDL software framebuffer.
use rustyui_sdl2::{
    canvas::{Input, Interaction, MediaPainter},
    SdlPainter,
};
use sdl2::pixels::PixelFormatEnum;
rustyui_sdl2::views!();
use views::{field_compass as compass, search_toolbar as search};

/// Read the physical output pixels and optionally publish a named frame in the CI-owned Chromium fixture.
fn frame(p: &SdlPainter<'_>, name: &str) -> Result<Vec<u8>, String> {
    let rgb = p.canvas.read_pixels(None, PixelFormatEnum::RGB24)?;
    if let Some(dir) = std::env::var_os("RUSTYUI_ICON_CAPTURE") {
        std::fs::write(std::path::Path::new(&dir).join(format!("{name}.rgb")), &rgb)
            .map_err(|e| e.to_string())?;
    }
    Ok(rgb)
}

/// Read an RGB sample from the physical framebuffer.
fn pixel(data: &[u8], width: usize, x: usize, y: usize) -> [u8; 3] {
    let at = (y * width + x) * 3;
    data[at..at + 3].try_into().unwrap()
}

/// Click a logical coordinate and read the generated row action.
fn click(ui: &mut Interaction, x: i32, y: i32) -> Option<search::Action> {
    ui.handle_page(&search::PAGE, Input::Down(x, y));
    ui.handle_page(&search::PAGE, Input::Up(x, y));
    ui.take_action().and_then(search::action)
}

#[test]
/// Verify smooth tinted strokes, transparent holes, a partially visible second button and its clipped hit area.
fn toolbar_icons_scroll_with_their_actions() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    rustyui_sdl2::with_canvas("Search", search::SIZE, |_, p| {
        let rows = [(7, "Notes"), (9, "Files"), (11, "Mail")]
            .map(|(id, name)| search::SourcesItem { id, name });
        let props = search::Props { sources: &rows };
        let mut ui = Interaction::default();
        ui.resize(&search::PAGE, search::SIZE)?;
        search::paint_with_props(p, &mut ui, &props)?;
        let first = frame(p, "search")?;
        let bg = [24, 36, 50];
        let fg = [255, 218, 130];
        assert_eq!(pixel(&first, 96, 10, 20), bg);
        let edge = (0..24)
            .flat_map(|x| (10..34).map(move |y| (x, y)))
            .map(|(x, y)| pixel(&first, 96, x, y))
            .collect::<Vec<_>>();
        assert!(edge.contains(&fg));
        assert!(edge
            .iter()
            .any(|c| c[0] > 50 && c[0] < 235 && c[1] > bg[1] && c[2] > bg[2]));
        ui.handle_page(
            &search::PAGE,
            Input::ScrollAt {
                x: 12,
                y: 18,
                pixels: 14.0,
            },
        );
        search::paint_with_props(
            &mut MediaPainter::new(p, &mut |_, _| Ok(())),
            &mut ui,
            &props,
        )?;
        let shifted = frame(p, "search-scrolled")?;
        for x in 0..24 {
            for y in 8..22 {
                assert_eq!(pixel(&shifted, 96, x, y), pixel(&first, 96, x, y + 14));
            }
            for y in 22..38 {
                assert_eq!(pixel(&shifted, 96, x, y), pixel(&first, 96, x, y - 14));
            }
            for y in [7, 38, 39] {
                assert_eq!(pixel(&shifted, 96, x, y), [48, 64, 80]);
            }
        }
        assert_eq!(
            click(&mut ui, 10, 21),
            Some(search::Action::Search { key: 7 })
        );
        assert_eq!(
            click(&mut ui, 10, 37),
            Some(search::Action::Search { key: 9 })
        );
        assert_eq!(click(&mut ui, 10, 38), None);
        Ok(())
    })
}

#[test]
/// Render nested transforms and mixed fixed and inherited colors at two authored sizes and two device densities.
fn compass_uses_scaled_static_rasters() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    for scale in [1u32, 2] {
        rustyui_sdl2::with_canvas("Compass", (96 * scale, 64 * scale), |_, p| {
            p.canvas
                .set_logical_size(96, 64)
                .map_err(|e| e.to_string())?;
            let mut ui = Interaction::default();
            ui.resize(&compass::PAGE, compass::SIZE)?;
            compass::paint_with_props(p, &ui, &compass::Props {})?;
            let rgb = frame(p, &format!("compass-{scale}"))?;
            let at = |x: usize, y: usize| {
                pixel(
                    &rgb,
                    96 * scale as usize,
                    x * scale as usize,
                    y * scale as usize,
                )
            };
            assert_eq!(at(10, 38), [56, 220, 118]);
            assert_eq!(at(53, 19), [80, 64, 160]);
            assert_eq!(at(34, 20), [240, 64, 32]);
            assert_eq!(at(63, 10), [240, 64, 32]);
            assert_eq!(at(1, 1), [32, 48, 64]);
            assert_eq!(at(49, 1), [224, 228, 236]);
            assert_eq!(at(82, 16), [32, 48, 64]);
            assert_eq!(at(90, 9), [32, 48, 64]);
            ui.handle_page(&compass::PAGE, Input::Down(82, 12));
            ui.handle_page(&compass::PAGE, Input::Up(82, 12));
            assert_eq!(ui.take_action(), None);
            Ok(())
        })?;
    }
    Ok(())
}
