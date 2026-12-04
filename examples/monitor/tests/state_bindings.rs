//! Exercise controlled edits and instance-private state through the compiled Signal Desk settings page.
#![cfg(not(feature = "section"))]
use rustyui_canvas::{Command, Edit, Face, Input, Interaction, Painter};
rustyui_canvas::views!();
use views::settings::{self, Change, Model, PAGE};

#[derive(Default)]
struct Audio {
    gain: i32,
}
#[derive(Default)]
struct Preferences {
    drawer: bool,
    audio: Audio,
}
rustyui_canvas::bind_model!(settings for Preferences {
    playback_open => drawer,
    volume => audio.gain,
});

#[derive(Default)]
struct Captions(Vec<String>);
impl Painter for Captions {
    /// Accept native shape draws while recording the page's rendered labels.
    fn rect(&mut self, _: i32, _: i32, _: u32, _: u32, _: u32) -> Result<(), String> {
        Ok(())
    }
    /// Record the visible text in paint order.
    fn text(&mut self, _: i32, _: i32, _: Face, _: u16, _: u32, s: &str) -> Result<(), String> {
        self.0.push(s.into());
        Ok(())
    }
    /// Accept native modal compositing.
    fn backdrop(&mut self, _: (u32, u32)) -> Result<(), String> {
        Ok(())
    }
}

/// Paint using the real generated adapter, leaving all read-only labels at their authored defaults.
fn paint(model: &Preferences, ui: &mut Interaction) -> Vec<String> {
    let mut labels = Captions::default();
    settings::paint_with_props(&mut labels, ui, &model.bound_props()).unwrap();
    labels.0
}

/// Click the center of a control that matches the supplied native behavior.
fn click(ui: &mut Interaction, matches: impl Fn(Command) -> bool, nth: usize) {
    let index = PAGE
        .behaviors
        .iter()
        .enumerate()
        .filter(|(_, b)| matches(b.command))
        .nth(nth)
        .unwrap()
        .0;
    let [x, y, w, h] = PAGE.controls.buttons[index].bounds;
    ui.handle_page(&PAGE, Input::Down(x + w / 2, y + h / 2));
    ui.handle_page(&PAGE, Input::Up(x + w / 2, y + h / 2));
}

#[test]
/// Rust opens a drawer and sets a slider; keyboard changes and dismissal reach the same fields once.
fn model_and_controls_share_one_value() {
    let mut model = Preferences::default();
    let mut ui = Interaction::default();
    model.drawer = true;
    paint(&model, &mut ui);
    assert!(ui.is_open("preferences"));
    assert_eq!(ui.take_open_edits().count(), 0);
    click(&mut ui, |c| matches!(c, Command::Range(_)), 0);
    ui.take_change();
    model.audio.gain = 73;
    paint(&model, &mut ui);
    ui.handle_page(&PAGE, Input::Arrow(false));
    let (control, value) = ui.take_change().unwrap();
    let edit = settings::edit(Edit::Range { control, value }).unwrap();
    assert_eq!(edit, Change::Volume(74));
    assert!(model.apply_change(edit));
    assert!(!model.apply_change(edit));
    assert_eq!(model.audio.gain, 74);

    let [x, y, _, h] = PAGE.controls.buttons[control].bounds;
    ui.handle_page(&PAGE, Input::Down(x + 1, y + h / 2));
    ui.take_change();
    ui.handle_page(&PAGE, Input::Escape);
    let edits: Vec<_> = ui.take_open_edits().filter_map(settings::edit).collect();
    assert_eq!(edits, [Change::PlaybackOpen(false)]);
    ui.handle_page(&PAGE, Input::Move(x + 50, y + h / 2));
    assert!(
        ui.take_change().is_none(),
        "dismissed slider retained its pointer capture"
    );
    assert!(model.apply_change(edits[0]));
    paint(&model, &mut ui);
    assert!(!ui.is_open("preferences"));
    assert_eq!(ui.take_open_edits().count(), 0);
    click(&mut ui, |c| matches!(c, Command::Show("preferences")), 0);
    assert_eq!(
        ui.take_open_edits()
            .filter_map(settings::edit)
            .collect::<Vec<_>>(),
        [Change::PlaybackOpen(true)]
    );
    // The model can reject a proposal by keeping its existing value.
    paint(&model, &mut ui);
    assert!(!ui.is_open("preferences"));
}

#[test]
/// Two disclosures keep distinct state through close/reopen; a fresh page starts with new defaults.
fn disclosures_are_private_to_each_mounted_instance() {
    let mut model = Preferences {
        drawer: true,
        ..Default::default()
    };
    let mut ui = Interaction::default();
    let help = |ui: &mut Interaction, model: &Preferences| {
        let labels = paint(model, ui);
        [
            labels.iter().any(|s| s == "Sets preview volume."),
            labels.iter().any(|s| s == "Shows stereo peaks."),
        ]
    };
    assert_eq!(help(&mut ui, &model), [false, false]);
    let toggle = |c| matches!(c, Command::Toggle(_));
    click(&mut ui, toggle, 0);
    assert_eq!(help(&mut ui, &model), [true, false]);
    click(&mut ui, toggle, 1);
    assert_eq!(help(&mut ui, &model), [true, true]);
    click(&mut ui, toggle, 0);
    assert_eq!(help(&mut ui, &model), [false, true]);
    model.drawer = false;
    assert_eq!(help(&mut ui, &model), [false, false]);
    model.drawer = true;
    assert_eq!(help(&mut ui, &model), [false, true]);
    assert_eq!(help(&mut Interaction::default(), &model), [false, false]);
}

#[test]
/// Invalid model snapshots leave the current panel intact; an unrelated uncontrolled panel remains usable.
fn conflicting_controlled_panels_fail_before_mutating() {
    let mut ui = Interaction::default();
    ui.sync_open(&PAGE, &[("reference", Some(true))]).unwrap();
    assert!(ui
        .sync_open(
            &PAGE,
            &[("preferences", Some(true)), ("restart-confirm", Some(true))]
        )
        .is_err());
    assert!(ui.is_open("reference"));
    ui.sync_open(&PAGE, &[("preferences", Some(false))])
        .unwrap();
    assert!(ui.is_open("reference"));
    assert!(ui.sync_open(&PAGE, &[("missing", Some(true))]).is_err());
    assert!(ui.is_open("reference"));
}

#[test]
/// A generated draft stores edits independently and exposes the same props as a domain model.
fn owned_draft_uses_the_same_change_contract() {
    let saved = settings::FormState {
        playback_open: false,
        volume: 50,
    };
    let mut draft = saved.clone();
    assert!(draft.apply_change(Change::Volume(74)));
    assert_eq!(draft.bound_props().volume, Some(74));
    assert_eq!(saved.volume, 50);
    assert!(draft.apply_change(Change::PlaybackOpen(true)));
    assert!(!draft.apply_change(Change::PlaybackOpen(true)));
}
