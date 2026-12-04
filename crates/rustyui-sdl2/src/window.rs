//! Create a logical SDL canvas and keep its texture creator alive for the painter.
use crate::SdlPainter;
/// Create a logical canvas and run the supplied host operation while all SDL resources are alive.
pub fn with_canvas<R>(
    title: &str,
    (w, h): (u32, u32),
    f: impl FnOnce(&sdl2::Sdl, &mut SdlPainter<'_>) -> Result<R, String>,
) -> Result<R, String> {
    let sdl = sdl2::init()?;
    let window = sdl
        .video()?
        .window(title, w, h)
        .position_centered()
        .resizable()
        .build()
        .map_err(|e| e.to_string())?;
    let mut canvas = window.into_canvas().build().map_err(|e| e.to_string())?;
    canvas.set_logical_size(w, h).map_err(|e| e.to_string())?;
    let creator = canvas.texture_creator();
    let mut painter = SdlPainter::new(canvas, &creator);
    f(&sdl, &mut painter)
}
