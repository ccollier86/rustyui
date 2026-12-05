//! Test collection scope, generated row schemas and authored diagnostic positions through the view compiler.
use super::{compile, Sources, Theme};
use crate::Diagnostic;
use std::path::Path;

/// Compile an in-memory responsive page through component expansion, CSS validation and Rust generation.
fn build(body: &str, parts: &[(&str, &str)]) -> Result<(String, String), Diagnostic> {
    let sources: Sources = parts
        .iter()
        .map(|(tag, html)| {
            (
                tag.to_string(),
                (format!("kit/{tag}.html").into(), html.to_string()),
            )
        })
        .collect();
    let theme = Theme::parse(Path::new("theme.css"), "", true)?;
    compile(
        Path::new("queue.html"),
        &format!("<main data-responsive='true' data-viewport='640x360'>\n{body}\n</main>"),
        &sources,
        &theme,
        None,
    )
}

#[test]
/// Forward a collection through a kit and merge the fields needed at two independent sites.
fn schema_follows_scoped_fields_and_slots() {
    let parts=[("cue-grid", "<template props='items:rows'><div><cue-button each='items as row' key='row.id' action='pick'><span>{row.title}</span></cue-button></div></template>"),
        ("cue-button","<template props='action:action'><button type='button' data-action='{action}'><slot/></button></template>")];
    let body="<cue-grid items='{cues}'/><p each='cues as another' key='another.id'>{another.mix}</p><p each='extras as item' key='item.number'>{item.type}</p>";
    let (rust, preview) = build(body, &parts).unwrap();
    assert_eq!(rust.matches("pub trait CuesRow").count(), 1);
    for signature in [
        "fn mix(&self)",
        "fn title(&self)",
        "fn r#type(&self)",
        "pub trait ExtrasRow",
        "pub cues:",
        "pub extras:",
    ] {
        assert!(rust.contains(signature), "{signature}");
    }
    assert!(preview.contains("each=\"cues as row\""));
    assert_eq!(rust, build(body, &parts).unwrap().0);
}

#[test]
/// Reject unknown aliases, missing keys, nested rows and conflicting row payloads before compiling generated Rust.
fn malformed_declarations_identify_the_source() {
    for (body,message) in [
        ("<p each='items as item'>{item.title}</p>","requires 'key'"),
        ("<p each='items as item' key='other.id'>{item.title}</p>","on item"),
        ("<p each='items as item' key='item.id'>{other.title}</p>","unknown row binding"),
        ("<p key='item.id'>One</p>","with each"),
        ("<div each='items as item' key='item.id'><p each='other as o' key='o.id'>Two</p></div>","nested each"),
        ("<p each='items as item' key='item.id'>{item.id}</p>","numeric"),
        ("<p id='dup' each='items as item' key='item.id'>One</p>","duplicated"),
        ("<p each='items as item' key='item.id'>A</p><p>{items}</p>","collection and text"),
        ("<p each='items as item' key='item.id'>A</p><p each='items as i' key='i.uuid'>B</p>","same key field"),
        ("<button type='button' data-action='bar' data-focus-fallback='false'>X</button>","one non-repeated button"),
        ("<button each='items as i' key='i.id' type='button' data-action='bar' data-focus-fallback='true'>X</button>","one non-repeated button"),
        ("<button type='button' data-action='bar' data-focus-fallback='true'>X</button><button type='button' data-action='next' data-focus-fallback='true'>Y</button>","one non-repeated button"),
        ("<button type='button' data-action='open'>A</button><button each='items as i' key='i.id' type='button' data-action='open'>B</button>","distinct names"),
    ]{
        let err=build(body,&[]).unwrap_err();
        assert_eq!(err.path(),Path::new("queue.html"));
        assert!(err.message().contains(message),"{err}");
    }
    let err=build("<bad-list items='{rows}'/>",&[("bad-list","<template props='items:rows'>\n<p each='items as item' key='wrong.id'>A</p>\n</template>")]).unwrap_err();
    assert_eq!(
        (err.path(), err.position().0),
        (Path::new("kit/bad-list.html"), 2)
    );
}

#[test]
/// Populate browser text and rows safely while producing byte-identical native Rust for every fixture.
fn preview_samples_do_not_change_native_source() {
    let path = Path::new("kit/queue.preview.json");
    let theme = Theme::parse(Path::new("theme.css"), "", true).unwrap();
    let template = r#"<main data-responsive="true" data-viewport="480x320">
<p data-text="heading">Fallback</p>
<section each="cues as row" key="row.id"><p>{row.title}</p></section>
</main>"#;
    let render = |sample: Option<&super::Samples>| {
        compile(
            Path::new("queue.html"),
            template,
            &Sources::default(),
            &theme,
            sample,
        )
    };
    let original = render(None).unwrap().0;
    let sample = super::Samples::parse(
        path,
        r#"{"heading":"Live","cues":[{"id":8,"title":"<Cloud> & Ice"},{"id":9,"title":"Field"}]}"#,
    )
    .unwrap();
    let (rust, html) = render(Some(&sample)).unwrap();
    assert_eq!(rust, original);
    assert!(html.contains("&lt;Cloud&gt; &amp; Ice"));
    assert_eq!(html.matches("data-preview-key=").count(), 2);
    let blank = super::Samples::parse(path, r#"{"cues":[]}"#).unwrap();
    let (_, html) = render(Some(&blank)).unwrap();
    assert!(!html.contains("data-preview-key=") && html.contains("Fallback"));
    for (json, message) in [
        (r#"{"cuess":[]}"#, "unknown preview property"),
        (r#"{"cues":"invalid"}"#, "requires an array"),
        (r#"{"cues":[{"id":1}]}"#, "missing preview text"),
        (
            r#"{"cues":[{"id":1,"title":"One"},{"id":1,"title":"Two"}]}"#,
            "duplicate preview key",
        ),
    ] {
        let sample = super::Samples::parse(path, json).unwrap();
        let err = render(Some(&sample)).unwrap_err();
        assert_eq!(err.path(), path);
        assert!(err.message().contains(message), "{err}");
    }
}

#[test]
/// Compile the same nested scroll declaration into the native layout and HTML preview.
fn nested_scroll_container_compiles() {
    let (rust, preview) = build(
        "<p>First</p>\n<section style='overflow-y:auto'><p>Next</p></section>",
        &[],
    )
    .unwrap();
    assert!(rust.contains("Overflow::Scroll"));
    assert!(preview.contains("overflow-y:auto"));
}

#[test]
/// Reject variable-height rows and unsupported icon artwork at the author's markup.
fn virtual_and_icon_diagnostics_are_located() {
    let source="<main data-responsive='true' data-viewport='320x240' style='display:flex;flex-direction:column;overflow-y:auto'>\n<button type='button' data-action='pick' each='items as row' key='row.id' virtual='true' style='height:50%;flex-shrink:0'>Pick</button></main>";
    let path = Path::new("library.html");
    let theme = Theme::parse(path, "", true).unwrap();
    let err = compile(path, source, &Sources::new(), &theme, None).unwrap_err();
    assert_eq!((err.path(), err.position().0), (path, 2));
    assert!(err.message().contains("whole-pixel"));
    let err = build(
        "<svg viewBox='0 0 8 8' preserveAspectRatio='none' fill='currentColor'><filter/></svg>",
        &[],
    )
    .unwrap_err();
    assert!(err.message().contains("unsupported SVG element <filter>"));
}

#[test]
/// Repeated monochrome uses share authored densities while the integer rectangle icon stays geometry.
fn svg_densities_share_masks_across_tints() {
    let shape = r#"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8" viewBox="0 0 8 8" fill="currentColor" data-scales="2 1 2"><path d="M1 1L7 2L2 7Z"/></svg>"#;
    let (rust, preview) = build(
        &format!(
            "<div style='color:#884400'>{shape}</div><div style='color:#448800'>{shape}</div>"
        ),
        &[],
    )
    .unwrap();
    assert_eq!(rust.matches("static SVG_ICON_").count(), 1);
    assert_eq!(rust.matches("IconPixels::Alpha(").count(), 2);
    assert!(preview.contains("<path") && preview.contains("viewBox="));
    let rect="<svg style='width:8px;height:8px' viewBox='0 0 8 8' preserveAspectRatio='none' fill='currentColor'><rect width='4' height='4'/></svg>";
    let (rust, _) = build(rect, &[]).unwrap();
    assert!(rust.contains("::paint_icon(") && !rust.contains("IconRaster"));
}

#[test]
/// Diagnose invalid artwork and ambiguous design sizes at their authored element.
fn svg_diagnostics_identify_the_authored_feature() {
    for (art, expected) in [
        ("<path d='M1 1L???'/>", "invalid SVG d"),
        (
            "<path d='M1 1L8 8' stroke-linejoin='oops'/>",
            "stroke-linejoin",
        ),
        (
            "<g transform='rotate(no)'><circle r='1'/></g>",
            "invalid SVG transform",
        ),
        ("<image href='other.svg'/>", "unsupported SVG element"),
        (
            "<path d='M0 0L8 8' fill='url(#paint)'/>",
            "invalid SVG fill",
        ),
    ] {
        let body = format!("<svg viewBox='0 0 8 8' width='8' height='8'>\n{art}</svg>");
        let err = build(&body, &[]).unwrap_err();
        assert_eq!(err.position().0, 3);
        assert!(err.message().contains(expected), "{err}");
    }
    for (attrs, expected) in [
        ("data-scales='0 2'", "data-scales"),
        ("style='width:100%;height:8px'", "whole-pixel width"),
        ("data-scales='4' width='256'", "512 physical"),
    ] {
        let dims = if attrs.contains("width=") {
            ""
        } else {
            "width='8'"
        };
        let err=build(&format!("<svg {attrs} {dims} height='8' viewBox='0 0 8 8' preserveAspectRatio='none'><circle r='2'/></svg>"),&[]).unwrap_err();
        assert!(err.message().contains(expected), "{err}");
    }
}

#[test]
/// Resolve an outer label inside child rows in both the compiled field schema and the design preview.
fn outer_row_props_keep_their_scope() {
    let source="<main data-responsive='true' data-viewport='320x200'><article each='shelves as shelf' key='shelf.id'><div each='shelf.cards as card' key='card.id'><p>{shelf.name}</p><p>{card.title}</p></div></article></main>";
    let sample = super::Samples::parse(
        Path::new("demo.preview.json"),
        r#"{"shelves":[{"id":5,"name":"Favorites","cards":[{"id":8,"title":"North"}]}]}"#,
    )
    .unwrap();
    let theme = Theme::parse(Path::new("theme.css"), "", true).unwrap();
    let (rust, html) = compile(
        Path::new("demo.html"),
        source,
        &Sources::default(),
        &theme,
        Some(&sample),
    )
    .unwrap();
    assert!(rust.contains("fn name(&self)") && rust.contains("fn title(&self)"));
    assert!(html.contains(">Favorites</p>") && html.contains(">North</p>"));
}

#[test]
/// Forward the outer component's disclosure flag through a nested row while retaining a child-local flag.
fn nested_flag_owners_are_lexical() {
    let parts=[
 ("folder-view","<template props='entries:rows' state='expanded=false'><section><item-view each='entries as item' key='item.id' open='{expanded}'/></section></template>"),
 ("item-view","<template props='open:bool' state='marked=false'><article><button type='button' data-toggle='{open}'>Show folder</button><p data-if='{open}'>Folder</p><button type='button' data-toggle='{marked}'>Mark</button><p data-if='{marked}'>Marked</p></article></template>"),
 ];
    let (rust, html) = build(
        "<folder-view each='folders as folder' key='folder.id' entries='{folder.items}'/>",
        &parts,
    )
    .unwrap();
    assert!(
        rust.contains("ToggleRow{group:0,slot:0}") && rust.contains("ToggleRow{group:1,slot:1}")
    );
    assert!(html.contains("r0:false") && html.contains("r2/1:false"));
}

#[test]
/// Surface rectangles compile as ordinary typed row fields and incompatible geometry is diagnosed at source.
fn projected_buttons_require_surface_local_row_geometry() {
    let good="<surface id='floor'><button each='chairs as c' key='c.id' data-region='{c.boxes}' type='button' data-action='pick'>{c.name}</button></surface>";
    let (code, _) = build(good, &[]).unwrap();
    assert!(code.contains("fn boxes(&self)") && code.contains("set_surface_rows"));
    let component = "<template props='bounds:rect name:text'><button type='button' data-action='pick' data-region='{bounds}'>{name}</button></template>";
    let body = "<surface id='floor'><region-button each='chairs as c' key='c.id' bounds='{c.boxes}' name='{c.name}'/></surface>";
    let (composed, _) = build(body, &[("region-button", component)]).unwrap();
    assert!(composed.contains("fn boxes(&self)") && composed.contains("fn name(&self)"));
    for (body, expect) in [
        (
            good.replace("surface", "section"),
            "directly inside a surface",
        ),
        (
            good.replace("type='button'", "type='button' style='width:20px'"),
            "remove 'width'",
        ),
        (good.replace("{c.boxes}", "{c.name}"), "conflicting types"),
    ] {
        let error = build(&body, &[]).unwrap_err();
        assert!(error.message().contains(expect), "{error}");
    }
}
