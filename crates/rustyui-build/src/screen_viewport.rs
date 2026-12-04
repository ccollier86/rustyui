//! Render and validate the browser shell for each supported generation of fixed-screen views.
use roxmltree::Node;
const VIEWPORT: &str = "html { font-size:min(calc(100vw / WIDTH),calc(100vh / HEIGHT)); background:#141613 }
body { margin:0; min-height:100vh; display:grid; place-items:center }
main { position:relative; overflow:hidden; font-family:Arial,sans-serif }
main * { position:absolute; display:block; box-sizing:border-box; margin:0; padding:0; line-height:1; white-space:pre; font-style:normal; font-weight:400 }";

const INTERACTIVE_VIEWPORT: &str = "main * { pointer-events:none }
main button { pointer-events:auto; appearance:none; border:0; outline:0; cursor:pointer; font:inherit; text-align:left }
main [popover] { pointer-events:auto; position:fixed; inset:auto; border:0; translate:calc((100vw - WIDTHrem) / 2) calc((100vh - HEIGHTrem) / 2) }
main [popover]:not(:popover-open) { display:none }";

const WIDGET_VIEWPORT: &str = r#"main dialog { pointer-events:auto; position:fixed; inset:auto; border:0; translate:calc((100vw - WIDTHrem) / 2) calc((100vh - HEIGHTrem) / 2); max-width:none; max-height:none }
main dialog:not([open]), main [role="tabpanel"][hidden] { display:none }
main dialog::backdrop { background:rgba(0,0,0,0.5) }
main [role="tab"][aria-selected="true"]::after { content:""; position:absolute; left:0; bottom:0; width:100%; height:min(3rem,100%); background:#cafa7a }"#;
const CONDITION_VIEWPORT: &str =
    "main [hidden] { display:none }\nmain button:disabled { cursor:default }";

const RANGE_VIEWPORT: &str = r#":where(main input[type="range"]) { background-color:transparent }
main input[type="range"] { appearance:none; pointer-events:auto; border:0; outline:0; cursor:pointer }
main input[type="range"]:focus-visible { outline:1rem solid currentColor; outline-offset:-1rem }
main input[type="range"]::-webkit-slider-runnable-track { height:4rem; background:#707967 }
main input[type="range"]::-webkit-slider-thumb { appearance:none; width:12rem; height:18rem; margin-top:-7rem; background:currentColor; border:0; border-radius:0 }
main input[type="range"]::-moz-range-track { height:4rem; background:#707967 }
main input[type="range"]::-moz-range-thumb { width:12rem; height:18rem; background:currentColor; border:0; border-radius:0 }"#;

const FLOW_VIEWPORT: &str = r#"[data-flow] { box-sizing:border-box }
[data-flow="row"] { display:flex; flex-direction:row }
[data-flow="column"] { display:flex; flex-direction:column }
[data-flow] > :where(:not(dialog,[popover])) { position:relative; min-width:0; min-height:0 }
:where([data-flow] > *) { flex:none }
main [data-place="center"] { left:calc(WIDTHrem / 2); top:calc(HEIGHTrem / 2); transform:translate(-50%,-50%) }
main [data-place="right"] { left:WIDTHrem; top:0; transform:translateX(-100%) }"#;

const LAYERS: [&str; 6] = [
    VIEWPORT,
    INTERACTIVE_VIEWPORT,
    WIDGET_VIEWPORT,
    CONDITION_VIEWPORT,
    RANGE_VIEWPORT,
    FLOW_VIEWPORT,
];

/// Generate the current browser layout and interaction defaults in logical design units.
pub(crate) fn viewport_css(w: i32, h: i32) -> String {
    shell(w, h, LAYERS.len())
}

/// Render the exact stylesheet shipped for a historical or current supported set of controls.
fn shell(w: i32, h: i32, layers: usize) -> String {
    LAYERS[..layers]
        .join("\n")
        .replace("WIDTH", &w.to_string())
        .replace("HEIGHT", &h.to_string())
}

/// Accept older self-contained HTML when its shell implements all the features the document uses.
pub(crate) fn accepts(css: &str, w: i32, h: i32, root: Node<'_, '_>) -> bool {
    let required = root
        .descendants()
        .map(|n| {
            if n.has_attribute("data-flow") || n.has_attribute("data-place") {
                6
            } else if n.has_tag_name("input") {
                5
            } else if n.has_attribute("hidden")
                || n.has_attribute("disabled")
                || n.has_attribute("data-rui-if")
                || n.has_attribute("data-rui-disabled")
            {
                4
            } else if n.has_tag_name("dialog") || n.has_attribute("role") {
                3
            } else if n.has_tag_name("button") || n.has_attribute("popover") {
                2
            } else {
                1
            }
        })
        .max()
        .unwrap_or(1);
    (required..=LAYERS.len()).any(|level| {
        css.split_whitespace()
            .eq(shell(w, h, level).split_whitespace())
    })
}
