//! Exercise project-specific navigation and clickable milestones through the native compiled planner.
use super::{board::Board, view};
use rustyui_sdl2::canvas::{
    lanes::{Direction, Hit, Item},
    Interaction,
};
use sdl2::{pixels::PixelFormatEnum, rect::Rect};

#[test]
/// A vertical move selects a different working day and the four-pixel deadline receives clicks.
fn project_days_and_deadline() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    rustyui_sdl2::with_canvas("Planner", view::SIZE, |_, p| {
        let mut board = Board::new()?;
        let mut ui = Interaction::default();
        ui.resize(&view::PAGE, view::SIZE)?;
        board.draw(p, &mut ui, true)?;
        assert!(board.navigate(Direction::Down));
        assert_eq!(board.selection, "Engineering · Implement · Day 2");
        board.draw(p, &mut ui, true)?;
        assert_eq!(
            ui.focused_target().and_then(view::action),
            Some(view::Action::Inspect { key: 2 })
        );
        let marker = board
            .frame
            .regions()
            .iter()
            .find(|r| r.item == Item::Marker(7))
            .unwrap()
            .rect;
        let [x, y, w, _] = marker;
        assert_eq!(w, 4);
        assert_eq!(
            p.canvas
                .read_pixels(Rect::new(x + 3, y + 32, 1, 1), PixelFormatEnum::RGB24)?,
            [244, 200, 132]
        );
        let hit = board.frame.hit(x + 3, y + 32).unwrap();
        assert_eq!(hit, Hit::Marker(7));
        ui.handle_page(
            &view::PAGE,
            rustyui_sdl2::canvas::Input::Down(x + 3, y + 32),
        );
        ui.handle_page(&view::PAGE, rustyui_sdl2::canvas::Input::Up(x + 3, y + 32));
        let action = ui.take_action().and_then(view::action).unwrap();
        assert_eq!(action, view::Action::Deadline { key: 7 });
        board.activate(action);
        assert_eq!(board.selection, "Release candidate due · Day 7");
        assert!(matches!(
            board.frame.hit(x + 4, y + 32),
            Some(Hit::Interval { .. })
        ));
        Ok(())
    })
}
