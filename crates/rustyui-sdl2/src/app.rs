//! Schedule native frames and route input to the active page in a single SDL window.
use crate::{translate, with_canvas, AppEvent, Event, SdlPainter};
use rustyui_canvas::{Controls, Interaction, Page};
use sdl2::{
    event::WindowEvent,
    mouse::{Cursor, SystemCursor},
    pixels::Color,
};
/// Run a window with an application-owned model. Return true from update to request a redraw.
pub fn run<M>(
    title: &str,
    size: (u32, u32),
    controls: &Controls,
    model: M,
    update: impl FnMut(&mut M, AppEvent<'_>) -> bool,
    draw: impl FnMut(&M, &Interaction, &mut SdlPainter<'_>) -> Result<(), String>,
) -> Result<(), String> {
    run_scheduled(title, size, controls, model, |_| None, update, draw)
}

/// Wait for input or the model's next deadline. Returning None from deadline sleeps until input.
pub fn run_scheduled<M>(
    title: &str,
    size: (u32, u32),
    controls: &Controls,
    model: M,
    deadline: impl Fn(&M) -> Option<std::time::Instant>,
    update: impl FnMut(&mut M, AppEvent<'_>) -> bool,
    draw: impl FnMut(&M, &Interaction, &mut SdlPainter<'_>) -> Result<(), String>,
) -> Result<(), String> {
    let page = Page::new(title, size, controls);
    let mut draw = draw;
    run_app(
        model,
        |_| &page,
        deadline,
        update,
        |m, state, p| draw(m, state, p),
    )
}

/// Run a multi-page native app in one window. The model selects a stable page descriptor.
/// Switching pages resets transient input and updates the logical canvas and window title.
pub fn run_app<'a, M>(
    model: M,
    page_for: impl Fn(&M) -> &'a Page<'a>,
    deadline: impl Fn(&M) -> Option<std::time::Instant>,
    update: impl FnMut(&mut M, AppEvent<'_>) -> bool,
    draw: impl FnMut(&M, &mut Interaction, &mut SdlPainter<'_>) -> Result<(), String>,
) -> Result<(), String> {
    run_loop(
        model,
        |m| (page_for(m), ()),
        deadline,
        |_, _| Ok(update),
        |_, _, state| *state = Interaction::default(),
        draw,
    )
}

/// Drive both host entry points with one blocking event loop and a complete destination identity.
pub(crate) fn run_loop<'a, M, K: Eq, U>(
    mut model: M,
    select: impl Fn(&M) -> (&'a Page<'a>, K),
    deadline: impl Fn(&M) -> Option<std::time::Instant>,
    install: impl FnOnce(&sdl2::Sdl, &mut M) -> Result<U, String>,
    switch: impl Fn(&K, &K, &mut Interaction),
    mut draw: impl FnMut(&M, &mut Interaction, &mut SdlPainter<'_>) -> Result<(), String>,
) -> Result<(), String>
where
    U: FnMut(&mut M, AppEvent<'_>) -> bool,
{
    let (mut page, mut key) = select(&model);
    let changed = |model: &M, page: &Page<'_>, key: &K| {
        let (next, k) = select(model);
        !std::ptr::eq(next, page) || &k != key
    };
    with_canvas(page.title, page.size, |sdl, view| {
        let mut update = install(sdl, &mut model)?;
        let mut pump = sdl.event_pump()?;
        let video = sdl.video()?;
        let text = video.text_input();
        let mut keyboard_active = true;
        let mut state = Interaction::default();
        let arrow = Cursor::from_system(SystemCursor::Arrow).ok();
        let hand = Cursor::from_system(SystemCursor::Hand).ok();
        let mut hand_active = false;
        let mut controllers = None;
        let mut controllers_enabled = false;
        let mut queued = None;
        let mut reported_to: Option<(&Page<'_>, bool)> = None;
        loop {
            let (next, next_key) = select(&model);
            if !std::ptr::eq(next, page) || next_key != key {
                state.handle_page(page, rustyui_canvas::Input::Blur);
                switch(&key, &next_key, &mut state);
                key = next_key;
                view.canvas
                    .window_mut()
                    .set_title(next.title)
                    .map_err(|e| e.to_string())?;
                view.canvas
                    .set_logical_size(next.size.0, next.size.1)
                    .map_err(|e| e.to_string())?;
                page = next;
            }
            if page.reflow.is_some() {
                let (w, h) = view.canvas.window().size();
                let size = (w.max(1), h.max(1));
                if view.canvas.logical_size() != size {
                    view.canvas
                        .set_logical_size(size.0, size.1)
                        .map_err(|e| e.to_string())?;
                }
                state.resize(page, size)?;
            }
            view.canvas.set_draw_color(Color::RGB(20, 22, 19));
            view.canvas.clear();
            draw(&model, &mut state, view)?;
            let modal = state.has_top_layer();
            let (input_page, state) = state.input_layer(page);
            if controllers_enabled != state.directional_navigation() {
                controllers_enabled = state.directional_navigation();
                controllers = controllers_enabled
                    .then(|| crate::controllers::Controllers::new(sdl))
                    .flatten();
            }
            let hovered = state.has_hovered_control();
            if hovered != hand_active {
                if let Some(cursor) = if hovered { &hand } else { &arrow } {
                    cursor.set();
                }
                hand_active = hovered;
            }
            if state.editing_text(input_page) && keyboard_active {
                if !text.is_active() {
                    text.start();
                }
            } else if text.is_active() {
                text.stop();
            }
            view.canvas.present();
            loop {
                let mut dirty = false;
                let event = if let Some(event) = queued.take() {
                    event
                } else if let Some(at) = deadline(&model) {
                    let now = std::time::Instant::now();
                    if now >= at {
                        dirty = update(&mut model, AppEvent::Tick(now));
                        if changed(&model, page, &key) {
                            break;
                        }
                        if dirty {
                            // Reconcile a model-driven layer change before translating the next input.
                            queued = pump.poll_event();
                            break;
                        }
                        match pump.poll_event() {
                            Some(e) => e,
                            None => continue,
                        }
                    } else {
                        let ms = (at - now).as_millis().clamp(1, u32::MAX as u128) as u32;
                        let Some(e) = pump.wait_event_timeout(ms) else {
                            continue;
                        };
                        e
                    }
                } else {
                    pump.wait_event()
                };
                if let Some((owner, was_modal)) = reported_to.take() {
                    if !std::ptr::eq(owner, input_page) || was_modal != modal {
                        continue;
                    }
                } else {
                    if let Some(controllers) = &mut controllers {
                        controllers.handle(&event);
                    }
                    dirty = update(&mut model, AppEvent::Platform(&event));
                }
                match event {
                    Event::Quit { .. }
                    | Event::Window {
                        win_event: WindowEvent::Close,
                        ..
                    } => return Ok(()),
                    Event::Window {
                        win_event:
                            WindowEvent::Exposed
                            | WindowEvent::Resized(..)
                            | WindowEvent::SizeChanged(..)
                            | WindowEvent::Restored,
                        ..
                    } => break,
                    _ => (),
                }
                if changed(&model, page, &key) {
                    break;
                }
                if let Event::Window { win_event, .. } = &event {
                    match win_event {
                        WindowEvent::FocusLost => {
                            keyboard_active = false;
                            text.stop();
                            state.compose_text("");
                        }
                        WindowEvent::FocusGained => {
                            keyboard_active = true;
                            break;
                        }
                        _ => (),
                    }
                }
                if dirty
                    && (translate(&event).is_some()
                        || matches!(event, Event::TextEditing { .. } | Event::TextInput { .. }))
                {
                    // Deliver the raw event once. Replay its native input only if the same layer survives.
                    reported_to = Some((input_page, modal));
                    queued = Some(event);
                    break;
                }
                if keyboard_active
                    && state.editing_text(input_page)
                    && crate::text_input::handle(&event, state, &video, |source, value| {
                        update(&mut model, AppEvent::Text(source, value));
                    })?
                {
                    break;
                }
                let mut input_changed = false;
                if let Some(input) = translate(&event) {
                    let handled = std::cell::Cell::new(false);
                    if let Some(command) = rustyui_canvas::NavigationKey::from_input(input)
                        .filter(|_| state.directional_navigation())
                    {
                        dirty |= update(
                            &mut model,
                            AppEvent::Navigate(crate::Navigation {
                                key: command,
                                focused: state.focused_target(),
                                row_path: state.focused_row_path(),
                                handled: &handled,
                            }),
                        );
                        if changed(&model, page, &key) {
                            break;
                        }
                    }
                    if !handled.get() {
                        input_changed = state.handle_page(input_page, input);
                    }
                }
                for edit in state.take_open_edits() {
                    if let rustyui_canvas::Edit::Open { panel, open } = edit {
                        dirty |= update(&mut model, AppEvent::Overlay(panel, open));
                        if changed(&model, page, &key) {
                            break;
                        }
                    }
                }
                if changed(&model, page, &key) {
                    break;
                }
                let path = state.activated_row_path().map(<[u64]>::to_vec);
                if let Some(action) = state.take_action() {
                    let event = if let Some(keys) = path {
                        AppEvent::NestedButton(action.control, keys)
                    } else {
                        match action.key {
                            Some(key) => AppEvent::RowButton(action.control, key),
                            None => AppEvent::Button(action.control),
                        }
                    };
                    dirty |= update(&mut model, event);
                }
                if let Some((index, value)) = state.take_change() {
                    dirty |= update(&mut model, AppEvent::Value(index, value));
                }
                if input_changed || dirty || changed(&model, page, &key) {
                    break;
                }
            }
        }
    })
}
