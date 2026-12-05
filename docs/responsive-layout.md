<!-- Authoring contract and conformance evidence for native responsive Grid and Flexbox pages. -->
# Responsive Rust pages

Run `cargo run --release --locked -p cue-library`. Drag the window edge and select a card. Each instance has its own action. The Rust selection appears under the grid. Inspect the browser preview and native source using `cargo rustyui preview library -p cue-library --open` and `cargo rustyui source library -p cue-library`. [Authored page](../examples/library/views/library.html) · [Application component](../examples/library/views/components/cue-card.html) · [Shared action card](../examples/studio-kit/components/action-card.html)

Enable the `responsive` Cargo feature on `rustyui-sdl2`, or on `rustyui-canvas` for a custom host. Mark the page root with `data-responsive="true"`. The authored viewport sets the initial window dimensions. The native host supplies its current logical width and height as the user resizes it.

```css
.grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
    grid-auto-rows: 124px;
    gap: 14px;
}
```

The compiler resolves component props, slots, scoped classes and theme colors during the Cargo build. It lowers the grid rule to a typed Rust style. The generated column constraint reads `repeat("auto-fit", vec![minmax(length(220.0f32), fr(1.0f32))])`. Taffy computes the boxes using the available space. RustyUI caches the resulting rectangles until the viewport changes. Drawing, pointer hit tests and the native layout probe read the same geometry. A fixed-size page can instead resolve its flex layout entirely at build time.

The cue page has 28 px padding at either side. Two minimum-width cards and one gap need 510 px including padding. Three cards and two gaps need 744 px. The same generated function handles both boundaries and all the widths in between. The browser is a test reference. [CSS Grid auto-repeat](https://www.w3.org/TR/css-grid-2/#auto-repeat) · [CSS flexible lengths](https://www.w3.org/TR/css-flexbox-1/#resolve-flexible-lengths) · [Taffy algorithms](https://github.com/DioxusLabs/taffy)

## Current authoring surface

| Area | Supported in responsive pages |
| --- | --- |
| Layout | Block, flex, grid and hidden boxes. Flex direction, wrap, growth, shrinkage, basis, alignment and justification. Grid templates and auto tracks, fractional tracks, numeric repeat, auto-fit, auto-fill and minmax. |
| Sizes | Pixels, percentages, automatic dimensions, min/max sizes, margin, padding and row/column gap via the gap shorthand. The root fills the window and boxes use border-box sizing. |
| Appearance | Opaque text, RGB/RGBA hex backgrounds, uniform rounded fills, normal and bold labels, measured multiline clamping, button state colors, solid borders and keyboard focus rings. [Control themes](control-themes.md) |
| Icons | Local or inline SVG with themed and fixed paint, anti-aliased paths and strokes, transforms and build-prepared device scales. [Author SVG icons](svg-icons.md) |
| Scrolling | `overflow-x:auto` and `overflow-y:auto` on the root and bounded nested containers. Wheel scrolls the pane under the pointer. Page keys, arrows and Home/End scroll the focused control’s pane. Tab reveals focus from the innermost pane outward. The root has a draggable overlay scrollbar. Top-sticky side panes move within their containing section. |
| Media and remotes | Bound images with cover, contain or fill. Measured host-owned player slots, captions, keyed directional focus and app-defined Back handling. [TV views](tv-views.md) |
| Forms | Page-owned single-line search/text inputs and stepped range inputs. Model flags drive visibility, disabled controls and selection. Numeric progress fills update during paint. [Discover example](discover.md) · [Editing in a host-owned SDL loop](embedded-text-input.md) |
| Components | Scoped class selectors, literal theme tokens, typed component props, ordinary and named slots, borrowed app text, nested keyed row slices and typed button actions with a stable row ID. |

A clamped paragraph or heading with automatic height occupies the lines its current text uses, up to the clamp. Use `line-clamp:2` or `-webkit-line-clamp:2`. An explicit height reserves a fixed slot. A button with `width:fit-content; max-width:88px` uses its label’s native advance and obeys its width cap. Both direct button text and single-line labels inside a flex button contribute to its width. [Article header](../examples/library/views/article_header.html) · [Keyed device messages](../examples/library/views/device_messages.html)

For these views, pass mutable interaction state to `paint_with_props`; it measures and publishes the same geometry used by focus and clicks. Layered hosts can use `paint_layers` normally. To query final boxes before painting, call the generated `prepare_layout(painter, state, props)` after resizing or changing data. Bare `reflow` and `resize` compute the constraints available before native fonts and props are supplied. Explicit dimensions, viewport changes and model visibility still participate in Taffy layout. Custom painters implement `Painter::measure_text` with the same font and wrap rules they use to draw. The width request is `TextWidth::MinContent`, `MaxContent` or `AtMost(px)`. An unchanged prepared view reuses its measurements. Call `invalidate_text_layout()` when host font metrics change. The SDL host currently measures simple left-to-right text. Complex-script shaping and general intrinsic grid tracks remain open.

Private boolean conditions now reflow responsive subtrees. Use fixed-height virtual rows for large collections. [Track Browser](track-browser.md) Dialogs, drawers and tabs currently have tests on fixed-layout pages. The native backend coverage is tracked in the [delivery plan](frontend-roadmap.md).

## Put labels side by side

A single-line `span` directly inside a horizontal flex container uses its native text width when its width and flex basis are automatic. The title in this row shrinks and ellipsizes when space is tight. The serial and status reserve the width of their current strings. Short titles let the badge sit directly alongside them.

```html
<section style="display:flex;gap:6px">
  <span style="flex-shrink:0">{serial}</span>
  <span>{name}</span>
  <span style="flex-shrink:0">{status}</span>
</section>
```

Native text measurement returns a fractional glyph advance. When a single-line label sizes itself to that advance, layout reserves the next whole logical pixel as needed. This lets the entire string fit the integer box passed to the painter. A narrower authored cap or flex allocation can still ellipsize the text. [Dispatch board](../examples/library/views/dispatch_board.html) · [Native pixel regression](../examples/library/tests/label_rounding.rs)

A row label also accepts `width:fit-content` and `max-width`. The same markup works inside keyed rows. Changing the model or viewport remeasures through the normal mutable paint or prepare call. Explicit widths and fixed flex bases keep their authored constraints. [Device identity](../examples/library/views/device_identity.html) · [Receipt lines](../examples/library/views/receipt_lines.html)

## Clip artwork inside a responsive view

A responsive `img` accepts a uniform pixel `border-radius`. The host can reuse the same cached texture at different sizes and scroll offsets. [Rounded images and pointer behavior](rounded-images.md)

## Scroll a column independently

Give the column a bounded height and `overflow-y:auto`. In a flex column, use `flex-shrink:0` on rows that should keep their height. The SDL host keeps wheel motion in the pane at either edge. The HTML preview uses the browser’s wheel chaining at a boundary. Sibling columns keep their positions. Scrolling the outer page moves the whole pane with it. Nested panes clip text, backgrounds, icons and pointer hits to the same rectangle. A custom painter that draws these pages implements `Painter::with_clip`; the SDL host supplies it. Virtual row mounting still uses the root scrollport. Custom reflow functions that previously used a `PageGeometry` struct literal can return `PageGeometry::new(boxes, scroll_y)`.

Run `cargo test --locked -p cue-library --test season_scroll` for the native wheel, focus and framebuffer checks. To inspect the same view in a browser, run `cargo rustyui preview season_scroll -p cue-library --open`. [Episode browser fixture](../examples/library/views/season_scroll.html) · [Chromium regression](../scripts/check-season-scroll.mjs)

## Reproduce the comparison

Build the release sample with `cargo build --release --locked -p cue-library`. Pass its generated preview and native executable to `node scripts/check-responsive.mjs PREVIEW.html EXECUTABLE`. The tool uses Playwright's Chromium. Set `RUSTYUI_PLAYWRIGHT` to an existing Playwright installation and `RUSTYUI_CHROMIUM` to a compatible Chromium executable when they aren't installed at the defaults. The fixture covers seven named regions at 14 window sizes, including the pixel either side of each column transition. Each x, y, width and height must agree within one CSS pixel. The Mac run's largest error was 0.671875 px. This measures geometry. The SDL test separately resizes a window, dispatches a click to its new location and checks the subsequent app model and paint.

For native CPU layout timing, run `cargo run --release --locked -p cue-library --example measure_reflow`. It warms 250 complete solves, then times 4,000 changing viewports, including constraint construction, layout and rectangle allocation. A release run on Apple M3 Pro measured 8.96 µs median and 13.12 µs at p95. The timing excludes painting, input and presentation. [Benchmark](../examples/library/examples/measure_reflow.rs) · [Comparison](../scripts/check-responsive.mjs) · [SDL scenario](../examples/library/src/window_test.rs)

The Apple Silicon Cue Library release executable measured 891,600 bytes. It uses the installed SDL2 library and platform fonts. The responsive dependency tree contains Taffy and the SDL paint and text support. The component kit and its markup compiler are Cargo build dependencies.

## Repeated components and real model updates

Cue Queue uses a Rust-owned slice, a local list component, and the same shared action card. The native tests check selection through the real SDL loop, focus identity after a sort, cancellation of an old press, an empty list, duplicate-key rollback and text changes with the same keys. Sample JSON populates the standalone browser page. Editing that fixture leaves the generated Rust byte-identical.

On the Apple M3 Pro, the browser comparison checked **426 button rectangles**. The baseline covered 14 viewport sizes with 0, 1, 3 and 5 rows. A further 132 comparisons used 30 rows in two small viewports at a partial scroll and at the bottom. The largest x, y, width or height difference was **0.796875 CSS px**. Reproduce with `cargo build --release --locked -p cue-library --example queue_layout` and pass the compiled queue HTML and the resulting `examples/queue_layout` executable to `scripts/check-responsive.mjs`. These fixtures measure element geometry. [Browser reference](../examples/library/views/queue.preview.json) · [Native geometry probe](../examples/library/examples/queue_layout.rs)

| Rows | Ordered keys unchanged, median / p95 | Reversed before each solve, median / p95 |
| ---: | ---: | ---: |
| 3 | 42 / 42 ns | 10.666 / 28.875 µs |
| 100 | 250 / 250 ns | 99.542 / 158.959 µs |

The release benchmark used 100 warmups and 500 trials per case at 840 × 540. It times the generated layout synchronization call, including rebuilding the tree when keys move. Paint, dispatch, presentation, mutation of the application vector and startup are outside the timed interval. Run `cargo run --release --locked -p cue-library --example measure_collection`. The current locally signed Cue Queue executable measured 904,272 bytes, including root scrolling and pressed-button feedback. It dynamically links the host's SDL2 compatibility library and uses platform fonts. This is an executable-only measurement on one Mac. [Benchmark](../examples/library/examples/measure_collection.rs)
