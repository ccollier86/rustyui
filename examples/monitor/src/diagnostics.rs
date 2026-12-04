//! Run the optional single-frame capture and render timing modes.
use crate::{capture, screen};
use std::{ffi::OsStr, time::Instant};

/// Execute the diagnostic selected by the first command-line argument.
pub fn run(option: &OsStr) -> Result<(), String> {
    rustyui_sdl2::with_canvas("Signal Desk", screen::SIZE, |_, view| {
        match option.to_str() {
            Some("--capture") => {
                let path = std::env::args_os()
                    .nth(2)
                    .ok_or("--capture needs a .ppm path")?;
                screen::paint(view)?;
                capture::save(&view.canvas, path.as_ref())?;
                view.canvas.present();
            }
            Some("--measure") => {
                let mut samples = Vec::with_capacity(600);
                for i in 0..720 {
                    let start = Instant::now();
                    screen::paint(view)?;
                    view.canvas.present();
                    if i >= 120 {
                        samples.push(start.elapsed().as_nanos());
                    }
                }
                samples.sort_unstable();
                println!("{} {}", samples[299], samples[569]);
            }
            _ => return Err(format!("unknown option {option:?}")),
        }
        Ok(())
    })
}
