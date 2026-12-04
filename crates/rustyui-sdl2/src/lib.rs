//! Run a compiled RustyUI screen on SDL2 or embed its painter and input adapter in an existing host.
mod app;
mod event;
mod frontend;
mod messages;
pub use frontend::{run_frontend, Update};
pub use messages::UiSender;
mod input;
mod line_fit;
mod painter;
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
