//! Verify that changing width reuses native text metrics and retained labels stay bounded.
use super::*;
use crate::typeface::Typefaces;

#[test]
/// Compare every fitted result with a fresh measurement across widths, fonts, changing labels and cache eviction.
fn cached_measurements_follow_content_and_font() -> Result<(), String> {
    let mut fonts = Typefaces::default();
    let mut fitter = LineFitter::default();
    for (face, size, text) in [
        (Face::Sans, 16, "Ame\u{0301}lie in AV"),
        (Face::Sans, 16, "New title"),
        (Face::Sans, 22, "New title"),
        (Face::Bold, 22, "New title"),
    ] {
        let font = fonts.font(face)?;
        for width in [0, 12, 35, 52, 300, 20, 800] {
            let fresh =
                Line::measure(font, size, text, Some(width as f32))?.fit(text, width as f32);
            assert_eq!(fitter.fit(face, size, text, width, font)?, fresh);
        }
    }
    assert_eq!(fitter.entries.len(), 4);
    let font = fonts.font(Face::Sans)?;
    for i in 0..MAX_LABELS + 5 {
        fitter.fit(Face::Sans, 16, &format!("Track {i}"), 80, font)?;
    }
    assert_eq!(fitter.entries.len(), MAX_LABELS);
    let oversized = "a".repeat(MAX_CACHEABLE_BYTES + 1);
    assert_eq!(fitter.fit(Face::Sans, 16, &oversized, 20, font)?, "…");
    assert!(fitter.entries.iter().all(|e| e.text != oversized));
    Ok(())
}
