//! Exercise default single-line flex label sizing with native font metrics, changing props, keyed rows and constrained text.
use rustyui_sdl2::{
    canvas::{Face, Interaction, Painter, TextWidth},
    SdlPainter,
};
use sdl2::{pixels::PixelFormatEnum, rect::Rect};
rustyui_sdl2::views!();
use views::{device_identity as device, receipt_lines as receipt};

/// Find the live box of an authored identity field after the host measured this frame.
fn rect(ui: &Interaction, field: &str) -> Result<[i32; 4], String> {
    let index = device::REGIONS
        .iter()
        .find(|(name, _)| *name == field)
        .unwrap()
        .1;
    ui.bounds(index)
}
/// Compare native glyph advance with the integer edge produced by layout rounding.
fn check_width(p: &mut SdlPainter<'_>, face: Face, text: &str, width: i32) -> Result<(), String> {
    let native = p.measure_text(face, 16, text, TextWidth::MaxContent, None)?[0];
    assert!(
        (width as f32 - native).abs() <= 1.0,
        "{text:?} uses {width}px, expected {native}"
    );
    Ok(())
}
/// Verify the actual title pixels equal the fitting prefix and an ellipsis, using an independent search over font advances.
fn check_ellipsis(p: &mut SdlPainter<'_>, [x, y, w, h]: [i32; 4]) -> Result<(), String> {
    let area = Rect::new(x, y, w as u32, h as u32);
    let actual = p.canvas.read_pixels(area, PixelFormatEnum::RGB24)?;
    let mut prefix = String::new();
    while p.measure_text(
        Face::Sans,
        16,
        &format!("{prefix}W…"),
        TextWidth::MaxContent,
        None,
    )?[0]
        <= w as f32
    {
        prefix.push('W');
    }
    prefix.push('…');
    p.rect(x, y, w as u32, h as u32, 0x19242d)?;
    p.ellipsized((x, y, w as u32), Face::Sans, 16, 0xffffff, &prefix)?;
    assert!(actual.as_chunks::<3>().0.iter().any(|c| c[0] > 150));
    assert_eq!(actual, p.canvas.read_pixels(area, PixelFormatEnum::RGB24)?);
    Ok(())
}
#[test]
/// Reflow three neighboring dynamic labels, preserving the badge and painting a truncated title at both viewport widths.
fn changing_identity_reserves_only_natural_label_widths() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    rustyui_sdl2::with_canvas("Device", device::SIZE, |_, p| {
        let mut ui = Interaction::default();
        let verbose = "W".repeat(40);
        for width in [220, 360] {
            ui.resize(&device::PAGE, (width, 64))?;
            for (serial, title, status) in [
                ("D1", "Pump", "OK"),
                ("DEV-492", &verbose, "Online"),
                ("", "", "Idle"),
            ] {
                let props = device::Props {
                    serial: Some(serial),
                    name: Some(title),
                    status: Some(status),
                };
                device::paint_with_props(p, &mut ui, &props)?;
                let s = rect(&ui, "serial")?;
                let t = rect(&ui, "title")?;
                let b = rect(&ui, "badge")?;
                check_width(p, Face::Sans, serial, s[2])?;
                check_width(p, Face::Sans, status, b[2])?;
                assert_eq!(t[0], s[0] + s[2] + 6);
                assert_eq!(b[0], t[0] + t[2] + 6);
                assert!(b[0] + b[2] <= width as i32 - 8);
                if title == verbose {
                    assert_eq!(b[0] + b[2], width as i32 - 8);
                    check_ellipsis(p, t)?;
                } else {
                    check_width(p, Face::Sans, title, t[2])?;
                }
            }
        }
        Ok(())
    })
}
#[test]
/// Reuse the same intrinsic sizing for keyed invoice descriptions and bold amounts after a reorder and edit.
fn receipt_amounts_follow_each_line() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    rustyui_sdl2::with_canvas("Receipt", receipt::SIZE, |_, p| {
        let mut ui = Interaction::default();
        ui.resize(&receipt::PAGE, receipt::SIZE)?;
        let mut rows = [
            receipt::LinesItem {
                id: 51,
                description: "Paper",
                amount: "$8",
            },
            receipt::LinesItem {
                id: 72,
                description: "A large box of blue stationery for the front office",
                amount: "$104.50",
            },
        ];
        for swap in [false, true] {
            if swap {
                rows.swap(0, 1);
                rows[1].amount = "$13.25";
            }
            receipt::prepare_layout(p, &mut ui, &receipt::Props { lines: &rows })?;
            let mut checked = Vec::new();
            for (i, n) in ui
                .instances()
                .iter()
                .enumerate()
                .filter(|(_, n)| n.template == 3)
            {
                checked.push(rows[n.row].id);
                let amount = ui.bounds(i)?;
                let description = ui.bounds(i - 1)?;
                assert_eq!(amount[0], description[0] + description[2] + 4);
                check_width(p, Face::Bold, rows[n.row].amount, amount[2])?;
                assert!(amount[0] + amount[2] <= 234);
            }
            assert_eq!(checked, [rows[0].id, rows[1].id]);
            let target = receipt::Action::Inspect { key: 72 };
            assert!(ui.focus_action(&receipt::PAGE, receipt::action, target));
        }
        Ok(())
    })
}
