//! Verify monochrome tint, mixed SVG colors and clipped focus paint on keyed controls after scrolling.
use rustyui_sdl2::canvas::{Input, Interaction, MediaPainter};
use sdl2::{pixels::PixelFormatEnum, rect::Rect};
rustyui_sdl2::views!();
use views::map_tools as view;

/// Read an RGB crop from SDL and look for a fully covered pixel with the given color.
fn has_color(p: &rustyui_sdl2::SdlPainter<'_>, region: Rect, rgb: [u8; 3]) -> Result<bool, String> {
    Ok(p.canvas
        .read_pixels(region, PixelFormatEnum::RGB24)?
        .as_chunks::<3>()
        .0
        .contains(&rgb))
}

#[test]
/// Paint both raster formats through a media host and keep their clipped hit path keyed after focus reveal.
fn scroll_focus_tints_only_current_color() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    rustyui_sdl2::with_canvas("Map tools", view::SIZE, |_, p| {
        let maps = [
            view::MapsItem {
                id: 8,
                name: "Street",
            },
            view::MapsItem {
                id: 3,
                name: "Terrain",
            },
        ];
        let props = view::Props { maps: &maps };
        let mut ui = Interaction::default();
        ui.resize(&view::PAGE, view::SIZE)?;
        view::paint_with_props(p, &mut ui, &props)?;
        assert!(has_color(p, Rect::new(8, 11, 18, 18), [255, 218, 130])?);
        assert!(has_color(p, Rect::new(36, 24, 6, 6), [255, 218, 130])?);
        let action = view::Action::Inspect { key: 3 };
        assert!(ui.focus_action(&view::PAGE, view::action, action));
        view::paint_with_props(
            &mut MediaPainter::new(p, &mut |_, _| Ok(())),
            &mut ui,
            &props,
        )?;
        let mut bounds = None;
        view::visit_controls(&ui, |c| {
            if c.focused {
                bounds = Some(c.bounds)
            }
        });
        let [x, y, _, h] = bounds.expect("focused map button");
        assert_eq!((y, h), (16, 28));
        for region in [
            Rect::new(x + 2, y + 4, 18, 18),
            Rect::new(x + 30, y + 18, 6, 6),
            Rect::new(x + 62, y, 2, 2),
        ] {
            assert!(
                has_color(p, region, [128, 220, 255])?,
                "missing focus ink in {region:?}"
            );
        }
        assert!(has_color(
            p,
            Rect::new(x + 39, y + 8, 11, 10),
            [240, 64, 32]
        )?);
        assert!(has_color(p, Rect::new(x + 60, 44, 2, 1), [48, 64, 80])?);
        ui.handle_page(&view::PAGE, Input::Down(x + 8, 43));
        ui.handle_page(&view::PAGE, Input::Up(x + 8, 43));
        assert_eq!(ui.take_action().and_then(view::action), Some(action));
        ui.handle_page(&view::PAGE, Input::Down(x + 8, 44));
        ui.handle_page(&view::PAGE, Input::Up(x + 8, 44));
        assert!(ui.take_action().is_none());
        Ok(())
    })
}
