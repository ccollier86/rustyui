//! Exercise the reusable kit through the counter's generated native controls, model and paint function.
use super::{draw, home, update, AppEvent};
use rustyui_sdl2::canvas::{Face, Input, Interaction, Painter};

#[derive(Default)]
struct Labels(Vec<String>);
impl Painter for Labels {
    /// Accept geometry while collecting text from the real compiled paint function.
    fn rect(&mut self, _: i32, _: i32, _: u32, _: u32, _: u32) -> Result<(), String> {
        Ok(())
    }
    /// Record each visible label for the current frame.
    fn text(&mut self, _: i32, _: i32, _: Face, _: u16, _: u32, text: &str) -> Result<(), String> {
        self.0.push(text.into());
        Ok(())
    }
}

/// Repaint and synchronize controls with the ordinary Rust counter model.
fn frame(count: u64, state: &mut Interaction) -> Vec<String> {
    let mut labels = Labels::default();
    draw(&count, state, &mut labels).unwrap();
    labels.0
}
/// Click a point, dispatching an action exactly as the native host does.
fn click(state: &mut Interaction, count: &mut u64, x: i32, y: i32) -> bool {
    state.handle_page(&home::PAGE, Input::Down(x, y));
    state.handle_page(&home::PAGE, Input::Up(x, y));
    state
        .take_activation()
        .is_some_and(|i| update(count, AppEvent::Button(i)))
}

#[test]
/// Model changes affect painting, focus order, disabled controls, and clicks on conditional children together.
fn kit_controls_drive_the_counter() {
    let mut state = Interaction::default();
    let mut count = 0;
    let initial = frame(count, &mut state);
    assert!(initial.contains(&"0".into()) && !initial.contains(&"Undo".into()));
    assert!(!click(&mut state, &mut count, 270, 280));
    assert!(!click(&mut state, &mut count, 455, 280));
    state.handle_page(&home::PAGE, Input::Tab(false));
    state.handle_page(&home::PAGE, Input::Tab(false));
    state.handle_page(&home::PAGE, Input::Enter);
    assert!(frame(count, &mut state).contains(&"Count each completed work session.".into()));
    state.handle_page(&home::PAGE, Input::Escape);
    assert!(!frame(count, &mut state).contains(&"Count each completed work session.".into()));
    assert!(click(&mut state, &mut count, 60, 280));
    let active = frame(count, &mut state);
    assert!(active.contains(&"1".into()) && active.contains(&"Undo".into()));
    assert!(click(&mut state, &mut count, 270, 280));
    assert!(!frame(count, &mut state).contains(&"Undo".into()));
    assert!(click(&mut state, &mut count, 60, 280));
    frame(count, &mut state);
    assert!(click(&mut state, &mut count, 455, 280));
    assert_eq!(count, 0);
    frame(count, &mut state);
    state.handle_page(&home::PAGE, Input::Enter);
    assert_eq!(state.take_activation(), None);
}
