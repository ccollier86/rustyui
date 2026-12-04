//! Start Signal Desk with the compiled screen and an application-owned session title.
mod capture;
mod diagnostics;
#[cfg(all(test, not(feature = "section")))]
mod interaction_test;
#[cfg(all(test, not(feature = "section")))]
mod navigation_test;
#[cfg(not(feature = "section"))]
mod session;
#[cfg(not(feature = "section"))]
mod settings;
#[cfg(not(feature = "section"))]
mod signal;
#[cfg(not(feature = "section"))]
mod sound;
#[cfg(not(feature = "section"))]
mod transport;

#[cfg(feature = "handwritten")]
#[path = "manual.rs"]
mod legacy;
#[cfg(feature = "handwritten")]
mod screen {
    pub use crate::legacy::{paint, SIZE};
    pub const CONTROLS: rustyui_canvas::Controls = rustyui_canvas::Controls {
        buttons: &[],
        popovers: &[],
    };
    /// Draw the existing static section on an event-driven host.
    pub fn paint_state(
        p: &mut impl rustyui_canvas::Painter,
        _: &rustyui_canvas::Interaction,
    ) -> Result<(), String> {
        paint(p)
    }
}
#[cfg(not(feature = "section"))]
rustyui_canvas::views!();
#[cfg(not(feature = "section"))]
use views::midnight as screen;
#[cfg(all(feature = "section", not(feature = "handwritten")))]
mod screen {
    include!(concat!(env!("OUT_DIR"), "/stereo.rs"));
}

/// Run the interactive app by default, or capture a reference frame with the diagnostic arguments.
fn main() -> Result<(), String> {
    if let Some(option) = std::env::args_os().nth(1) {
        return diagnostics::run(&option);
    }
    #[cfg(not(feature = "section"))]
    {
        session::run()
    }
    #[cfg(feature = "section")]
    {
        rustyui_sdl2::run(
            "Signal Desk",
            screen::SIZE,
            &screen::CONTROLS,
            (),
            |_, _| false,
            |_, s, p| screen::paint_state(p, s),
        )
    }
}
