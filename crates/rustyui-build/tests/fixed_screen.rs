//! Exercise the user-facing full document and isolated-section compiler entry points.
use rustyui_build::translate_screen;
use std::path::Path;

const HTML: &str = include_str!("../../../examples/monitor/ui/midnight.html");

#[test]
/// A different design surface uses the same compiler and scales from its own viewport.
fn viewport_is_an_input() {
    let source = HTML
        .replace("1280x720", "800x480")
        .replace("100vw / 1280", "100vw / 800")
        .replace("100vh / 720", "100vh / 480")
        .replace("100vw - 1280rem", "100vw - 800rem")
        .replace("100vh - 720rem", "100vh - 480rem")
        .replace("width:1280rem;height:720rem", "width:800rem;height:480rem");
    let rust = translate_screen(Path::new("small.html"), &source, None).unwrap();
    assert!(rust.contains("= (800,480)"));
}

#[test]
/// Selecting a section rebases its paint coordinates and excludes unrelated screen work.
fn selected_section_is_local_and_complete() {
    let p = Path::new("midnight.html");
    let full = translate_screen(p, HTML, None).unwrap();
    let section = translate_screen(p, HTML, Some("stereo")).unwrap();
    assert!(full.contains("p.rect(768, 224, 456, 310"));
    assert!(section.contains("p.rect(0, 0, 456, 310"));
    assert!(section.contains("p.rect(56, 105, props.left_fill.map_or(254"));
    assert!(section.contains("HEADROOM"));
    assert!(!section.contains("Midnight Transit"));
    assert_eq!(section, translate_screen(p, HTML, Some("stereo")).unwrap());
}

#[test]
/// Report malformed input before compilation, including errors outside a selected section.
fn unsupported_input_never_silently_changes_the_view() {
    for source in [
        HTML.replace("height:14rem", "opacity:.5"),
        HTML.replace("<body>", "<body style=\"display:none\">"),
        HTML.replace("id=\"monitor\"", "id=\"stereo\""),
        HTML.replace("class=\"mark\"", "class=\"missing\""),
    ] {
        assert!(
            translate_screen(Path::new("bad.html"), &source, Some("stereo"))
                .unwrap_err()
                .to_string()
                .starts_with("bad.html:")
        );
    }
    assert!(translate_screen(Path::new("ok.html"), HTML, Some("absent")).is_err());
}

#[test]
/// Inline geometry has final precedence and browser-invisible zero-width boxes draw no SDL pixels.
fn inline_overrides_can_hide_a_meter() {
    let source = HTML.replace("width:254rem", "width:0");
    let rust = translate_screen(Path::new("inline.html"), &source, Some("stereo")).unwrap();
    assert!(!rust.contains("p.rect(56, 105, 0, 18"));
    assert!(rust.contains("p.rect(56, 105, 310, 18"));
}

#[test]
/// Validate action-only buttons, dynamic text and source-located mistakes using the actual demo.
fn generates_bindings_and_checks_interaction_contract() {
    let path = Path::new("session.html");
    let source = HTML.replace("popovertarget=\"session-info\" ", "");
    let rust = translate_screen(path, &source, None).unwrap();
    assert!(rust.contains("Some(Action::InspectSession)"));
    assert!(rust.contains("target: None"));
    assert!(rust.contains("props.session_title.unwrap_or(\"Midnight Transit\")"));
    let section = translate_screen(path, &source, Some("stereo")).unwrap();
    assert!(section.contains("pub left_fill: Option<f32>"));
    assert!(!section.contains("session_title"));
    for invalid in [
        HTML.replace(
            "popovertarget=\"session-info\"",
            "popovertarget=\"missing\"",
        ),
        HTML.replace(
            ".trigger:hover { background-color:#526d38 }",
            ".trigger:hover { width:10rem }",
        ),
        HTML.replace(
            "data-action=\"inspect_session\"",
            "data-action=\"Inspect!\"",
        ),
        HTML.replace("data-text=\"session_title\"", "data-text=\"session title\""),
    ] {
        assert!(translate_screen(path, &invalid, None)
            .unwrap_err()
            .to_string()
            .starts_with("session.html:"));
    }
}
