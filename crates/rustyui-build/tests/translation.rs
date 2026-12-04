//! Compiler contract checks for precedence, deterministic output and located validation failures.
use std::path::Path;

/// Translate a single in-memory fixture without creating a temporary build or files.
fn compile(html: &str, css: &str) -> Result<String, rustyui_build::Diagnostic> {
    rustyui_build::translate(Path::new("card.html"), html, Path::new("card.css"), css)
}

#[test]
/// Class source order wins independently of class attribute order and emitted bytes are reproducible.
fn emits_static_calls_after_cascade() {
    let html = "<article><p class=\"late early\">{title}</p></article>";
    let css = "/* theme */ .early { color:#000000 } .late { color:#ff0000 }";
    let rust = compile(html, css).unwrap();
    assert!(rust.contains("ui.label("));
    assert!(rust.contains("Color32::from_rgb(255, 0, 0)"));
    assert!(!rust.contains("Color32::from_rgb(0, 0, 0)"));
    assert_eq!(rust, compile(html, css).unwrap());
}

#[test]
/// Unsupported CSS and malformed HTML name their original file and line.
fn rejects_unsupported_inputs() {
    let err = compile("<article/>", ".ok {\n  float: left; }").unwrap_err();
    assert!(err.to_string().starts_with("card.css:2:3:"));
    for html in [
        "<article><p class=\"missing\">Hello</p></article>",
        "<article><p>{super}</p></article>",
        "<article><p data-if=\"title\">{title}</p></article>",
        "<article><p bad=\"yes\">Oops</p></article>",
        "<article><p>bad nesting</article>",
        "<article><button>Unbound</button></article>",
    ] {
        assert!(compile(html, "")
            .unwrap_err()
            .to_string()
            .starts_with("card.html:1:"));
    }
}

#[test]
/// Preserve quotes in literal text and emit typed conditional event handling.
fn generates_condition_and_event() {
    let rust = compile("<article><button data-if=\"ready\" data-on-click=\"open_media\">Play &quot;this&quot;</button></article>","").unwrap();
    assert!(rust.contains("if props.ready"));
    assert!(rust.contains("Event::OpenMedia"));
    assert!(rust.contains(r#"Play \"this\""#));
}
