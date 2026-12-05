//! Check authored selection, focus and disabled paint against real SDL pixels and native hit geometry.
use rustyui_sdl2::canvas::{Input, Interaction};
use sdl2::{pixels::PixelFormatEnum, rect::Rect};
rustyui_sdl2::views!();
use views::{desk_light as light, file_picker as files};

/// Read one RGB triplet from the software framebuffer.
fn pixel(p: &rustyui_sdl2::SdlPainter<'_>, x: i32, y: i32) -> Result<[u8; 3], String> {
    let bytes = p
        .canvas
        .read_pixels(Rect::new(x, y, 1, 1), PixelFormatEnum::RGB24)?;
    Ok(bytes.try_into().expect("one RGB pixel"))
}
/// Verify enough fully colored glyph pixels exist inside the label's independent content area.
fn label_ink(p: &rustyui_sdl2::SdlPainter<'_>, area: Rect, ink: [u8; 3]) -> Result<bool, String> {
    let bytes = p.canvas.read_pixels(area, PixelFormatEnum::RGB24)?;
    Ok(bytes.as_chunks::<3>().0.contains(&ink))
}
/// Click a logical point through normal input dispatch and drain its keyed action.
fn click(ui: &mut Interaction, x: i32, y: i32) -> Option<files::Action> {
    ui.handle_page(&files::PAGE, Input::Down(x, y));
    ui.handle_page(&files::PAGE, Input::Up(x, y));
    ui.take_action().and_then(files::action)
}

#[test]
/// Paint one chosen file, focus its neighbor and clip the ring while preserving the row's hit rectangle.
fn file_selection_focus_and_scroll_clip() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    rustyui_sdl2::with_canvas("Choose a file", files::SIZE, |_, p| {
        let mut ui = Interaction::default();
        let rows = ["Notes", "Plan", "Archive", "Draft", "Index"].map(|name| files::FilesItem {
            id: match name {
                "Notes" => 1,
                "Plan" => 2,
                "Archive" => 3,
                "Draft" => 4,
                _ => 5,
            },
            name,
            selected: matches!(name, "Notes" | "Archive"),
            locked: name == "Archive",
        });
        let props = files::Props { files: &rows };
        ui.resize(&files::PAGE, files::SIZE)?;
        files::layout_with_props(&mut ui, &props)?;
        let bounds = |ui: &Interaction| {
            let mut seen = Vec::new();
            files::visit_controls(ui, |c| {
                seen.push((c.target.key.unwrap(), c.bounds, c.enabled))
            });
            seen
        };
        let original = bounds(&ui);
        assert_eq!(
            original,
            [
                (1, [18, 18, 144, 22], true),
                (2, [18, 48, 144, 22], true),
                (3, [18, 78, 144, 10], false)
            ]
        );
        let choose = |key| files::Action::Choose { key };
        assert!(ui.focus_action(&files::PAGE, files::action, choose(2)));
        files::paint_with_props(p, &mut ui, &props)?;
        assert_eq!(bounds(&ui), original);
        assert_eq!(pixel(p, 80, 18)?, [144, 230, 190]); // selected border
        assert_eq!(pixel(p, 22, 29)?, [144, 230, 190]); // inherited icon
        assert!(label_ink(p, Rect::new(32, 20, 65, 18), [144, 230, 190])?);
        assert_eq!(pixel(p, 80, 44)?, [255, 203, 69]); // focus ring across the row gap
        assert_eq!(pixel(p, 80, 46)?, [32, 40, 48]); // transparent outline offset
        assert_eq!(pixel(p, 80, 48)?, [48, 56, 64]); // focus did not select this row
        assert_eq!(pixel(p, 80, 78)?, [88, 96, 104]); // disabled wins over selected
        assert_eq!(pixel(p, 22, 86)?, [128, 136, 144]);
        assert_eq!(click(&mut ui, 80, 45), None);
        assert_eq!(click(&mut ui, 80, 79), None);
        assert_eq!(click(&mut ui, 80, 55), Some(choose(2)));
        assert!(!ui.focus_action(&files::PAGE, files::action, choose(3)));
        assert!(ui.focus_action(&files::PAGE, files::action, choose(2)));
        ui.handle_page(
            &files::PAGE,
            Input::ScrollAt {
                x: 80,
                y: 60,
                pixels: 36.0,
            },
        );
        files::paint_with_props(p, &mut ui, &props)?;
        assert_eq!(pixel(p, 14, 15)?, [255, 203, 69]);
        assert_eq!(pixel(p, 14, 11)?, [17, 24, 32]);
        assert_eq!(pixel(p, 80, 10)?, [17, 24, 32]);
        assert_eq!(ui.scroll_y(), 0);
        ui.resize(&files::PAGE, (160, 110))?;
        files::paint_with_props(p, &mut ui, &props)?;
        assert_eq!(bounds(&ui).iter().find(|r| r.0 == 2).unwrap().1[2], 124);
        assert_eq!(ui.focused_target().and_then(files::action), Some(choose(2)));
        Ok(())
    })
}
#[test]
/// Style a static instrument control with a rounded inset currentColor ring and an explicitly colored child.
fn desk_light_inset_ring_and_active_color() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    rustyui_sdl2::with_canvas("Light", light::SIZE, |_, p| {
        let mut ui = Interaction::default();
        ui.resize(&light::PAGE, light::SIZE)?;
        ui.handle_page(&light::PAGE, Input::Tab(false));
        light::paint_with_props(p, &ui, &light::Props::default())?;
        assert_eq!(pixel(p, 60, 10)?, [86, 102, 119]);
        assert_eq!(pixel(p, 60, 12)?, [255, 187, 102]);
        assert_eq!(pixel(p, 10, 10)?, [17, 24, 32]);
        assert!(label_ink(p, Rect::new(18, 17, 42, 24), [255, 187, 102])?);
        assert!(label_ink(p, Rect::new(54, 17, 55, 24), [170, 187, 204])?);
        ui.handle_page(&light::PAGE, Input::Down(40, 32));
        light::paint_with_props(p, &ui, &light::Props::default())?;
        assert_eq!(pixel(p, 60, 10)?, [255, 153, 68]);
        assert!(label_ink(p, Rect::new(18, 17, 42, 24), [255, 153, 68])?);
        Ok(())
    })
}

#[test]
/// Clip a projected port's outline to the host surface and remove its paint when the model hides it.
fn projected_port_outline_tracks_visibility() -> Result<(), String> {
    use views::patch_panel as patch;
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    rustyui_sdl2::with_canvas("Patch panel", patch::SIZE, |_, p| {
        let mut ui = Interaction::default();
        ui.resize(&patch::PAGE, patch::SIZE)?;
        let mut ports = [patch::PortsItem {
            id: 1,
            rect: [-9, 5, 35, 22],
            label: "A1",
            patched: true,
            visible: true,
        }];
        patch::paint_with_props(p, &mut ui, &patch::Props { ports: &ports })?;
        let [left, top, _, _] = patch::surface_slot(&ui, "panel").unwrap().clip;
        assert_eq!(pixel(p, left + 12, top + 2)?, [255, 203, 69]);
        assert_eq!(pixel(p, left - 1, top + 2)?, [23, 35, 42]);
        ports[0].visible = false;
        patch::paint_with_props(p, &mut ui, &patch::Props { ports: &ports })?;
        assert_eq!(pixel(p, left + 12, top + 2)?, [32, 49, 58]);
        Ok(())
    })
}
