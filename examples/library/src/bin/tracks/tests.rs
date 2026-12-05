//! Exercise bounded native mounts, keyed flags, route retention and idle-loop worker delivery.
use super::*;
use rustyui_sdl2::canvas::{AccessibleControl, Destination, Input};

/// Synchronize catalog layout with the slice currently owned by Rust.
fn layout(app: &App, s: &mut Interaction) -> Result<(), String> {
    s.resize(&catalog::PAGE, (820, 560))?;
    catalog::layout_with_props(
        s,
        &catalog::Props {
            tracks: app.library.visible(),
            summary: None,
        },
    )
}
/// Resolve an authored accessible label and key against actual native hit geometry.
fn control(s: &Interaction, label: &str, key: Option<u64>) -> AccessibleControl {
    let mut result = None;
    catalog::visit_controls(s, |c| {
        if c.label == label && c.target.key == key {
            result = Some(c)
        }
    });
    result.unwrap_or_else(|| panic!("missing control {label} for {key:?}"))
}
/// Activate a mounted control through pointer input and consume its generated action.
fn click(s: &mut Interaction, label: &str, key: Option<u64>) -> Option<catalog::Action> {
    let c = control(s, label, key);
    let [x, y, w, h] = c.bounds;
    for event in [
        Input::Down(x + w / 2, y + h / 2),
        Input::Up(x + w / 2, y + h / 2),
    ] {
        s.handle_page(&catalog::PAGE, event);
    }
    s.take_action().and_then(catalog::action)
}
/// Read the native height of a track's conditional text.
fn detail_height(s: &Interaction, row: usize) -> i32 {
    let (i, _) = s
        .instances()
        .iter()
        .enumerate()
        .rfind(|(_, n)| n.row == row)
        .unwrap();
    s.bounds(i).unwrap()[3]
}

#[test]
/// Verify row identity across filtering, reordering, window recycling, removal and Back.
fn five_thousand_rows_share_a_bounded_mount_window() -> Result<(), String> {
    let mut app = App::new();
    app.library.load(Track::demo());
    let mut s = Interaction::default();
    layout(&app, &mut s)?;
    let mounted = |s: &Interaction| {
        s.instances()
            .iter()
            .filter_map(|n| s.row_target(n.button?)?.key)
            .collect::<std::collections::BTreeSet<_>>()
            .len()
    };
    assert_eq!(mounted(&s), 8);
    let mut visible_keys = std::collections::BTreeSet::new();
    catalog::visit_controls(&s, |control| {
        if let Some(key) = control.target.key {
            let [_, top, _, height] = control.bounds;
            assert!(top >= 0 && top + height <= 560);
            visible_keys.insert(key);
        }
    });
    assert!(visible_keys.contains(&1) && visible_keys.len() < mounted(&s));
    s.handle_page(&catalog::PAGE, Input::Scroll(8341.0));
    layout(&app, &mut s)?;
    assert_eq!(mounted(&s), 12);
    s.handle_page(&catalog::PAGE, Input::TabEdge(false));
    layout(&app, &mut s)?;
    s.handle_page(&catalog::PAGE, Input::Tab(true));
    layout(&app, &mut s)?;
    assert!(s.scroll_y() > 400_000);
    assert!(control(&s, "Album", Some(5000)).focused);
    s.handle_page(&catalog::PAGE, Input::Tab(false));
    layout(&app, &mut s)?;
    assert!(control(&s, "Reverse order", None).focused);
    s.handle_page(&catalog::PAGE, Input::TabEdge(false));
    layout(&app, &mut s)?;
    assert_eq!(mounted(&s), 8);
    assert_eq!(detail_height(&s, 0), 0);
    click(&mut s, "Details", Some(1));
    layout(&app, &mut s)?;
    assert!(detail_height(&s, 0) > 0);
    assert_eq!(detail_height(&s, 1), 0);
    app.library.filter();
    layout(&app, &mut s)?;
    assert!(detail_height(&s, 0) > 0);
    app.library.reverse();
    layout(&app, &mut s)?;
    assert_eq!(detail_height(&s, 0), 0);
    s.handle_page(&catalog::PAGE, Input::TabEdge(true));
    layout(&app, &mut s)?;
    assert!(s.scroll_y() > 200_000);
    assert!(s.instances().len() < 130);
    assert!(detail_height(&s, 2499) > 0);
    assert_eq!(
        click(&mut s, "Album", Some(1)),
        Some(catalog::Action::OpenAlbum { key: 1 })
    );
    let catalog_screen = app.history.screen();
    catalog_screen.suspend(s);
    app.history.push(Route::Album { id: 1 }, ());
    assert!(std::ptr::eq(app.history.screen().page(), &album::PAGE));
    assert!(app.history.back());
    let mut restored = app.history.screen().resume();
    assert!(restored.scroll_y() > 200_000);
    assert!(detail_height(&restored, 2499) > 0);
    app.library.load(Vec::new());
    layout(&app, &mut restored)?;
    assert_eq!(restored.scroll_y(), 0);
    app.library.load(Track::demo());
    layout(&app, &mut restored)?;
    restored.handle_page(&catalog::PAGE, Input::TabEdge(true));
    layout(&app, &mut restored)?;
    assert_eq!(detail_height(&restored, 2499), 0);
    Ok(())
}

#[derive(Default)]
struct Frame {
    labels: Vec<String>,
}
impl Painter for Frame {
    /// Accept native shape fills used by the kit controls and compiled icon.
    fn rect(&mut self, _: i32, _: i32, _: u32, _: u32, _: u32) -> Result<(), String> {
        Ok(())
    }
    /// Record the visible native label.
    fn text(
        &mut self,
        _: i32,
        _: i32,
        _: rustyui_sdl2::canvas::Face,
        _: u16,
        _: u32,
        label: &str,
    ) -> Result<(), String> {
        self.labels.push(label.into());
        Ok(())
    }
    /// Record text submitted with the single-line responsive fit policy.
    fn ellipsized(
        &mut self,
        _: (i32, i32, u32),
        _: rustyui_sdl2::canvas::Face,
        _: u16,
        _: u32,
        label: &str,
    ) -> Result<(), String> {
        self.labels.push(label.into());
        Ok(())
    }
}
#[test]
/// Preserve an expanded filtered-out row, release deleted state, and distinguish repeated detail routes.
fn backing_model_owns_membership_and_history() {
    let mut app = App::new();
    assert!(app.update(Update::Message(Track::demo())));
    let mut s = Interaction::default();
    s.resize(&catalog::PAGE, (820, 560)).unwrap();
    let frame = |app: &App, s: &mut Interaction| {
        let mut p = Frame::default();
        app.draw(s, &mut p).unwrap();
        p.labels
    };
    frame(&app, &mut s);
    click(&mut s, "Details", Some(2));
    let visible = |labels: &[String]| labels.iter().any(|s| s.ends_with("Album 2"));
    assert!(visible(&frame(&app, &mut s)));
    app.library.filter();
    assert!(!visible(&frame(&app, &mut s)));
    app.library.filter();
    assert!(visible(&frame(&app, &mut s)));
    app.library.load(vec![]);
    frame(&app, &mut s);
    app.library.load(Track::demo());
    assert!(!visible(&frame(&app, &mut s)));
    let open = control(&s, "Album", Some(2)).target;
    assert!(app.update(Update::Input(rustyui_sdl2::AppEvent::RowButton(
        open.control,
        2
    ))));
    assert_eq!(*app.history.route(), Route::Album { id: 2 });
    let first = app.history.screen();
    let mut detail = first.resume();
    detail.resize(first.page(), (820, 560)).unwrap();
    let before = frame(&app, &mut detail);
    assert!(before.contains(&"Album 2".into()));
    assert!(before.contains(&"Album actions".into()));
    assert!(!before.contains(&"Next album".into()));
    let mut menu = None;
    album::visit_controls(&detail, |c| {
        if c.label == "Album actions" {
            menu = Some(c.bounds)
        }
    });
    let [x, y, w, h] = menu.unwrap();
    detail.handle_page(first.page(), Input::Down(x + w / 2, y + h / 2));
    detail.handle_page(first.page(), Input::Up(x + w / 2, y + h / 2));
    assert!(frame(&app, &mut detail).contains(&"Next album".into()));
    let mut next = None;
    album::visit_controls(&detail, |c| {
        if c.label == "Next album" {
            next = Some(c.target.control)
        }
    });
    assert!(app.update(Update::Input(rustyui_sdl2::AppEvent::Button(next.unwrap()))));
    assert_eq!(*app.history.route(), Route::Album { id: 3 });
    assert!(first != app.history.screen());
    assert!(app.history.back());
    assert_eq!(*app.history.route(), Route::Album { id: 2 });
    let original = app.history.screen();
    app.history.push(Route::Album { id: 2 }, ());
    assert!(original != app.history.screen());
}

#[path = "revision_test.rs"]
mod revision_test;
