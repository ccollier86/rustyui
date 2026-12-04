//! Verify that changing width reuses native text metrics and retained labels stay bounded.
use super::*;
use crate::typeface::Typefaces;

#[test]
/// Measure a precise word boundary and verify that only the last overflowing line receives the ellipsis.
fn paragraphs_fit_words_and_ellipsize_the_last_line() -> Result<(), String> {
    let mut fonts = Typefaces::default();
    let font = fonts.font(Face::Sans)?;
    let width = Line::measure(font, 16, "quiet night", None)?.width.ceil() as u32;
    let lines = wrap(
        font,
        16,
        "quiet  night\tquiet night and more to follow",
        width,
        2,
    )?;
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0], "quiet night");
    assert!(lines[1].ends_with('…'));
    for line in lines {
        assert!(Line::measure(font, 16, &line, None)?.width <= width as f32);
    }
    assert_eq!(wrap(font, 16, "short", width, 2)?, ["short"]);
    Ok(())
}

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
