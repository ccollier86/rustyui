//! Record the actual SDL framebuffer in portable RGB format for pixel comparisons.
use sdl2::{pixels::PixelFormatEnum, render::WindowCanvas};
use std::{
    io::{BufWriter, Write},
    path::Path,
};

/// Read pixels before presentation and write the complete image to the supplied PPM path.
pub fn save(canvas: &WindowCanvas, path: &Path) -> Result<(), String> {
    let (w, h) = canvas.output_size()?;
    let pixels = canvas.read_pixels(None, PixelFormatEnum::RGB24)?;
    let file = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut out = BufWriter::new(file);
    write!(out, "P6\n{w} {h}\n255\n")
        .and_then(|_| out.write_all(&pixels))
        .and_then(|_| out.flush())
        .map_err(|e| e.to_string())
}
