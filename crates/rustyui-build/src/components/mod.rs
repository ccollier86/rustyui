//! Compile a composed page and its inspectable browser preview from the same expanded view.
mod definition;
mod expand;
mod flow;
mod local_state;
mod markup;
mod paragraph_preview;
mod preview;
mod props;
mod samples;
pub(crate) use samples::Samples;
#[cfg(test)]
mod collection_tests;
mod scope;
mod styles;
mod svg_asset;
#[cfg(test)]
mod tests;
use crate::{screen_document, translate_screen, Diagnostic};
pub(crate) use expand::Sources;
use markup::Child;
use std::path::Path;
pub(crate) use styles::Theme;

/// Return native Rust and preview HTML for one standalone document or composed page.
pub(crate) fn compile(
    path: &Path,
    source: &str,
    sources: &Sources,
    theme: &Theme,
    samples: Option<&Samples>,
) -> Result<(String, String), Diagnostic> {
    let xml = source.replacen("<!DOCTYPE html>", "               ", 1);
    let mut main = markup::parse(path, &xml)?;
    if samples.is_some() && main.attrs.get("data-responsive").map(String::as_str) != Some("true") {
        return Err(main
            .origin
            .error("preview data is supported on responsive pages"));
    }
    if main.tag == "html" {
        return Ok((translate_screen(path, source, None)?, source.to_owned()));
    }
    if main.tag != "main" {
        return Err(main.origin.error(
            "expected a standalone <html> or a <main data-viewport=\"WIDTHxHEIGHT\"> view",
        ));
    }
    if let Some(param) = main.attrs.remove("route-param") {
        crate::binding::name(&param).map_err(|e| main.origin.error(e))?;
    }
    let dimensions = main.require("data-viewport")?;
    let size = screen_document::dimensions(&dimensions)
        .ok_or_else(|| main.origin.error("expected a viewport such as 800x480"))?;
    let title = main.attrs.remove("title").unwrap_or_else(|| {
        path.file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    });
    let responsive = match main.attrs.remove("data-responsive").as_deref() {
        Some("true") => true,
        None => false,
        _ => {
            return Err(main
                .origin
                .error("use data-responsive=\"true\" to enable native reflow"))
        }
    };
    if !responsive {
        let style = main.attrs.entry("style".into()).or_default();
        *style = format!("width:{}rem;height:{}rem;{style}", size.0, size.1);
    }
    let local = match main.stylesheet()? {
        Some((css, at)) => theme.scoped(&css, &at, "")?,
        None => String::new(),
    };
    let mut expand = expand::Expansion::new(sources, theme);
    let mut scope = scope::Scope::default();
    let flags = local_state::parse(
        &main.attrs.remove("state").unwrap_or_default(),
        &Default::default(),
        &main.origin,
    )?;
    expand.page_flags(&flags, &mut scope);
    let mut result = expand.element(main, &mut scope)?;
    let Child::Element(mut root) = result.remove(0) else {
        unreachable!("a main view remains an element")
    };
    let css = format!("{}{}{}", expand.styles(), theme.global, local);
    if !responsive {
        flow::mark(&mut root, &css, path)?;
    }
    let preview = preview::Preview::document(&root, &title, size, &css, responsive);
    let rust = if responsive {
        crate::responsive::compile(path, &preview.html, &title, size)
    } else {
        translate_screen(path, &preview.html, None)
    }
    .map_err(|err| preview.locate(err))?;
    let clamped = responsive
        && (css.contains("-webkit-line-clamp") || preview.html.contains("-webkit-line-clamp:"));
    let html = if samples.is_some() || clamped {
        if let Some(data) = samples {
            data.populate(&mut root)?;
        }
        if clamped {
            paragraph_preview::prepare(&mut root, path, &css)?;
        }
        preview::Preview::document(&root, &title, size, &css, responsive).html
    } else {
        preview.html
    };
    Ok((rust, html))
}
