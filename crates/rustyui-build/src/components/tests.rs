//! Verify component boundaries, typed forwarding, projection and source diagnostics.
use super::{compile, Sources, Theme};
use crate::Diagnostic;
use std::path::Path;

/// Build a page and its available component kit entirely in memory.
fn page(body: &str, parts: &[(&str, &str)]) -> Result<(String, String), Diagnostic> {
    let kit: Sources = parts
        .iter()
        .map(|(tag, source)| {
            (
                tag.to_string(),
                (format!("kit/{tag}.html").into(), source.to_string()),
            )
        })
        .collect();
    let markup = format!("<main data-viewport=\"200x100\">\n{body}\n</main>");
    compile(
        Path::new("home.html"),
        &markup,
        &kit,
        &Theme::default(),
        None,
    )
}

#[test]
/// Forward live and literal labels through a nested component and scope repeated IDs and classes.
fn nested_instances_are_typed_scoped_and_deterministic() {
    let parts = [
        (
            "label-text",
            r#"<template props="label:text"><style>.ink { color:#123456 }</style><p id="value" class="ink">{label}</p></template>"#,
        ),
        (
            "label-card",
            r#"<template props="title:text"><div><label-text label="{title}"/></div></template>"#,
        ),
        ("unused-thing", "never parsed or emitted"),
    ];
    let body = r#"<label-card title="{track}"/><label-card title="A &amp; B"/>"#;
    let (rust, html) = page(body, &parts).unwrap();
    assert!(rust.contains("pub track:") && !rust.contains("pub title:"));
    assert!(html.contains(">A &amp; B</p>"));
    let xml = html.replace("<!DOCTYPE html>", "");
    let parsed = roxmltree::Document::parse(&xml).unwrap();
    let labels: Vec<_> = parsed
        .descendants()
        .filter(|n| n.has_tag_name("p"))
        .collect();
    assert_eq!(labels.len(), 2);
    assert_ne!(labels[0].attribute("id"), labels[1].attribute("id"));
    assert_eq!(labels[0].attribute("class"), labels[1].attribute("class"));
    assert_eq!(labels[0].attribute("data-text"), Some("track"));
    assert_eq!(page(body, &parts).unwrap(), (rust, html));
}

#[test]
/// Project content with its caller's class scope and use authored fallback content for an empty slot.
fn slots_keep_their_css_owner() {
    let parts = [(
        "slot-card",
        r#"<template><style>.ink {color:#222222}</style><div><p class="ink">Local</p><slot name="header"><p>Fallback</p></slot><slot/></div></template>"#,
    )];
    let (_, html) = page(r#"<style>.ink {color:#111111}</style><slot-card><p slot="header" class="ink">Caller</p><p>{message}</p></slot-card><slot-card/>"#, &parts).unwrap();
    assert!(html.contains(r#"<p class="ink">Caller</p>"#));
    assert!(html.contains(r#"class="rui-c0-ink">Local</p>"#));
    assert_eq!(html.matches(">Fallback</p>").count(), 1);
    assert!(html.contains(r#"data-text="message""#));
}

#[test]
/// Project a caller's live text through nested kits without capturing the receiving scope.
fn projected_text_forwards_one_typed_value() {
    let parts = [
        (
            "label-text",
            r#"<template props="label?:text"><p data-text="{label}"><slot>Fallback</slot></p></template>"#,
        ),
        (
            "label-wrap",
            "<template><label-text><slot/></label-text></template>",
        ),
    ];
    let (rust, html) = page(
        "<label-wrap>{song}</label-wrap><label-wrap>Save   mix</label-wrap>",
        &parts,
    )
    .unwrap();
    assert!(rust.contains("pub song: Option<&'a str>"));
    assert!(html.contains("data-text=\"song\""));
    assert!(html.contains(">Save   mix</p>"));
    assert!(
        page("<label-text label='Competing'>{song}</label-text>", &parts)
            .unwrap_err()
            .message()
            .contains("one binding")
    );
}

#[test]
/// Diagnose bad calls at their use sites and mistakes made by a component author in its own file.
fn diagnostics_retain_source_ownership() {
    let parts = [(
        "badge-view",
        r#"<template props="title:text tone?:enum(quiet,loud)"><p>{title}</p></template>"#,
    )];
    for (body, message) in [
        ("<badge-view/>", "requires prop 'title'"),
        (
            "<badge-view title='Hi' titel='typo'/>",
            "unknown attribute 'titel'",
        ),
        (
            "<badge-view title='Hi' tone='bright'/>",
            "expected quiet or loud",
        ),
        (
            "<badge-view title='Hi'><p slot='extra'>Oops</p></badge-view>",
            "no slot for 'extra'",
        ),
        ("<typo-view/>", "unknown component"),
    ] {
        let err = page(body, &parts).unwrap_err();
        assert_eq!(
            (err.path(), err.position()),
            (Path::new("home.html"), (2, 1))
        );
        assert!(err.message().contains(message), "{err}");
    }
    for (template, message, line) in [
        (
            "<template props='value:ratio'>\n<p>{value}</p></template>",
            "expected Text",
            2,
        ),
        ("<template>\n<bad-view/></template>", "recursive", 2),
        (
            "<template>\n<style>\n.test {float:left}\n</style><div/></template>",
            "float",
            3,
        ),
    ] {
        let call = if template.contains("props=") {
            "<bad-view value='{meter}'/>"
        } else {
            "<bad-view/>"
        };
        let err = page(call, &[("bad-view", template)]).unwrap_err();
        assert_eq!(err.path(), Path::new("kit/bad-view.html"));
        assert_eq!(err.position().0, line);
        assert!(err.message().contains(message), "{err}");
    }
}

#[test]
/// Reject form bounds and references that cannot produce matching browser and native behavior.
fn range_defaults_and_binding_types_are_checked() {
    let slider = r#"<input type="range" aria-label="Gain" style="width:120rem;height:22rem" min="-8" max="8" step="4" data-value="gain"/>"#;
    let (rust, preview) = page(slider, &[]).unwrap();
    assert!(rust.contains("Gain(i32)") && rust.contains("pub gain: Option<i32>"));
    assert!(preview.contains("type=\"range\""));
    for (bad, message) in [
        (slider.replace("max=\"8\"", "max=\"-9\""), "min < max"),
        (slider.replace("step=\"4\"", "step=\"0.5\""), "whole number"),
        (
            slider.replace("data-value", "value=\"2\" data-value"),
            "lie on a step",
        ),
        (
            format!("{slider}<p data-text='gain'>0</p>"),
            "incompatible types",
        ),
        (slider.replace("aria-label=\"Gain\"", ""), "accessible name"),
    ] {
        let err = page(&bad, &[]).unwrap_err();
        assert!(err.message().contains(message), "{err}");
        assert_eq!(err.path(), Path::new("home.html"));
    }
}

#[test]
/// The same component row distributes available space at two design widths and honors nested padding.
fn flex_positions_and_hit_regions_follow_the_container() {
    let parts = [(
        "action-tile",
        r#"<template props="action:action"><div style="display:flex;flex-direction:column;flex:1;padding:4rem"><button type="button" style="height:18rem;background-color:#778899" data-action="{action}"><span>OK</span></button></div></template>"#,
    )];
    for (width, first_w, second_x) in [(200, 86, 110), (260, 116, 140)] {
        let body = format!(
            r#"<div style="display:flex;width:{width}rem;height:70rem;gap:12rem"><action-tile action="one"/><action-tile action="two"/></div>"#
        );
        let (rust, html) = page(&body, &parts).unwrap();
        assert!(html.contains("data-flow=\"column\"") && html.contains("data-flow=\"row\""));
        assert!(rust.contains(&format!("bounds: [4, 4, {first_w}, 18]")));
        assert!(rust.contains(&format!("bounds: [{second_x}, 4, {first_w}, 18]")));
        assert!(!rust.contains("taffy"));
    }
    let bad = r#"<div style="display:flex;width:100rem;height:30rem"><p>intrinsic</p></div>"#;
    assert!(page(bad, &[])
        .unwrap_err()
        .message()
        .contains("supply a width"));
}

#[test]
/// Diagnose invalid state at the originating template, including accidentally mutating caller-owned props.
fn private_flags_reject_ambiguous_or_ill_typed_bindings() {
    for (template, message) in [
        (
            "<template state='flag=1'><div/></template>",
            "requires true or false",
        ),
        (
            "<template state='flag=false flag=true'><div/></template>",
            "duplicate",
        ),
        (
            "<template props='flag?:bool' state='flag=false'><div/></template>",
            "duplicate",
        ),
        (
            "<template state='flag=false'><p>{flag}</p></template>",
            "expected Text",
        ),
        (
            "<template state='flag=false'><div data-if='{flg}'/></template>",
            "undeclared",
        ),
        (
            "<template props='flag:bool'><button data-toggle='{flag}'/></template>",
            "component-local",
        ),
    ] {
        let body = if template.contains("props='flag:bool'") {
            "<local-box flag='{outer}'/>"
        } else {
            "<local-box/>"
        };
        let error = page(body, &[("local-box", template)]).unwrap_err();
        assert_eq!(error.path(), Path::new("kit/local-box.html"));
        assert!(error.message().contains(message), "{error}");
    }
}

#[test]
/// Emit independent private IDs, default-true flags and the same owned visibility in projected content.
fn state_slots_forward_their_owners_and_defaults() {
    let parts=[
        ("local-box","<template state='expanded=true'><div><view-part flag='{expanded}'/><slot/></div></template>"),
        ("view-part","<template props='flag:bool'><p data-if='{flag}'>Detail</p></template>"),
    ];
    let (rust, html) = page("<local-box/><local-box/>", &parts).unwrap();
    assert!(
        rust.contains("state.local_flag(0, true)") && rust.contains("state.local_flag(1, true)")
    );
    assert!(!rust.contains("pub expanded:"));
    assert!(html.contains("data-rui-if=\"0:true\"") && html.contains("data-rui-if=\"1:true\""));
}

#[test]
/// Diagnose geometry changes and unsupported stroke styles in the authored component stylesheet.
fn responsive_state_theme_diagnostics() {
    let theme = Theme::parse(Path::new("theme.css"), "", true).unwrap();
    for (rule, reason) in [
        (
            ".key:focus-visible { border:2px solid #aaaaaa }",
            "unsupported state property 'border'",
        ),
        (
            ".key:active { width:30px }",
            "unsupported state property 'width'",
        ),
        (".key { outline:2px dashed #aaaaaa }", "dashed"),
        (".key { outline-offset:5% }", "whole-pixel"),
    ] {
        let body=format!("<main data-responsive='true' data-viewport='100x80'>\n<style>\n{rule}\n</style><button class='key' type='button' data-action='go'>Go</button></main>");
        let error = compile(
            Path::new("remote.html"),
            &body,
            &Sources::new(),
            &theme,
            None,
        )
        .unwrap_err();
        assert_eq!(error.position().0, 3);
        assert!(error.to_string().contains(reason), "{error}");
    }
}
