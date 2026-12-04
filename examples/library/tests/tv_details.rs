//! Verify sticky keyed TV panes, native focus and host artwork against the actual SDL framebuffer.
use rustyui_sdl2::canvas::{Input, Interaction, MediaKind, MediaPainter, MediaSlot};
use sdl2::{pixels::PixelFormatEnum, rect::Rect};
rustyui_sdl2::views!();
use views::tv_details as view;

/// Return the mounted box for an authored keyed action.
fn control(state: &Interaction, action: view::Action) -> usize {
    state
        .instances()
        .iter()
        .enumerate()
        .find_map(|(i, n)| {
            (view::action(state.row_target(n.button?)?) == Some(action)).then_some(i)
        })
        .expect("missing mounted control")
}
/// Scroll at a logical viewport point.
fn wheel(state: &mut Interaction, x: i32, y: i32, pixels: f32) {
    state.handle_page(&view::PAGE, Input::ScrollAt { x, y, pixels });
}
/// Read one RGB pixel from the rendered window.
fn pixel(p: &rustyui_sdl2::SdlPainter<'_>, x: i32, y: i32) -> Result<Vec<u8>, String> {
    p.canvas
        .read_pixels(Rect::new(x, y, 1, 1), PixelFormatEnum::RGB24)
}

#[test]
/// Move focus independently, reorder a keyed season, pin the pane and click its clipped edge.
fn sticky_seasons_follow_scroll_and_keep_keyed_focus() -> Result<(), String> {
    let mut seasons = [2, 4, 6, 8].map(|id| view::SeasonsItem {
        id,
        title: "Season",
    });
    let episodes = [view::EpisodesItem {
        id: 10,
        art: "ten",
        title: "Episode",
        status: "New",
        overview: "Overview",
    }];
    let mut state = Interaction::default();
    state.resize(&view::PAGE, view::SIZE)?;
    let layout = |s: &mut Interaction, rows: &[view::SeasonsItem<'_>]| {
        view::layout_with_props(
            s,
            &view::Props {
                seasons: rows,
                episodes: &episodes,
                selected: None,
            },
        )
    };
    layout(&mut state, &seasons)?;
    let season = |key| view::Action::Season { key };
    state.set_directional_navigation(true);
    assert!(state.focus_action(&view::PAGE, view::action, season(2)));
    state.handle_page(&view::PAGE, Input::Vertical(false));
    assert_eq!(
        state.focused_target().and_then(view::action),
        Some(season(4))
    );
    assert!(state.take_action().is_none());
    seasons.swap(0, 1);
    layout(&mut state, &seasons)?;
    assert_eq!(
        state.focused_target().and_then(view::action),
        Some(season(4))
    );
    state.handle_page(&view::PAGE, Input::Enter);
    assert_eq!(state.take_action().and_then(view::action), Some(season(4)));

    wheel(&mut state, 200, 120, 100.0);
    let first = control(&state, season(4));
    let pane = state.instances()[first].parent;
    assert_eq!(state.bounds(pane)?, [0, 8, 100, 64]);
    let episode = control(&state, view::Action::Episode { key: 10 });
    let sibling = state.bounds(episode)?;
    wheel(&mut state, 5, 16, 32.0);
    assert_eq!(state.scroll_y(), 100);
    assert_eq!(state.bounds(episode)?, sibling);
    assert!(state.visible_bounds(first).is_none());
    for input in [Input::Down(5, 9), Input::Up(5, 9)] {
        state.handle_page(&view::PAGE, input);
    }
    assert_eq!(state.take_action().and_then(view::action), Some(season(2)));
    for input in [Input::Down(5, 72), Input::Up(5, 72)] {
        state.handle_page(&view::PAGE, input);
    }
    assert!(state.take_action().is_none());
    wheel(&mut state, 200, 120, 250.0);
    assert_eq!(state.bounds(pane)?[1], -30);
    Ok(())
}
#[test]
/// Supply a portrait texture to one keyed card, checking cover crop, fallback, focus, and the two-line text box.
fn artwork_arrival_preserves_geometry_and_other_cards() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    rustyui_sdl2::with_canvas("Artwork", view::SIZE, |_, p| {
        let creator = p.canvas.texture_creator();
        let mut texture = creator
            .create_texture_static(PixelFormatEnum::RGB24, 4, 12)
            .map_err(|e| e.to_string())?;
        let bytes: Vec<u8> = (0..12)
            .flat_map(|y| {
                [if (4..8).contains(&y) {
                    [20, 200, 80]
                } else {
                    [200, 20, 30]
                }; 4]
                    .concat()
            })
            .collect();
        texture
            .update(None, &bytes, 12)
            .map_err(|e| e.to_string())?;
        let summary="A long account of a train arriving late at night on an empty platform and the crew waiting for their next departure. ".repeat(3);
        let one = view::EpisodesItem {
            id: 20,
            art: "portrait",
            title: "One",
            status: "Watched",
            overview: &summary,
        };
        let two = view::EpisodesItem {
            id: 21,
            art: "pending",
            title: "Two",
            ..one
        };
        let seasons = [view::SeasonsItem {
            id: 2,
            title: "Two",
        }];
        let mut rows = [one, two];
        let mut s = Interaction::default();
        for width in [400, 320] {
            if width == 320 {
                rows.swap(0, 1);
            }
            let props = view::Props {
                seasons: &seasons,
                episodes: &rows,
                selected: None,
            };
            s.resize(&view::PAGE, (width, 200))?;
            view::layout_with_props(&mut s, &props)?;
            assert!(s.focus_action(&view::PAGE, view::action, view::Action::Episode { key: 20 }));
            wheel(&mut s, 250, 80, 16.0);
            let offset = s.scroll_y();
            let mut previous = Vec::new();
            for ready in [false, true] {
                let mut slots = Vec::new();
                view::paint_with_props(
                    &mut MediaPainter::new(p, &mut |host, slot: MediaSlot<'_>| {
                        assert_eq!(slot.kind, MediaKind::Image);
                        slots.push((slot.source.to_owned(), slot.bounds));
                        if ready && slot.source == "portrait" {
                            host.paint_texture(slot, &texture)?;
                        }
                        Ok(())
                    }),
                    &mut s,
                    &props,
                )?;
                assert_eq!(slots.len(), 2);
                let [x, y, w, h] = slots.iter().find(|(key, _)| key == "portrait").unwrap().1;
                assert_eq!((w, h), (64, 48));
                let expected = if ready { [20, 200, 80] } else { [34, 51, 68] };
                assert_eq!(pixel(p, x + 2, y + 1)?, expected);
                assert_eq!(pixel(p, x + 2, y + h - 2)?, expected);
                let other = slots.iter().find(|(key, _)| key == "pending").unwrap().1;
                assert_eq!(pixel(p, other[0] + 2, other[1] + 2)?, [34, 51, 68]);
                if ready {
                    assert_eq!(previous, slots);
                } else {
                    previous = slots;
                }
            }
            assert_eq!(s.scroll_y(), offset);
            assert_eq!(
                s.focused_target().and_then(view::action),
                Some(view::Action::Episode { key: 20 })
            );
            let card = control(&s, view::Action::Episode { key: 20 });
            let [_, _, _, height] = s.bounds(card + 5)?;
            assert_eq!(height, 24);
            let [x, y, w, _] = s.bounds(card + 5)?;
            for top in [y, y + 12] {
                let ink = p
                    .canvas
                    .read_pixels(Rect::new(x, top, w as u32, 12), PixelFormatEnum::RGB24)?;
                assert!(
                    ink.as_chunks::<3>()
                        .0
                        .iter()
                        .any(|c| c.iter().all(|v| *v > 210)),
                    "expected text on each overview line"
                );
            }
        }
        Ok(())
    })
}
