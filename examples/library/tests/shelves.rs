//! Check native horizontal input and focus reveal inside independently keyed shelves.
use rustyui_sdl2::canvas::{Input, Interaction};
rustyui_sdl2::views!();
use views::shelves as view;

/// Locate a keyed control by its authored action after the latest layout.
fn card(s: &Interaction, wanted: view::Action) -> usize {
    s.instances()
        .iter()
        .position(|n| {
            n.button
                .and_then(|b| s.row_target(b))
                .and_then(view::action)
                == Some(wanted)
        })
        .unwrap()
}

#[test]
/// Pan only the first shelf, then reveal its last card by keyboard and preserve its offset on reorder.
fn pan_and_reveal_are_local_to_each_shelf() -> Result<(), String> {
    let mut rows = [
        view::ShelvesItem {
            id: 7,
            title: "Film",
            selected: true,
            locked: false,
            progress: 0.4,
        },
        view::ShelvesItem {
            id: 9,
            title: "TV",
            selected: false,
            locked: false,
            progress: 0.8,
        },
    ];
    let mut s = Interaction::default();
    s.resize(&view::PAGE, view::SIZE)?;
    view::layout_with_props(&mut s, &view::Props { shelves: &rows })?;
    s.handle_page(
        &view::PAGE,
        Input::PanAt {
            x: 10,
            y: 10,
            dx: 32.0,
            dy: 0.0,
        },
    );
    assert_eq!(s.bounds(card(&s, view::Action::First { key: 7 }))?[0], -32);
    assert_eq!(s.bounds(card(&s, view::Action::First { key: 9 }))?[0], 0);
    for _ in 0..2 {
        s.handle_page(&view::PAGE, Input::Tab(false));
    }
    assert_eq!(s.bounds(card(&s, view::Action::Last { key: 7 }))?[0], 40);
    rows.swap(0, 1);
    view::layout_with_props(&mut s, &view::Props { shelves: &rows })?;
    assert_eq!(s.bounds(card(&s, view::Action::First { key: 7 }))?[0], -120);
    assert_eq!(s.scroll_y(), 0);
    let node = card(&s, view::Action::First { key: 9 });
    s.handle_page(&view::PAGE, Input::Down(12, 12));
    rows[0].locked = true;
    view::layout_with_props(&mut s, &view::Props { shelves: &rows })?;
    s.handle_page(&view::PAGE, Input::Up(12, 12));
    assert!(s.take_action().is_none());
    assert!(s.disabled(s.instances()[node].button.unwrap()));
    Ok(())
}
