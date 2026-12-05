//! Drive the runnable guide from a programme to the toolbar and back through typed native input.
use super::{catalog, initial, view};
use rustyui_sdl2::canvas::{lanes::Item, Input, Interaction};

#[test]
/// Cross lanes at one timestamp, pan through native input, suppress restricted Watch and restore the toolbar.
fn browse_and_return_to_toolbar() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    rustyui_sdl2::with_canvas("Guide remote", view::SIZE, |_, p| {
        let mut app = initial()?;
        let mut ui = Interaction::default();
        ui.set_directional_navigation(true);
        ui.resize(&view::PAGE, view::SIZE)?;
        app.draw(&mut ui, p)?;
        assert_eq!(app.state.cursor().unwrap().position, catalog::NOW);
        assert!(app.input(&mut ui, Input::Vertical(false)));
        assert_eq!(app.state.cursor().unwrap().position, catalog::NOW);
        app.draw(&mut ui, p)?;
        let cell = app
            .frame
            .regions()
            .iter()
            .find(|r| {
                matches!(
                    r.item,
                    Item::Interval {
                        lane, interval
                    } if catalog::kind(lane, interval) == catalog::ProgrammeKind::Restricted
                )
            })
            .expect("restricted sample")
            .rect;
        app.input(&mut ui, Input::Down(cell[0], cell[1]));
        assert!(app.input(&mut ui, Input::Up(cell[0], cell[1])));
        assert!(!app.input(&mut ui, Input::Enter));
        assert!(app.status.contains("Restricted"));
        let start = app.state.start();
        assert!(app.input(
            &mut ui,
            Input::PanAt {
                x: cell[0],
                y: cell[1],
                dx: 32.0,
                dy: 0.0
            }
        ));
        assert!(app.state.start() > start);
        assert!(app.input(&mut ui, Input::Escape));
        assert_eq!(
            ui.focused_target().and_then(|a| a.action(view::action)),
            Some(view::Action::Browse)
        );
        assert!(app.input(&mut ui, Input::Enter));
        assert!(app.browsing);
        Ok(())
    })
}
