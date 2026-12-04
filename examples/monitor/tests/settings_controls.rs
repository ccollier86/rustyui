//! Check modal focus, pointer blocking and roving tabs against the actual generated Settings page.
#![cfg(not(feature = "section"))]
use rustyui_canvas::{Command, Input, Interaction, Tab};
rustyui_canvas::views!();
use views::settings::PAGE;

struct User(Interaction);
impl User {
    /// Send one logical input and consume the optional app action emitted by this button.
    fn send(&mut self, input: Input) -> Option<views::settings::Action> {
        self.0.handle_page(&PAGE, input);
        self.0.take_activation().and_then(views::settings::action)
    }
    /// Click a point with a primary pointer.
    fn click(&mut self, x: i32, y: i32) -> Option<views::settings::Action> {
        self.send(Input::Down(x, y));
        self.send(Input::Up(x, y))
    }
    /// Locate the button with current keyboard focus in the compiled geometry.
    fn focus(&self) -> Option<usize> {
        (0..PAGE.controls.buttons.len()).find(|i| self.0.focus_visible(*i))
    }
}
#[test]
/// Keyboard focus stays in a modal and returns to its opener when Escape dismisses it.
fn drawer_contains_focus_and_blocks_background() {
    let mut user = User(Interaction::default());
    user.send(Input::Tab(false));
    user.send(Input::Tab(false));
    let opener = user.focus().unwrap();
    user.send(Input::Enter);
    let first = user.focus().unwrap();
    assert!(user.0.is_open("preferences"));
    assert_eq!(PAGE.behaviors[first].overlay, Some("preferences"));
    user.send(Input::Tab(true));
    let last = user.focus().unwrap();
    assert_ne!(first, last);
    assert!(matches!(
        PAGE.behaviors[last].command,
        Command::Close("preferences")
    ));
    user.send(Input::Tab(false));
    assert_eq!(user.focus(), Some(first));
    assert!(user.click(720, 400).is_none());
    assert!(user.0.is_open("preferences"));
    assert!(!user.0.is_open("reference"));
    user.send(Input::Tab(false));
    user.send(Input::Escape);
    assert_eq!(user.focus(), Some(opener));
    assert!(!user.0.is_open("preferences"));
}
#[test]
/// Tabs inside an open popover select one panel at a time and receive no input when it is closed.
fn group_arrows_and_escape_work() {
    let mut user = User(Interaction::default());
    for _ in 0..3 {
        user.send(Input::Tab(false));
    }
    let opener = user.focus().unwrap();
    user.send(Input::Enter);
    assert!(user.0.is_open("reference"));
    let a = Tab {
        group: "meter-tabs",
        panel: "loudness-panel",
        initial: true,
    };
    let b = Tab {
        panel: "stereo-panel",
        initial: false,
        ..a
    };
    assert!(user.0.tab_selected(a));
    user.send(Input::Arrow(false));
    assert!(user.0.tab_selected(b));
    assert!(!user.0.tab_selected(a));
    user.send(Input::Arrow(false));
    assert!(user.0.tab_selected(a));
    user.send(Input::TabEdge(true));
    assert!(user.0.tab_selected(b));
    user.send(Input::Escape);
    assert_eq!(user.focus(), Some(opener));
    user.send(Input::Arrow(true));
    assert!(user.0.tab_selected(b));
    assert!(!user.0.is_open("reference"));
}

#[test]
/// A drag stays captured outside the slider, clamps at its limits and cancels on focus loss.
fn slider_drags_and_cancellation() {
    let mut user = User(Interaction::default());
    user.click(120, 400);
    let mut edit = |input| {
        user.0.handle_page(&PAGE, input);
        user.0.take_change().and_then(|(i, v)| {
            user.0.set_range_value(i, v);
            views::settings::change(i, v)
        })
    };
    use views::settings::Change::Volume;
    assert_eq!(edit(Input::Down(934, 426)), Some(Volume(0)));
    assert_eq!(edit(Input::Move(1800, 900)), Some(Volume(100)));
    assert_eq!(edit(Input::Move(0, 0)), Some(Volume(0)));
    assert_eq!(edit(Input::Up(1076, 426)), Some(Volume(50)));
    assert_eq!(edit(Input::Move(2000, 0)), None);
    assert_eq!(edit(Input::Down(934, 426)), Some(Volume(0)));
    edit(Input::Blur);
    assert_eq!(edit(Input::Move(1800, 900)), None);
    assert_eq!(edit(Input::Up(1076, 426)), None);
}
