//! Compare compiled padded labels against native SDL text draws for a weather station and shipping manifest.
use rustyui_sdl2::{
    canvas::{Face, Input, Interaction, Painter},
    SdlPainter,
};
use sdl2::{pixels::PixelFormatEnum, rect::Rect};
rustyui_sdl2::views!();
use views::{shipping_manifest as manifest, weather_station as weather};

/// Compare the rendered box byte-for-byte with a single native line drawn at the expected content origin and width.
fn check_line(
    p: &mut SdlPainter<'_>,
    bounds: [i32; 4],
    ink: (i32, i32, u32),
    size: u16,
    text: &str,
) -> Result<(), String> {
    let [x, y, w, h] = bounds;
    let region = Rect::new(x, y, w as u32, h as u32);
    let actual = p.canvas.read_pixels(region, PixelFormatEnum::RGB24)?;
    p.rect(x, y, w as u32, h as u32, 0x254664)?;
    p.with_clip(bounds, |p| {
        p.ellipsized(ink, Face::Sans, size, 0xffffff, text)
    })?;
    let reference = p.canvas.read_pixels(region, PixelFormatEnum::RGB24)?;
    assert!(
        actual == reference,
        "pixels differ for {text:?} in {bounds:?}"
    );
    Ok(())
}

#[test]
/// Resize, omit or update page fields and compare each composed line with a hand-positioned native draw.
fn weather_readings_use_one_content_box() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    rustyui_sdl2::with_canvas("Weather station", weather::SIZE, |_, p| {
        let mut ui = Interaction::default();
        for (width, temperature, name) in [
            (220, Some("−3"), "North pier"),
            (88, Some("<2 & {cold}>"), "West"),
            (220, None, "South"),
        ] {
            ui.resize(&weather::PAGE, (width, 80))?;
            let below = Rect::new(0, 35, width, 16);
            p.rect(0, 35, width, 16, 0x34425c)?;
            let untouched = p.canvas.read_pixels(below, PixelFormatEnum::RGB24)?;
            weather::paint_with_props(
                p,
                &ui,
                &weather::Props {
                    temperature,
                    name: Some(name),
                },
            )?;
            assert!(
                untouched == p.canvas.read_pixels(below, PixelFormatEnum::RGB24)?,
                "short label painted below its border box"
            );
            let width = width as i32;
            assert_eq!(ui.bounds(weather::REGIONS[0].1)?, [0, 0, width, 24]);
            assert_eq!(ui.bounds(weather::REGIONS[1].1)?, [0, 24, width, 11]);
            check_line(
                p,
                [0, 0, width, 24],
                (7, 3, (width - 16) as u32),
                16,
                &format!("Outside {} °C", temperature.unwrap_or("")),
            )?;
            check_line(
                p,
                [0, 24, width, 11],
                (6, 26, (width - 12) as u32),
                16,
                &format!("Station {name}"),
            )?;
        }
        Ok(())
    })
}

#[test]
/// Move records and update a destination, preserving button geometry, semantics and keyed activation in the padding.
fn shipment_label_reuses_the_callers_row() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    rustyui_sdl2::with_canvas("Manifest", manifest::SIZE, |_, p| {
        let mut ui = Interaction::default();
        let mut rows = [
            manifest::ParcelsItem {
                id: 7,
                city: "Porto",
            },
            manifest::ParcelsItem {
                id: 4,
                city: "Lyon",
            },
        ];
        ui.resize(&manifest::PAGE, manifest::SIZE)?;
        for _ in 0..2 {
            manifest::paint_with_props(p, &mut ui, &manifest::Props { parcels: &rows })?;
            let mut visited = Vec::new();
            manifest::visit_controls(&ui, |c| {
                visited.push((c.target.key, c.bounds, c.label, c.label_field))
            });
            for (i, row) in rows.iter().enumerate() {
                let y = i as i32 * 24;
                assert_eq!(
                    visited[i],
                    (
                        Some(row.id),
                        [0, y, 220, 24],
                        "Ship to {parcel.city}",
                        Some("parcel.city")
                    )
                );
                check_line(
                    p,
                    [0, y, 220, 24],
                    (7, y + 4, 206),
                    14,
                    &format!("Ship to {}", row.city),
                )?;
                ui.handle_page(&manifest::PAGE, Input::Down(1, y + 2));
                ui.handle_page(&manifest::PAGE, Input::Up(1, y + 2));
                assert_eq!(
                    ui.take_action().and_then(manifest::action),
                    Some(manifest::Action::Open { key: row.id })
                );
            }
            rows.swap(0, 1);
            rows[0].city = "Łódź";
        }
        Ok(())
    })
}
