//! Guard input ownership when a deadline or raw host event opens a modal between SDL frames.
use rustyui_sdl2::{canvas::NavigationKey, AppEvent, Event};
use sdl2::controller::Button;
use std::time::{Duration, Instant};
rustyui_sdl2::views!();
use views::{tv_categories as drawer, tv_live as guide};

#[derive(Default)]
struct Model {
    phase: u8,
    open: bool,
    raw_activations: u8,
    choices: u8,
}

#[test]
/// Translate queued input after a deadline opens the panel and consume the raw event that reopens it.
fn recheck_owner_before_native_dispatch() -> Result<(), String> {
    std::env::set_var("SDL_VIDEODRIVER", "dummy");
    std::env::set_var("SDL_RENDER_DRIVER", "software");
    let sdl = sdl2::init()?;
    let events = sdl.event()?;
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut sent = None;
    rustyui_sdl2::run_app(
        Model::default(),
        |_| &guide::PAGE,
        |m| {
            Some(if m.phase == 0 {
                Instant::now()
            } else {
                deadline
            })
        },
        |m, event| match &event {
            AppEvent::Tick(now) => {
                assert!(*now < deadline, "timed out in phase {}", m.phase);
                m.open = true;
                m.phase = 1;
                true
            }
            AppEvent::Platform(Event::ControllerButtonDown {
                button: Button::A, ..
            }) => {
                m.raw_activations += 1;
                if m.phase == 2 {
                    m.open = true;
                    m.phase = 3;
                    return true;
                }
                false
            }
            AppEvent::Navigate(nav) if nav.key == NavigationKey::Back && m.open => {
                nav.consume();
                assert_eq!((m.phase, m.raw_activations, m.choices), (3, 2, 1));
                m.open = false;
                m.phase = 4;
                true
            }
            AppEvent::Button(_) | AppEvent::RowButton(_, _) => {
                assert_eq!(m.phase, 1, "activation crossed a layer change");
                assert_eq!(
                    event.action(drawer::action),
                    Some(drawer::Action::Choose { key: 7 })
                );
                m.choices += 1;
                m.open = false;
                m.phase = 2;
                true
            }
            _ => false,
        },
        |m, s, p| {
            if !s.has_top_layer() && s.focused_target().is_none() {
                s.focus_action(&guide::PAGE, guide::action, guide::Action::Expand);
            }
            let choices = [drawer::CategoriesItem {
                id: 7,
                name: "All",
                locked: false,
                selected: true,
            }];
            s.paint_layers(
                p,
                &guide::Props::default(),
                m.open.then_some(&drawer::Props {
                    categories: &choices,
                }),
            )?;
            if sent == Some(m.phase) {
                return Ok(());
            }
            sent = Some(m.phase);
            let button = match m.phase {
                0 | 2 => Button::A,
                3 => Button::B,
                4 => return events.push_event(Event::Quit { timestamp: 0 }),
                _ => return Ok(()),
            };
            events.push_event(Event::ControllerButtonDown {
                timestamp: 0,
                which: 0,
                button,
            })
        },
    )
}
