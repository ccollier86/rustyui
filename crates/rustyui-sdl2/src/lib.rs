//! Run a compiled RustyUI screen on SDL2 or embed its painter and input adapter in an existing host.
mod app;
mod controllers;
mod event;
mod frontend;
mod messages;
mod navigation;
mod text_input;
pub use frontend::{run_frontend, Update};
pub use messages::UiSender;
pub use navigation::Navigation;
pub use text_input::{handle_editor_event, sync_editor_session};
mod icon_texture;
mod input;
mod line_fit;
mod painter;
mod panel;
mod paragraph;
mod software_image;
mod texture;
mod typeface;
mod window;
pub use app::{run, run_app, run_scheduled};
pub use event::AppEvent;
pub use input::translate;
pub use painter::SdlPainter;
pub use sdl2::event::Event;
pub use window::with_canvas;

/// Canvas primitives and the generated views macro for SDL applications.
pub use rustyui_canvas::{self as canvas, bind_model, bind_row, views};
