//! Exercise responsive geometry, pointer capture and app-owned cue selection through the native view.
use super::{library, update, AppEvent};
use rustyui_sdl2::canvas::{Input, Interaction};

/// Read all cue hit rectangles at the requested window size from the compiled page.
fn boxes(state: &mut Interaction, size: (u32, u32)) -> Vec<[i32; 4]> {
    state.resize(&library::PAGE, size).unwrap();
    library::PAGE
        .button_nodes
        .iter()
        .map(|n| state.bounds(*n).unwrap())
        .collect()
}
#[test]
/// The same controls reflow from three to two to one column, with input following their new positions.
fn resized_grid_dispatches_the_same_rust_actions() {
    let mut state = Interaction::default();
    let mut selected = "Midnight Transit";
    let wide = boxes(&mut state, (960, 560));
    assert!(wide.iter().all(|b| b[1] == wide[0][1]));
    state.handle_page(&library::PAGE, Input::Down(wide[1][0] + 4, wide[1][1] + 4));
    let medium = boxes(&mut state, (680, 700));
    assert_eq!(medium[0][1], medium[1][1]);
    assert!(medium[2][1] > medium[0][1]);
    let small = boxes(&mut state, (375, 800));
    assert!(small.windows(2).all(|b| b[0][1] < b[1][1]));
    let [x, y, ..] = small[2];
    state.handle_page(&library::PAGE, Input::Up(x + 8, y + 8));
    assert!(state.take_activation().is_none());
    state.handle_page(&library::PAGE, Input::Down(x + 8, y + 8));
    state.handle_page(&library::PAGE, Input::Up(x + 8, y + 8));
    assert!(update(
        &mut selected,
        AppEvent::Button(state.take_activation().unwrap())
    ));
    assert_eq!(selected, "Long Return");
    assert_eq!(boxes(&mut state, (960, 560)), wide);
}
