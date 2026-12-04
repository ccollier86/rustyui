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
