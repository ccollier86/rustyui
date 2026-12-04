//! Exercise native wheel targeting, focus reveal, paint clipping and hit-testing in a bounded season pane.
use rustyui_sdl2::{
    canvas::{Input, Interaction},
    Event,
};
use sdl2::{mouse::MouseWheelDirection, pixels::PixelFormatEnum, rect::Rect};
rustyui_sdl2::views!();
use views::season_scroll as view;

/// Send a wheel from SDL at the actual cursor location, even before a mouse-motion event arrives.
fn wheel(state: &mut Interaction, x: i32, y: i32, ticks: i32) {
    let event = Event::MouseWheel {
        timestamp: 0,
        window_id: 1,
        which: 0,
        x: 0,
        y: ticks,
        precise_x: 0.0,
        precise_y: ticks as f32,
        direction: MouseWheelDirection::Normal,
        mouse_x: x,
        mouse_y: y,
    };
    state.handle_page(&view::PAGE, rustyui_sdl2::translate(&event).unwrap());
}

/// Activate the topmost visible control under the test pointer.
fn click(state: &mut Interaction, x: i32, y: i32) -> Option<view::Action> {
    for input in [Input::Down(x, y), Input::Up(x, y)] {
        state.handle_page(&view::PAGE, input);
    }
    state.take_action()?.action(view::action)
}

/// Read one strip of the actual SDL framebuffer and compare every pixel with the expected color.
fn strip(
    p: &rustyui_sdl2::SdlPainter<'_>,
    x: i32,
    y: i32,
    width: u32,
    rgb: [u8; 3],
) -> Result<(), String> {
    let pixels = p
        .canvas
        .read_pixels(Rect::new(x, y, width, 1), PixelFormatEnum::RGB24)?;
    assert!(
        pixels.as_chunks::<3>().0.iter().all(|pixel| *pixel == rgb),
        "unexpected pixels at {x},{y}"
    );
    Ok(())
}

#[test]
/// Scroll the season column, tab to an obscured season, and verify pointer and pixel edges on both sides.
fn season_pane_scrolls_and_clips_independently() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    rustyui_sdl2::with_canvas("Episode browser", view::SIZE, |_, p| {
        let mut s = Interaction::default();
        s.resize(&view::PAGE, view::SIZE)?;
        let pane = view::REGIONS
            .iter()
            .find(|(id, _)| *id == "seasons")
            .unwrap()
            .1;
        let episode = view::PAGE.button_nodes[4];
        let season = view::PAGE.button_nodes[0];
        let [x, y, w, h] = s.bounds(pane)?;
        let episodes = s.bounds(episode)?;
        let initial = s.bounds(season)?;
        wheel(&mut s, x + 5, y + 5, -1);
        assert_eq!(s.bounds(season)?[1], initial[1] - 40);
        assert_eq!(s.scroll_y(), 0);
        assert_eq!(s.bounds(episode)?, episodes);
        view::paint_with_props(p, &s, &Default::default())?;
        strip(p, x, y - 1, w as u32, [0x11, 0x22, 0x33])?;
        strip(p, x, y + h, w as u32, [0x11, 0x22, 0x33])?;
        strip(p, x + w - 6, y + h - 1, 4, [0x55, 0x77, 0x99])?;
        assert_eq!(click(&mut s, x + 5, y + h), None);
        assert_eq!(click(&mut s, x + 5, y + 1), Some(view::Action::SeasonTwo));

        wheel(&mut s, x + 4, y + 4, -20);
        assert_eq!(s.scroll_y(), 0);
        assert_eq!(s.bounds(season)?[1], initial[1] - (4 * 34 - h));
        wheel(&mut s, x + 4, y + 4, 20);
        // Start fresh so the focus sequence visits each season in document order.
        let mut keyboard = Interaction::default();
        keyboard.resize(&view::PAGE, view::SIZE)?;
        for _ in 0..4 {
            keyboard.handle_page(&view::PAGE, Input::Tab(false));
        }
        assert!(keyboard.focus_visible(3));
        assert_eq!(keyboard.bounds(view::PAGE.button_nodes[3])?[1] + 34, y + h);
        assert_eq!(keyboard.scroll_y(), 0);
        assert_eq!(keyboard.bounds(episode)?, episodes);
        keyboard.handle_page(&view::PAGE, Input::Enter);
        assert_eq!(
            keyboard.take_action().and_then(|a| a.action(view::action)),
            Some(view::Action::SeasonFour)
        );
        assert_eq!(
            click(&mut keyboard, x + 5, y + h - 1),
            Some(view::Action::SeasonFour)
        );
        assert_eq!(click(&mut keyboard, x + 5, y + h), None);
        assert_eq!(
            click(&mut keyboard, episodes[0] + 3, episodes[1] + 3),
            Some(view::Action::PlayOne)
        );
        wheel(&mut keyboard, episodes[0] + 3, episodes[1] + 3, -1);
        assert!(keyboard.scroll_y() > 0);
        assert_eq!(
            keyboard.bounds(episode)?[1],
            episodes[1] - keyboard.scroll_y()
        );
        let outer = keyboard.scroll_y();
        let sibling = keyboard.bounds(episode)?;
        let [px, py, _, height] = keyboard.bounds(pane)?;
        let previous = keyboard.bounds(season)?;
        wheel(&mut keyboard, px + 5, py + height / 2, 1);
        assert!(keyboard.bounds(season)?[1] > previous[1]);
        assert_eq!(keyboard.scroll_y(), outer);
        assert_eq!(keyboard.bounds(episode)?, sibling);
        Ok(())
    })
}
