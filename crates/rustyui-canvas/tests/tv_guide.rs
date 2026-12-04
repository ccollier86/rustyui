//! Verify interval navigation and app-selected targets against an irregular two-channel guide.
use rustyui_canvas::{Button, Controls, Input, Interaction, Page};

#[test]
/// Return across different-width programmes at the original time, skipping disabled and hidden targets.
fn traversal_preserves_time_and_respects_availability() {
    let controls = Controls {
        buttons: &[
            Button {
                bounds: [0, 0, 300, 32],
                target: None,
            },
            Button {
                bounds: [0, 40, 40, 32],
                target: None,
            },
            Button {
                bounds: [40, 40, 40, 32],
                target: None,
            },
            Button {
                bounds: [80, 40, 220, 32],
                target: None,
            },
            Button {
                bounds: [0, 80, 160, 32],
                target: None,
            },
            Button {
                bounds: [160, 80, 140, 32],
                target: None,
            },
        ],
        popovers: &[],
    };
    let page = Page::new("Guide", (300, 120), &controls);
    let mut state = Interaction::default();
    state.set_directional_navigation(true);
    assert!(state.focus_action(&page, Some, 2usize));
    for (input, expected) in [
        (Input::Vertical(false), 4),
        (Input::Vertical(true), 2),
        (Input::Vertical(true), 0),
        (Input::Vertical(false), 2),
        (Input::Arrow(false), 3),
        (Input::Vertical(false), 5),
    ] {
        state.handle_page(&page, input);
        assert_eq!(state.focused_target().unwrap().control, expected);
        assert!(state.take_action().is_none());
    }
    state.set_control_hidden(2, true);
    state.set_available(&page, 3, false);
    assert!(!state.focus_action(&page, Some, 2usize));
    assert!(!state.focus_action(&page, Some, 3usize));
    assert!(state.focus_action(&page, Some, 1usize));
    state.handle_page(&page, Input::Enter);
    assert_eq!(state.take_action().unwrap().control, 1);
}
