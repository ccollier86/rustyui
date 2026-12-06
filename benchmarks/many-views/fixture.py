"""Generate a standalone SDL application with a bank of distinct, runtime-reachable native routes."""

import json
from pathlib import Path

HERE = Path(__file__).resolve().parent

MANIFEST = """# Build an independent native consumer under the same release settings on every revision.
[package]
name = "view-bank"
version = "0.1.0"
edition = "2021"
[workspace]
[dependencies]
rustyui-sdl2 = { path = @SDL@, features = ["responsive"] }
[build-dependencies]
rustyui-build = { path = @BUILD@ }
[profile.release]
opt-level = 3
codegen-units = 16
incremental = false
strip = false
"""

BUILD_SCRIPT = """//! Compile the authored view bank with the revision under test.
/// Generate native pages in Cargo output, propagating compiler diagnostics to Cargo.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    rustyui_build::Views::new("views").build()
}
"""


def render_view(template, index):
    """Vary constraints, font sizes and the placement of bound text while preserving the same typed model."""
    label = '<span class="tag">{item.label}</span>'
    details = "".join(f"<span>Field {index}-{j}</span>" for j in range(index % 5))
    children = details + label if index % 2 else label + details
    fields = {
        "@TITLE@": f"Desk {index:03}",
        "@FONT@": str(12 + index % 9),
        "@PAD@": str(4 + index % 13),
        "@HEIGHT@": str(26 + index % 11),
        "@COLOR@": f"#{0x284050 + index * 113:06x}",
        "@ROWS@": (
            '<button each="items as item" key="item.id" type="button" '
            f'class="item" data-action="inspect">{children}</button>'
        ),
    }
    for token, value in fields.items():
        template = template.replace(token, value)
    return template


def generate(root, source, count):
    """Write a Cargo consumer of the given library checkout, including its authored views and SDL entry point."""
    (root / "views").mkdir(parents=True)
    (root / "src").mkdir()
    manifest = MANIFEST
    for token, crate in [("@SDL@", "rustyui-sdl2"), ("@BUILD@", "rustyui-build")]:
        manifest = manifest.replace(token, json.dumps(str(source / "crates" / crate)))
    (root / "Cargo.toml").write_text(manifest)
    (root / "build.rs").write_text(BUILD_SCRIPT)
    template = (HERE / "view.html.in").read_text()
    routes = []
    for index in range(count):
        page = f"desk_{index:03}"
        (root / "views" / f"{page}.html").write_text(render_view(template, index))
        routes.append(f"        {index} => show!({page}),")
    main = (HERE / "app.rs.in").read_text().replace("@ROUTES@", "\n".join(routes))
    (root / "src/main.rs").write_text(main.replace("@COUNT@", str(count)))
