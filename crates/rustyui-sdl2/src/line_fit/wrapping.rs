//! Wrap collapsed text at measured word or grapheme boundaries and truncate its last visible line.
use super::Line;
use ab_glyph::FontArc;
use unicode_segmentation::UnicodeSegmentation;

/// Collapse ASCII whitespace consistently for paragraph measurement and painting.
pub(crate) fn collapsed(source: &str) -> std::borrow::Cow<'_, str> {
    let trimmed = source.trim_ascii();
    if trimmed
        .bytes()
        .all(|b| !b.is_ascii_whitespace() || b == b' ')
        && !trimmed.contains("  ")
    {
        trimmed.into()
    } else {
        trimmed
            .split_ascii_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .into()
    }
}
/// Fit at most the requested number of lines with the same font metrics and ellipsis as single-line labels.
pub(crate) fn wrap(
    font: &FontArc,
    size: u16,
    source: &str,
    width: u32,
    limit: usize,
) -> Result<Vec<String>, String> {
    let text = collapsed(source);
    let mut remaining = text.as_ref();
    let mut lines = Vec::new();
    while !remaining.is_empty() && lines.len() < limit {
        let measured = Line::measure(font, size, remaining, Some(width as f32))?;
        if measured.width <= width as f32 || lines.len() + 1 == limit {
            lines.push(measured.fit(remaining, width as f32).into_owned());
            break;
        }
        let fits = measured.cuts.last().map_or(0, |(end, _)| *end);
        let end = if remaining[fits..].starts_with(' ') {
            fits
        } else if let Some(split) = remaining[..fits].rfind(' ') {
            split
        } else if fits > 0 {
            fits
        } else {
            remaining.graphemes(true).next().unwrap().len()
        };
        lines.push(remaining[..end].to_owned());
        remaining = remaining[end..].trim_start_matches(' ');
    }
    Ok(lines)
}
