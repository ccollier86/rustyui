//! Compile the default border-box height and native one-line ink offsets of a padded text leaf.
use std::fmt::Write;

pub(super) struct Padding([u16; 4]);
impl Padding {
    /// Parse one to four whole logical pixel lengths and omit all-zero padding from the paint plan.
    pub fn read(raw: &str) -> Result<Option<Self>, String> {
        let parts = raw
            .split_ascii_whitespace()
            .map(|s| {
                if s == "0" {
                    return Ok(0);
                }
                s.strip_suffix("px")
                    .and_then(|v| v.parse::<u16>().ok())
                    .ok_or_else(|| {
                        format!(
                            "single-line label padding needs nonnegative whole pixels, got '{s}'"
                        )
                    })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let edges = super::values::four_edges(&parts)?.map(|n| *n);
        Ok((edges != [0; 4]).then_some(Self(edges)))
    }
    /// Return the vertical padding that contributes to the label's natural border-box height.
    pub fn vertical(&self) -> u32 {
        u32::from(self.0[0]) + u32::from(self.0[2])
    }
    /// Draw a single fitted line at the content origin, clipped to the outer box for short explicit heights.
    pub fn paint(&self, out: &mut String, face: &str, size: u16, ink: u32, value: &str) {
        let [top, right, _, left] = self.0;
        let horizontal = u32::from(right) + u32::from(left);
        let line_bottom = u32::from(top) + u32::from(size);
        let draw =
            format!("p.ellipsized(origin,rustyui_canvas::Face::{face},{size},0x{ink:06x},text)");
        writeln!(
            out,
            "        let text_width=w.saturating_sub({horizontal});
        if text_width>0 && h>{top} {{
            let origin=(x.saturating_add({left}),y.saturating_add({top}),text_width as u32);
            let text={value};
            if h>={line_bottom} {{ {draw}?; }} else {{ p.with_clip([x,y,w,h],|p| {draw})?; }}
        }}"
        )
        .unwrap();
    }
}
