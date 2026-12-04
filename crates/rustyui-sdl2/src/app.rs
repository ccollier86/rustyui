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
    mut model: M,
    page_for: impl Fn(&M) -> &'a Page<'a>,
    deadline: impl Fn(&M) -> Option<std::time::Instant>,
    mut update: impl FnMut(&mut M, AppEvent<'_>) -> bool,
    mut draw: impl FnMut(&M, &mut Interaction, &mut SdlPainter<'_>) -> Result<(), String>,
) -> Result<(), String> {
    let mut page = page_for(&model);
    with_canvas(page.title, page.size, |sdl, view| {
        let mut pump = sdl.event_pump()?;
        let mut state = Interaction::default();
        let arrow = Cursor::from_system(SystemCursor::Arrow).ok();
        let hand = Cursor::from_system(SystemCursor::Hand).ok();
        let mut hand_active = false;
        loop {
            let next = page_for(&model);
            if !std::ptr::eq(next, page) {
                view.canvas
                    .window_mut()
                    .set_title(next.title)
                    .map_err(|e| e.to_string())?;
                view.canvas
                    .set_logical_size(next.size.0, next.size.1)
                    .map_err(|e| e.to_string())?;
                state = Interaction::default();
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
            let hovered = state.has_hovered_control();
            if hovered != hand_active {
                if let Some(cursor) = if hovered { &hand } else { &arrow } {
                    cursor.set();
                }
                hand_active = hovered;
            }
            view.canvas.present();
            loop {
                let mut dirty = false;
                let event = if let Some(at) = deadline(&model) {
                    let now = std::time::Instant::now();
                    if now >= at {
                        dirty = update(&mut model, AppEvent::Tick(now));
                        if !std::ptr::eq(page_for(&model), page) {
                            break;
                        }
                        match pump.poll_event() {
                            Some(e) => e,
                            None if dirty => break,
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
                dirty |= update(&mut model, AppEvent::Platform(&event));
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
                if !std::ptr::eq(page_for(&model), page) {
                    break;
                }
                let changed = translate(&event).is_some_and(|input| state.handle_page(page, input));
                for edit in state.take_open_edits() {
                    if let rustyui_canvas::Edit::Open { panel, open } = edit {
                        dirty |= update(&mut model, AppEvent::Overlay(panel, open));
                        if !std::ptr::eq(page_for(&model), page) {
                            break;
                        }
                    }
                }
                if !std::ptr::eq(page_for(&model), page) {
                    break;
                }
                if let Some(action) = state.take_action() {
                    let event = match action.key {
                        Some(key) => AppEvent::RowButton(action.control, key),
                        None => AppEvent::Button(action.control),
                    };
                    dirty |= update(&mut model, event);
                }
                if let Some((index, value)) = state.take_change() {
                    dirty |= update(&mut model, AppEvent::Value(index, value));
                }
                if changed || dirty || !std::ptr::eq(page_for(&model), page) {
                    break;
                }
            }
        }
    })
}
