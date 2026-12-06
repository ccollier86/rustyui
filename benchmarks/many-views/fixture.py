"""Generate identical, reachable native views for an independently built many-route size comparison."""
from pathlib import Path
import json

HERE = Path(__file__).resolve().parent


def generate(root, source, count):
    """Create a standalone Cargo consumer with varied authoring data and its real native entry point."""
    (root / "views").mkdir(parents=True)
    (root / "src").mkdir()
    manifest = '''# Standalone native release fixture.
[package]
name = "view-bank"
version = "0.1.0"
edition = "2021"
[workspace]
[dependencies]
rustyui-sdl2 = { path = SDL, features = ["responsive"] }
[build-dependencies]
rustyui-build = { path = BUILD }
[profile.release]
opt-level = 3
codegen-units = 16
incremental = false
strip = false
'''
    for token, crate in [("SDL", "rustyui-sdl2"), ("BUILD", "rustyui-build")]:
        manifest = manifest.replace(token, json.dumps(str(source / "crates" / crate)))
    (root / "Cargo.toml").write_text(manifest)
    (root / "build.rs").write_text('//! Compile the authored view bank with the revision under test.\n'
        '/// Generate native pages in Cargo output.\n'
        'fn main()->Result<(),Box<dyn std::error::Error>>{rustyui_build::Views::new("views").build()}\n')
    template = (HERE / "view.html.in").read_text()
    routes = []
    for i in range(count):
        # Repeated buttons use the same app model. The nested text positions and styles vary across routes.
        label = '<span class="tag">{item.label}</span>'
        details = ''.join(f'<span>Field {i}-{j}</span>' for j in range(i % 5))
        row = ('<button each="items as item" key="item.id" type="button" class="item" data-action="inspect">'
               + (details + label if i % 2 else label + details) + '</button>')
        fields = {"@TITLE@":f"Desk {i:03}", "@FONT@":str(12 + i % 9), "@PAD@":str(4 + i % 13),
                  "@HEIGHT@":str(26 + i % 11), "@COLOR@":f"#{0x284050 + i * 113:06x}", "@ROWS@":row}
        html = template
        for token, value in fields.items():
            html = html.replace(token, value)
        page = f"desk_{i:03}"
        (root / "views" / f"{page}.html").write_text(html)
        routes.append(f"        {i}=>show!({page}),")
    main = (HERE / "app.rs.in").read_text().replace("@ROUTES@", "\n".join(routes)).replace("@COUNT@", str(count))
    (root / "src/main.rs").write_text(main)
