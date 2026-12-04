//! Verify composed native controls resolve repeated child keys relative to their owning shelf.
use rustyui_sdl2::canvas::{Input, Interaction};
rustyui_sdl2::views!();
use views::discover as view;

#[test]
/// Keep focus on the original occurrence across reordering and reject duplicate siblings atomically.
fn nested_keys_and_actions_follow_the_shelf() -> Result<(), String> {
    let card = view::ShelvesCardsItem {
        id: 7,
        title: "Northern Lights",
        locked: false,
        selected: true,
        progress: 0.4,
    };
    let cards = [card];
    let duplicates = [card, card];
    let mut shelves = [
        view::ShelvesItem {
            id: 4,
            title: "Continue",
            cards: &cards,
        },
        view::ShelvesItem {
            id: 2,
            title: "Favorites",
            cards: &cards,
        },
    ];
    let mut s = Interaction::default();
    s.resize(&view::PAGE, view::SIZE)?;
    view::layout_with_props(
        &mut s,
        &view::Props {
            shelves: &shelves,
            ..Default::default()
        },
    )?;
    for _ in 0..2 {
        s.handle_page(&view::PAGE, Input::Tab(false));
    }
    s.handle_page(&view::PAGE, Input::Tab(false));
    s.handle_page(&view::PAGE, Input::Tab(false));
    assert_eq!(s.focused_row_path(), Some([2, 7].as_slice()));
    shelves.swap(0, 1);
    view::layout_with_props(
        &mut s,
        &view::Props {
            shelves: &shelves,
            ..Default::default()
        },
    )?;
    s.handle_page(&view::PAGE, Input::Enter);
    assert_eq!(s.activated_row_path(), Some([2, 7].as_slice()));
    assert_eq!(
        s.take_action().and_then(view::action),
        Some(view::Action::Open { key: 7 })
    );
    shelves[0].cards = &duplicates;
    assert!(view::layout_with_props(
        &mut s,
        &view::Props {
            shelves: &shelves,
            ..Default::default()
        }
    )
    .unwrap_err()
    .contains("duplicate"));
    assert_eq!(s.focused_row_path(), Some([2, 7].as_slice()));
    Ok(())
}

#[test]
/// Paint real SDL pixels for a selected card and drive search, selection replacement, and resized seeking.
fn controlled_fields_and_card_paint_share_the_model() -> Result<(), String> {
    use rustyui_sdl2::{
        canvas::{ControlRole, TextCommand},
        AppEvent,
    };
    use sdl2::{pixels::PixelFormatEnum, rect::Rect};
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    rustyui_sdl2::with_canvas("Discover", view::SIZE, |_, p| {
        let mut s = Interaction::default();
        let cards = [
            view::ShelvesCardsItem {
                id: 7,
                title: "Light",
                progress: 0.5,
                selected: true,
                locked: false,
            },
            view::ShelvesCardsItem {
                id: 9,
                title: "Later",
                progress: 0.0,
                selected: false,
                locked: true,
            },
        ];
        let rows = [view::ShelvesItem {
            id: 2,
            title: "Favorites",
            cards: &cards,
        }];
        let mut props = view::Props {
            empty: Some(false),
            query: Some("Film"),
            position: Some(45),
            shelves: &rows,
        };
        s.resize(&view::PAGE, (320, 240))?;
        view::paint_with_props(p, &mut s, &props)?;
        let node = s
            .instances()
            .iter()
            .position(|n| n.button.is_some_and(|b| s.row_path(b) == Some(&[2, 7])))
            .unwrap();
        let mut selected = Vec::new();
        view::visit_controls(&s, |c| {
            if c.target.key.is_some() {
                selected.push((c.target.key, c.selected, c.enabled));
            }
        });
        assert_eq!(
            selected,
            [(Some(7), Some(true), true), (Some(9), Some(false), false)]
        );
        let [x, y, ..] = s.bounds(node)?;
        let pixel = |x, y| {
            p.canvas
                .read_pixels(Rect::new(x, y, 1, 1), PixelFormatEnum::RGB24)
        };
        assert_eq!(pixel(x + 3, y + 25)?, [0x33, 0x55, 0x88]);
        assert_eq!(pixel(x + 20, y + 17)?, [0x22, 0xcc, 0x77]);
        assert_eq!(pixel(x + 100, y + 17)?, [0x33, 0x55, 0x88]);
        s.handle_page(&view::PAGE, Input::Tab(false));
        view::paint_with_props(p, &mut s, &props)?;
        s.edit_text(TextCommand::SelectAll);
        s.compose_text("Cafe");
        assert_eq!(s.selected_text(), "Film");
        let (control, value) = s.insert_text("Café🌙").unwrap();
        assert_eq!(
            AppEvent::Text(control, value).edit(view::edit),
            Some(view::Change::Query("Café🌙".into()))
        );
        props.query = Some("Café🌙");
        view::paint_with_props(p, &mut s, &props)?;
        let (control, value) = s.edit_text(TextCommand::Delete { backward: true }).unwrap();
        assert_eq!(
            AppEvent::Text(control, value).edit(view::edit),
            Some(view::Change::Query("Café".into()))
        );
        let long = "Aurora 🌙".repeat(3000);
        props.query = Some(&long);
        view::paint_with_props(p, &mut s, &props)?;
        s.compose_text("é");
        view::paint_with_props(p, &mut s, &props)?;
        s.insert_text("");
        view::paint_with_props(p, &mut s, &props)?;
        s.handle_page(&view::PAGE, Input::Enter);
        assert_eq!(
            s.take_action().and_then(view::action),
            Some(view::Action::Submit)
        );
        s.handle_page(&view::PAGE, Input::Tab(false));
        s.handle_page(&view::PAGE, Input::Arrow(false));
        let (control, value) = s.take_change().unwrap();
        assert_eq!(
            AppEvent::Value(control, value).edit(view::edit),
            Some(view::Change::Position(50))
        );
        s.resize(&view::PAGE, (240, 240))?;
        view::paint_with_props(p, &mut s, &props)?;
        let mut slider = [0; 4];
        view::visit_controls(&s, |c| {
            if c.role == ControlRole::Slider {
                slider = c.bounds
            }
        });
        let [x, y, w, h] = slider;
        assert_eq!(w, 240);
        s.handle_page(&view::PAGE, Input::Down(x + 6, y + h / 2));
        s.handle_page(&view::PAGE, Input::Move(x + w + 30, y + h / 2));
        assert_eq!(s.take_change(), Some((control, 120)));
        Ok(())
    })
}
