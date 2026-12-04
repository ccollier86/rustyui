//! Exercise generated keyed actions, responsive geometry and borrowed labels across real model changes.
use super::{
    canvas::{self, Face, Input, Interaction},
    draw, queue, AppEvent, SetList,
};

#[derive(Default)]
struct Labels(Vec<String>);

impl canvas::Painter for Labels {
    /// Ignore fills while observing the actual label paint calls.
    fn rect(&mut self, _: i32, _: i32, _: u32, _: u32, _: u32) -> Result<(), String> {
        Ok(())
    }
    /// Record text provided to an unbounded text run.
    fn text(&mut self, _: i32, _: i32, _: Face, _: u16, _: u32, label: &str) -> Result<(), String> {
        self.0.push(label.into());
        Ok(())
    }
    /// Record the value observed by a generated responsive label.
    fn ellipsized(
        &mut self,
        _: (i32, i32, u32),
        _: Face,
        _: u16,
        _: u32,
        label: &str,
    ) -> Result<(), String> {
        self.0.push(label.into());
        Ok(())
    }
}

/// Mount at the given size and apply the current live model.
fn mount(set: &SetList, size: (u32, u32)) -> Interaction {
    let mut state = Interaction::default();
    state.resize(&queue::PAGE, size).unwrap();
    draw(set, &mut state, &mut Labels::default()).unwrap();
    state
}

/// Resolve the row button's native rectangle by its application identity.
fn row_bounds(state: &Interaction, key: u64) -> [i32; 4] {
    state
        .instances()
        .iter()
        .enumerate()
        .find_map(|(i, node)| {
            let target = state.row_target(node.button?)?;
            (target.key == Some(key)).then(|| state.bounds(i).unwrap())
        })
        .expect("key has a mounted row")
}

#[test]
/// Sort while a row has keyboard focus and verify that the generated action retains its key.
fn focus_follows_identity_and_labels_are_borrowed_again() {
    let mut set = SetList::demo();
    let first = set.cues[0].id;
    let mut state = mount(&set, (840, 540));
    for _ in 0..4 {
        state.handle_page(&queue::PAGE, Input::Tab(false));
    }
    state.handle_page(&queue::PAGE, Input::SpaceDown);
    set.apply(queue::Action::Reverse);
    set.cues.last_mut().unwrap().title = "Renamed in Rust".into();
    let mut labels = Labels::default();
    draw(&set, &mut state, &mut labels).unwrap();
    assert!(labels.0.contains(&"Renamed in Rust".into()));
    state.handle_page(&queue::PAGE, Input::SpaceUp);
    assert!(state.take_action().is_none());
    state.handle_page(&queue::PAGE, Input::Enter);
    let target = state.take_action().unwrap();
    assert_eq!(
        AppEvent::RowButton(target.control, target.key.unwrap()).action(queue::action),
        Some(queue::Action::Select { key: first })
    );
    let [x, y, w, h] = row_bounds(&state, first);
    let (x, y) = (x + w / 2, y + h / 2);
    state.handle_page(&queue::PAGE, Input::Down(x, y));
    set.apply(queue::Action::Remove);
    draw(&set, &mut state, &mut labels).unwrap();
    state.handle_page(&queue::PAGE, Input::Up(x, y));
    assert!(state.take_action().is_none());
    state.handle_page(&queue::PAGE, Input::Enter);
    assert!(state.take_action().is_none());
}

#[test]
/// Validate duplicate rollback, same-key text changes, resize, empty and repopulation.
fn reconcile_empty_resize_and_retry() {
    let mut set = SetList::demo();
    let mut state = mount(&set, (840, 540));
    let first = set.cues[0].id;
    let second = set.cues[1].id;
    let original = row_bounds(&state, second);
    let nodes = state.instances().as_ptr();
    set.cues[1].title = "Updated mix".into();
    let mut labels = Labels::default();
    draw(&set, &mut state, &mut labels).unwrap();
    assert!(labels.0.iter().any(|s| s == "Updated mix"));
    assert_eq!(nodes, state.instances().as_ptr());
    set.cues[1].id = first;
    let error = draw(&set, &mut state, &mut labels).unwrap_err();
    assert!(error.contains("duplicate row key"));
    assert_eq!(original, row_bounds(&state, second));
    set.cues[1].id = second;
    state.resize(&queue::PAGE, (375, 800)).unwrap();
    draw(&set, &mut state, &mut labels).unwrap();
    assert!(row_bounds(&state, second)[1] > row_bounds(&state, first)[1]);
    while set.apply(queue::Action::Remove) {}
    draw(&set, &mut state, &mut labels).unwrap();
    assert!(state
        .instances()
        .iter()
        .filter_map(|n| n.button)
        .all(|b| state.row_target(b).unwrap().key.is_none()));
    assert!(set.apply(queue::Action::Add));
    draw(&set, &mut state, &mut labels).unwrap();
    let key = set.cues[0].id;
    let [x, y, ..] = row_bounds(&state, key);
    state.handle_page(&queue::PAGE, Input::Down(x + 2, y + 2));
    state.handle_page(&queue::PAGE, Input::Up(x + 2, y + 2));
    assert_eq!(
        state
            .take_action()
            .and_then(|hit| hit.action(queue::action)),
        Some(queue::Action::Select { key })
    );
}

#[test]
/// Scrolling cancels capture, culls offscreen labels, tracks focus by key and clamps on shrink.
fn scrolling_keeps_paint_focus_and_input_together() {
    let mut set = SetList::demo();
    for _ in 0..15 {
        set.apply(queue::Action::Add);
    }
    let last = set.cues.last_mut().unwrap();
    last.title = "Last row in test".into();
    let key = last.id;
    set.selected = Some(1);
    let mut state = mount(&set, (375, 400));
    let mut labels = Labels::default();
    draw(&set, &mut state, &mut labels).unwrap();
    assert!(!labels.0.iter().any(|v| v == "Last row in test"));
    let [x, y, ..] = row_bounds(&state, 1);
    state.handle_page(&queue::PAGE, Input::Move(x + 2, y + 2));
    assert!(state.handle_page(&queue::PAGE, Input::Down(x + 2, y + 2)));
    let pressed = state
        .instances()
        .iter()
        .filter_map(|n| n.button)
        .find(|i| state.active(*i))
        .unwrap();
    assert!(state.handle_page(&queue::PAGE, Input::Scroll(30.0)));
    assert!(!state.active(pressed));
    let offset = state.scroll_y();
    state.handle_page(&queue::PAGE, Input::Down(372, 15));
    state.handle_page(&queue::PAGE, Input::Up(372, 15));
    assert_eq!(state.scroll_y(), offset);
    state.handle_page(&queue::PAGE, Input::Up(x + 2, y + 2));
    assert!(state.take_action().is_none());
    state.handle_page(&queue::PAGE, Input::TabEdge(true));
    let bottom = state.scroll_y();
    assert!(bottom > 400);
    assert!(!state.handle_page(&queue::PAGE, Input::PageDown));
    state.handle_page(&queue::PAGE, Input::Down(372, 399));
    state.handle_page(&queue::PAGE, Input::Move(372, 0));
    assert_eq!(state.scroll_y(), 0);
    state.handle_page(&queue::PAGE, Input::Up(372, 399));
    assert_eq!(state.scroll_y(), bottom);
    assert!(state.take_action().is_none());
    let mut labels = Labels::default();
    draw(&set, &mut state, &mut labels).unwrap();
    assert!(labels.0.iter().any(|v| v == "Last row in test"));
    let [x, y, w, h] = row_bounds(&state, key);
    assert!(y >= 0 && y + h <= 400);
    state.handle_page(&queue::PAGE, Input::Down(x + w / 2, y + h / 2));
    state.handle_page(&queue::PAGE, Input::Up(x + w / 2, y + h / 2));
    assert_eq!(
        state
            .take_action()
            .and_then(|hit| hit.action(queue::action)),
        Some(queue::Action::Select { key })
    );
    state.handle_page(&queue::PAGE, Input::Tab(false));
    assert!(state.scroll_y() < bottom);
    state.handle_page(&queue::PAGE, Input::Tab(true));
    let button = state
        .instances()
        .iter()
        .filter_map(|n| n.button)
        .find(|i| state.focus_visible(*i))
        .unwrap();
    assert_eq!(state.row_target(button).unwrap().key, Some(key));
    assert!(state.handle_page(&queue::PAGE, Input::SpaceDown));
    assert!(state.active(button));
    state.handle_page(&queue::PAGE, Input::SpaceUp);
    assert!(!state.active(button));
    assert_eq!(
        state
            .take_action()
            .and_then(|hit| hit.action(queue::action)),
        Some(queue::Action::Select { key })
    );
    set.cues.clear();
    draw(&set, &mut state, &mut labels).unwrap();
    assert_eq!(state.scroll_y(), 0);
}
