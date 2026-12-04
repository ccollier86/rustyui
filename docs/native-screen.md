<!-- Integration and measured results for the fixed-coordinate native screen proof. -->
# The Signal Desk proof

Open [Midnight Transit](../examples/monitor/ui/midnight.html) in a browser, or launch the native app with `cargo run --locked --release -p monitor`. Hover **Session details +**, click to open the mastering notes, then click outside or press Escape. Tab followed by Enter or Space activates the same button. The native app starts a silent, continuously running stereo signal simulation. Pause freezes the clock, chart and meters, Play resumes them, and Restart seeks to zero. Enable sound plays an optional synthesized preview from the same stereo envelopes. The loudness display is simulated.

In the native window, drop a local audio file. Rust takes its name for the title and displays its format and size in the popover. The filename is measured with the native font and truncated at a grapheme boundary with an ellipsis. Its width in the HTML reserves the playhead column. Dropping a file labels the session and inspects its metadata. The transport continues to use the built-in synth. The browser preview uses the sample values inside the HTML.

## Build a desktop app

The [monitor package](../examples/monitor/Cargo.toml) is a complete Cargo consumer. For a standard new desktop app, add `rustyui-kit` to build dependencies and `rustyui-sdl2` to dependencies using paths into this checkout. Install SDL2 and pkg-config on the build machine. Run the build step shown below and include the generated module in your app.

Click **Settings** to open a drawer, change the actual output gain with its slider, inspect a tabbed popover or confirm a restart. Silent Settings sleeps until the next input.

An author can bind a Rust string to a label and declare a button action directly in HTML.

```html
<h1 data-text="session_title" class="hero" style="left:53rem;top:134rem">Midnight Transit</h1>
<button type="button" class="trigger" data-action="inspect_session" popovertarget="session-info"
        style="left:1032rem;top:23rem">
  <span class="trigger-label" style="left:18rem;top:12rem">Session details   +</span>
</button>
```

The compiler produces `screen::Props` and `screen::Action::InspectSession`. A model can borrow a title from a database result, player or file event for one draw. The built-in window host calls the update handler for SDL events and button activations. Returning `true` requests a new frame. For a background data source, the app can deliver new state through an SDL event from its producer thread. See the complete [session model and window entry point](../examples/monitor/src/session.rs).

```rust
rustyui_sdl2::run_app(model, Session::page, Session::deadline, Session::update,
    |session, state, painter| session.draw(state, painter),
)
```

Signal Desk uses `Views::new("views").library(rustyui_kit::COMPONENTS).build()`. The [page](../examples/monitor/views/midnight.html) composes the header, history chart, stereo meters and transport, then projects page content into the shared popover. An app with its own loop can choose the active module from its navigation state and keep an `Interaction` per view. See the [component guide](components.md). The standalone `compile_screen` entry point below remains available for individual HTML files and section extraction.

## Integrate into an existing canvas

Add `rustyui-build` under build dependencies and `rustyui-canvas` under normal dependencies. The canvas crate supplies a `Painter` trait for rectangles, text and single-line ellipsis, compiled hit regions and per-view interaction state with zero dependencies. The host implements rectangle fills and text drawing using its own renderer. The compile step resolves coordinates, style precedence, colors and text. The generated function calls the concrete painter using Rust static dispatch.

```rust
//! Generate the monitor module during a Cargo build.

/// Compile the full standalone HTML screen and surface a located build error.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    rustyui_build::compile_screen("ui/midnight.html", None)
}
```

```rust
mod monitor { include!(concat!(env!("OUT_DIR"), "/midnight.rs")); }

/// Draw one frame onto the host surface. The host presents the frame on success.
fn render(painter: &mut impl rustyui_canvas::Painter) -> Result<(), String> {
    monitor::paint(painter)
}
```

A section ID, e.g. `Some("stereo")`, emits only its subtree and rebases it to (0, 0). `SIZE` gives the selected view's logical dimensions. The sample SDL2 host creates the window, keeps textures across redraws and waits for events when idle. It uses ab_glyph to rasterize its fixed Latin labels with system fonts. A host that already caches SDL2_ttf text can implement the paint methods using that cache. The example uses SDL2 0.38 and a 1280 × 720 logical viewport. The measurements below were taken on macOS. Performance on a physical Raspberry Pi is unverified.

## Supported fixed-screen authoring

Use the fit-to-window stylesheet from the example and declare the design dimensions in `data-viewport="WIDTHxHEIGHT"`, its CSS scale calculation and the root's width and height. One `rem` equals one logical design pixel at the declared viewport. The stylesheet marked `data-ui` defines component classes. Static inline styles override them. Single-class rules resolve in stylesheet order.

The root is `main`. Boxes can be `section`, `div` or `i`. Single-line text uses `h1`, `h2`, `p` or `span`. Use `left` and `top` within each parent, explicit `width` and `height` on filled boxes, opaque hex colors, and checked font size, family and weight. The host shell establishes the absolute positioning and margin reset. The Settings page also uses nested CSS flex rows and columns. Taffy calculates sizes and hit regions at build time. The host scales the resulting composition as a unit. Buttons support a single class with `:hover`, `:active`, `:focus-visible` or `:disabled` setting `background-color`. Inline declarations have final precedence. A button may toggle a direct child `section[popover="auto"]`, emit a Rust `data-action`, or do both. Panels paint above the screen. Panels may contain buttons and tab groups. Modal dialogs and drawers dim the background, contain focus, and support Escape. Nested top-layer panels and nested tab groups produce build errors. `data-if` controls subtree visibility; `data-disabled` and the `:disabled` background selector apply to ordinary buttons. See the [interactive components](components.md#compose-interactive-controls). Dynamic single-line labels use `data-text`. Set `width`, `overflow:hidden` and `text-overflow:ellipsis` together to fit a label. A painted leaf with `data-fill` binds its width to a Rust fraction of its parent track. A fixed-height `div` with `data-samples` binds child bars to a borrowed slice of normalized values in document order. The compiler emits their geometry as a table and a single drawing loop. Missing samples keep their authored geometry. Cue Library exercises [responsive reflow](responsive-layout.md). Complex-script shaping and Tailwind compilation remain open. The [egui poster](authoring.md) exercises interactive controls today.

## Reproduce

Install SDL2 and pkg-config on the build host. The sample uses installed Arial/Menlo fonts on macOS, or DejaVu Sans/Mono under `/usr/share/fonts/truetype/dejavu` on Linux. The executable dynamically links SDL2. The macOS proof used Homebrew's SDL2 compatibility library. Fonts and the shared library are outside the reported executable bytes.

```sh
cargo run --locked --release -p monitor
cargo test --locked --workspace
```

The historical comparison uses the frozen [stereo reference](../examples/monitor/reference/stereo.html). For the size comparison, build with `cargo build --locked --release -p monitor --features section` and preserve the executable. Repeat with `--features handwritten`. Run `scripts/compare-monitor <generated-section-executable> <handwritten-section-executable>`. The script first requires matching RGB framebuffers, then runs six paired trials alternating launch order. Each process warms 120 frames and times 600 redraws. It prints raw samples and the median p95. The full-screen executable takes `--capture image.ppm` for framebuffer comparisons and Escape dismisses the open popover. Close the window to quit.

## Historical single-page component composition measurements on December 4, 2026

Signal Desk's original standalone HTML and its [composed page](../examples/monitor/views/midnight.html) generate the same 10,343 bytes of Rust. The native parity test compares typed actions and RGB output at 1280 × 720 over seven frames, including new data, panel toggling and keyboard activation. Chromium screenshots of the two HTML versions also matched at 1280 × 720 and 800 × 600 at rest, on hover, with the panel open and with keyboard focus on the trigger.

| Signal Desk release on Apple M3 Pro, macOS 26.5.1 arm64 | Standalone HTML | Page and components |
| --- | ---: | ---: |
| Stripped, locally signed executable | 623,824 bytes | 623,824 bytes |
| Native software paint and present, median frame | 0.276 ms | 0.270 ms |
| Native software paint and present, 95th percentile | 0.299 ms | 0.295 ms |

Each executable ran its `--measure` mode with SDL's dummy video and software renderer. Each of four alternating trials warmed up for 120 frames and timed 600 draws of the static sample. Values are the medians of trial percentiles. The timing spread overlaps, and the generated paint function is byte-identical. Sizes exclude the dynamically linked SDL installation and system fonts. Focus Sessions, built with the same kit and a different app model, measured 505,200 executable bytes. These measurements cover this fixed-size desktop screen. Interactive end-to-end latency, GPU presentation and developer time need separate measurements.

## Measurements of the original static revision on December 4, 2026

macOS ARM64, Rust 1.88, Cargo's stripped release profile with thin LTO. The full screen opened in a macOS SDL window, and Chromium rendered the source HTML at the same logical size. SDL's software driver was used for the repeatable section timing comparison.

| Stereo output section, 456 × 310 | Generated Rust | Handwritten Rust |
| --- | ---: | ---: |
| Executable bytes | 506,720 | 506,720 |
| Mach-O machine-code section bytes | 347,932 | 348,092 |
| Median of six p95 render-and-present times | 45.35 µs | 44.48 µs |

The section framebuffers matched byte for byte, including text. The measured difference was 0.87 µs at p95 and the trials overlapped. Equal executable lengths include linker alignment. The machine-code sections differ by 160 bytes. Neither measurement establishes a general advantage for generated code.

For the full screen, all 791,239 pixels outside the browser text boxes (expanded by four pixels) matched SDL's software output at 1280 × 720. Differences in the remaining region include glyph rasterization and placement. The browser also fit the design at 800 × 480 with 15 logical pixels of vertical margin above and below.

The offline proof viewer displays the browser capture, the native window, both section renders and the corresponding sources. Rebuild it from a captured evidence directory with `scripts/report-monitor <evidence-directory> <output.html>`. Its original-HTML button opens a fresh copy of the actual compiler input. All images, source and numbers are embedded so the report can be viewed offline.

**Developer time remains unmeasured.** The recorded timestamps surrounded two assistant responses. The Rust version came second, after the layout and coordinates were available. Both versions manually specified meter positions and widths. The demonstrated workflow benefit is that the exact file opened in the browser also drives the native app.

For a productivity comparison, give developers equivalent revisions with the same acceptance criteria, alternate which implementation they use first, and time work through a visually verified result. Adding a third channel and fitting the panel to a narrower window would exercise the layout work that fixed coordinates leave to the author.
