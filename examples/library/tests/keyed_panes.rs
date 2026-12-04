//! Verify independent scrolling through two nested levels as the owning Rust records move and disappear.
use rustyui_sdl2::canvas::{Input, Interaction};
rustyui_sdl2::views!();
use views::season_groups as view;

/// Find the first button of a keyed season and compare its top with its own pane.
fn first(state: &Interaction, key: u64) -> ([i32; 4], i32) {
    state
        .instances()
        .iter()
        .enumerate()
        .find_map(|(i, n)| {
            let action = state.row_target(n.button?)?;
            (view::action(action) == Some(view::Action::First { key })).then(|| {
                let rect = state.bounds(i).unwrap();
                (rect, state.bounds(n.parent).unwrap()[1] - rect[1])
            })
        })
        .expect("season key is mounted")
}

#[test]
/// Reorder two mounted panes, clip a partially visible one, then delete and reinsert its key.
fn keyed_panes_keep_their_own_offsets() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    rustyui_sdl2::with_canvas("Season groups", view::SIZE, |_, p| {
        let mut rows = [
            view::SeasonsItem {
                id: 7,
                title: "Seven",
            },
            view::SeasonsItem {
                id: 2,
                title: "Two",
            },
        ];
        let mut s = Interaction::default();
        s.resize(&view::PAGE, view::SIZE)?;
        view::paint_with_props(p, &mut s, &view::Props { seasons: &rows })?;
        s.handle_page(
            &view::PAGE,
            Input::ScrollAt {
                x: 5,
                y: 10,
                pixels: 12.0,
            },
        );
        assert_eq!(first(&s, 7).1, 12);
        assert_eq!(first(&s, 2).1, 0);
        rows.swap(0, 1);
        view::paint_with_props(p, &mut s, &view::Props { seasons: &rows })?;
        assert_eq!(first(&s, 7).1, 12);
        assert_eq!(first(&s, 2).1, 0);
        let [x, y, _, _] = first(&s, 7).0;
        assert_eq!(y, 54 - 12);
        for input in [Input::Down(x + 4, 72), Input::Up(x + 4, 72)] {
            s.handle_page(&view::PAGE, input);
        }
        assert!(
            s.take_action().is_none(),
            "the outer pane clips the nested row"
        );
        for input in [Input::Down(x + 4, 60), Input::Up(x + 4, 60)] {
            s.handle_page(&view::PAGE, input);
        }
        assert_eq!(
            s.take_action().and_then(view::action),
            Some(view::Action::First { key: 7 })
        );
        view::paint_with_props(
            p,
            &mut s,
            &view::Props {
                seasons: &rows[..1],
            },
        )?;
        view::paint_with_props(p, &mut s, &view::Props { seasons: &rows })?;
        assert_eq!(first(&s, 7).1, 0);
        Ok(())
    })
}
