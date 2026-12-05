//! Exercise the public SDL editing adapter from a custom host with an authored search modal over a retained surface.
use rustyui_sdl2::{
    canvas::{Input, Interaction, MediaPainter},
    handle_editor_event, sync_editor_session, Event,
};
use sdl2::{
    keyboard::{Keycode, Mod},
    pixels::PixelFormatEnum,
    rect::Rect,
    VideoSubsystem,
};
rustyui_sdl2::views!();
use views::{find_place as form, seat_map as floor};

/// Construct the SDL physical-key event a retained host receives from its own event pump.
fn key(keycode: Keycode, keymod: Mod) -> Event {
    Event::KeyDown {
        timestamp: 0,
        window_id: 1,
        keycode: Some(keycode),
        scancode: None,
        keymod,
        repeat: false,
    }
}
/// Construct an SDL IME preedit or committed-text event.
fn text(value: &str, compose: bool) -> Event {
    if compose {
        Event::TextEditing {
            timestamp: 0,
            window_id: 1,
            text: value.into(),
            start: 0,
            length: 0,
        }
    } else {
        Event::TextInput {
            timestamp: 0,
            window_id: 1,
            text: value.into(),
        }
    }
}
/// Offer the event once, map a committed edit using the form's generated API, and return its proposed value.
fn dispatch(
    ui: &mut Interaction,
    video: &VideoSubsystem,
    event: &Event,
) -> Result<(bool, Option<String>), String> {
    let mut change = None;
    let consumed = handle_editor_event(event, &floor::PAGE, ui, video, |e| {
        let form::Change::Query(value) = form::edit(e).expect("form owns the edit");
        change = Some(value);
    })?;
    Ok((consumed, change))
}
/// Paint the current controlled value and report the visible host surface under the modal.
fn frame(
    p: &mut rustyui_sdl2::SdlPainter<'_>,
    ui: &mut Interaction,
    value: Option<&str>,
) -> Result<[i32; 4], String> {
    let mut rect = None;
    let base = floor::Props {
        seats: &[] as &[floor::SeatsItem<'_>],
    };
    let modal = value.map(|q| form::Props { query: Some(q) });
    ui.paint_layers(
        &mut MediaPainter::new(p, &mut |_, s| {
            rect = Some(s.bounds);
            Ok(())
        }),
        &base,
        modal.as_ref(),
    )?;
    rect.ok_or("missing retained floor surface".into())
}

#[test]
/// Edit, reject and accept changes, replace a physical selection, cancel and commit IME, and close the modal on Back.
fn retained_host_routes_text_to_only_the_active_layer() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    rustyui_sdl2::with_canvas("Find a place", floor::SIZE, |sdl, p| {
        let video = sdl.video()?;
        assert_eq!(video.current_video_driver(), "dummy");
        let mut ui = Interaction::default();
        ui.resize(&floor::PAGE, floor::SIZE)?;
        let surface = frame(p, &mut ui, None)?;
        assert!(ui.focus_action(&floor::PAGE, floor::action, floor::Action::Overview));
        assert_eq!(
            dispatch(&mut ui, &video, &text("ignored", false))?,
            (false, None)
        );
        let mut model = String::from("Elm");
        assert_eq!(frame(p, &mut ui, Some(&model))?, surface);
        sync_editor_session(&video, &floor::PAGE, &mut ui, true);
        assert!(video.text_input().is_active());
        assert_eq!(
            dispatch(&mut ui, &video, &text("?", false))?,
            (true, Some("Elm?".into()))
        );
        frame(p, &mut ui, Some(&model))?; // reject the proposal by presenting the existing value
        for event in [
            key(Keycode::Home, Mod::NOMOD),
            key(Keycode::Right, Mod::LSHIFTMOD),
        ] {
            assert_eq!(dispatch(&mut ui, &video, &event)?, (true, None));
        }
        let (_, owner) = ui.input_layer(&floor::PAGE);
        assert_eq!(owner.selected_text(), "E");
        frame(p, &mut ui, Some(&model))?;
        let mut field = [0; 4];
        let (_, owner) = ui.input_layer(&floor::PAGE);
        form::visit_controls(owner, |c| {
            if c.focused {
                field = c.bounds
            }
        });
        let [x, y, _, h] = field;
        let row = y + (h - 16) / 2;
        let sample = |p: &rustyui_sdl2::SdlPainter<'_>, x| {
            p.canvas
                .read_pixels(Rect::new(x, row, 1, 1), PixelFormatEnum::RGB24)
        };
        assert_eq!(sample(p, x)?, [54, 94, 137]); // selection starts at the left edge
        let clip = video.clipboard();
        assert_eq!(
            dispatch(&mut ui, &video, &key(Keycode::C, Mod::LCTRLMOD))?,
            (true, None)
        );
        assert_eq!(clip.clipboard_text()?, "E");
        model = dispatch(&mut ui, &video, &key(Keycode::X, Mod::LCTRLMOD))?
            .1
            .unwrap();
        assert_eq!(model, "lm");
        frame(p, &mut ui, Some(&model))?;
        clip.set_clipboard_text("Oak")?;
        model = dispatch(&mut ui, &video, &key(Keycode::V, Mod::LGUIMOD))?
            .1
            .unwrap();
        assert_eq!(model, "Oaklm");
        frame(p, &mut ui, Some(&model))?;
        assert_eq!(dispatch(&mut ui, &video, &text("に", true))?, (true, None));
        assert!(ui.input_layer(&floor::PAGE).1.has_text_composition());
        frame(p, &mut ui, Some(&model))?;
        assert_eq!(
            dispatch(&mut ui, &video, &key(Keycode::Escape, Mod::NOMOD))?,
            (true, None)
        );
        assert!(!ui.input_layer(&floor::PAGE).1.has_text_composition());
        assert_eq!(dispatch(&mut ui, &video, &text("に", true))?, (true, None));
        model = dispatch(&mut ui, &video, &text("日", false))?.1.unwrap();
        assert_eq!(model, "Oak日lm");
        assert_eq!(frame(p, &mut ui, Some(&model))?, surface);
        assert_eq!(
            dispatch(&mut ui, &video, &key(Keycode::Escape, Mod::NOMOD))?,
            (false, None)
        );
        let (page, owner) = ui.input_layer(&floor::PAGE);
        for input in [Input::Down(20, 20), Input::Up(20, 20)] {
            owner.handle_page(page, input);
        }
        assert!(owner.take_action().is_none());
        assert!(ui.take_action().is_none());
        assert_eq!(frame(p, &mut ui, None)?, surface);
        sync_editor_session(&video, &floor::PAGE, &mut ui, true);
        assert!(!video.text_input().is_active());
        assert_eq!(
            ui.focused_target().and_then(floor::action),
            Some(floor::Action::Overview)
        );
        Ok(())
    })
}

#[test]
/// Place the physical caret in a standalone instrument editor and replace a grapheme-safe selection.
fn pointer_caret_edits_a_standalone_label() -> Result<(), String> {
    use views::instrument_label as label;
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    rustyui_sdl2::with_canvas("Instrument", label::SIZE, |sdl, p| {
        let video = sdl.video()?;
        let mut ui = Interaction::default();
        ui.resize(&label::PAGE, label::SIZE)?;
        let props = label::Props {
            name: Some("Meter"),
        };
        label::paint_with_props(p, &mut ui, &props)?;
        for event in [
            Event::MouseButtonDown {
                timestamp: 0,
                window_id: 1,
                which: 0,
                mouse_btn: sdl2::mouse::MouseButton::Left,
                clicks: 1,
                x: 6,
                y: 12,
            },
            Event::MouseButtonUp {
                timestamp: 0,
                window_id: 1,
                which: 0,
                mouse_btn: sdl2::mouse::MouseButton::Left,
                clicks: 1,
                x: 6,
                y: 12,
            },
        ] {
            assert!(!handle_editor_event(
                &event,
                &label::PAGE,
                &mut ui,
                &video,
                |_| panic!("pointer proposed text")
            )?);
            ui.handle_page(&label::PAGE, rustyui_sdl2::translate(&event).unwrap());
            label::paint_with_props(p, &mut ui, &props)?;
        }
        assert!(handle_editor_event(
            &key(Keycode::Right, Mod::LSHIFTMOD),
            &label::PAGE,
            &mut ui,
            &video,
            |_| panic!("selection proposed text")
        )?);
        assert_eq!(ui.selected_text(), "M");
        let mut value = None;
        assert!(handle_editor_event(
            &text("m", false),
            &label::PAGE,
            &mut ui,
            &video,
            |e| value = label::edit(e)
        )?);
        assert!(matches!(value,Some(label::Change::Name(ref name)) if name=="meter"));
        assert!(handle_editor_event(
            &text("x", true),
            &label::PAGE,
            &mut ui,
            &video,
            |_| panic!("preedit proposed text")
        )?);
        sync_editor_session(&video, &label::PAGE, &mut ui, false);
        assert!(!ui.has_text_composition());
        assert!(!video.text_input().is_active());
        Ok(())
    })
}
