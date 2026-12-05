<!-- Show tested application integration patterns for data, reusable kits, navigation, embedding and release verification. -->
# RustyUI application cookbook

These examples use the public APIs from an application crate. Run the commands from the RustyUI workspace root. For a new project or a minimal copyable application, start with the [first-view walkthrough](getting-started.md).

## Load real data without blocking the window

```sh
cargo run --locked -p cue-library --example files -- examples/library/views
cargo test --locked -p cue-library --example files
```

This command shows the regular files in the example’s view directory. Omitting the folder argument opens the process’s working directory. Click a file to select it. Click **Refresh files** to read the directory again. To point it at another directory, replace `examples/library/views` with its path. A failed read displays its filesystem error. An empty directory shows **Folder is empty**. The example reads filenames and metadata only. [Page](../examples/library/views/files.html) · [Native entry point](../examples/library/examples/files.rs)

1. **Start a read.** At startup the host gives the folder model a typed sender. Refresh calls `sender.run_task("folder-read", move || scan::read(&path))`. Repeated clicks share the outstanding request.
2. **Wake the window on completion.** The worker sends a complete filesystem result. The host waits with no deadline, then applies the result on its UI thread. A failed read updates the error label. [Typed message delivery](track-browser.md#deliver-a-background-result)
3. **Preserve domain identity.** The model reuses the ID for each filename present in consecutive successful snapshots. A removed selection clears. A read error retains the previous rows. For a database, use its existing stable key.
4. **Lend the snapshot.** `files: &model.rows` borrows application records. `bind_row!(view::FilesRow for FileRow { key id; name => label, size })` maps the view’s `name` to the model’s `label` and borrows the existing strings. The handler receives `Action::Select { key }` even after a sort. [Model](../examples/library/examples/files/model.rs) · [Worker](../examples/library/examples/files/scan.rs) · [Tests](../examples/library/examples/files/tests.rs)

The page owns the row layout. One component call handles any number of returned files.

```html
<action-card each="files as file" key="file.id" action="select" tone="blue">
  <span class="name">{file.name}</span>
  <span class="size">{file.size}</span>
</action-card>
```

In a responsive text leaf, `<p>Size: {file.size}</p>` combines literal text with one string field. Supply formatted numbers from Rust. Labels with several fields can use one preformatted string. A short static dataset can use the generated `FilesItem { id, name, size }` directly. Supply an empty slice to display zero rows. For a browser review, edit the neighboring `files.preview.json` and run `cargo rustyui preview files -p cue-library --open`. Its keys and fields follow the same row contract. [Design fixture](../examples/library/views/files.preview.json)

## Share a card across applications

Cue Queue has three levels of composition. The page passes `<cue-queue entries="{cues}"/>`. The queue declares `entries:rows` and repeats a local cue card. The card supplies a title and detail through a shared action card’s default slot. The kit owns hover, keyboard focus and active styling. The application owns the action and its meaning. [Queue component](../examples/library/views/components/cue-queue.html) · [Local row](../examples/library/views/components/cue-card.html) · [Shared kit template](../examples/studio-kit/components/action-card.html)

In a newly scaffolded app, try changing the active color in `ui-kit/components/action-card.html`. Hold down a cue with the mouse or focus it and hold Space. To keep that change specific to one app, define the kit’s token in that app’s `views/theme.css`.

```css
/* Override shared card interaction colors for this application. */
:root {
  --card-hover: #506b62;
  --card-focus: #586a88;
  --card-active: #685880;
}
```

For a separately maintained kit, run `cargo rustyui new-kit studio-kit` in its parent directory. Put templates in its `components/` folder. In each consuming app, add the kit with `cargo add --build --path ../studio-kit`. Register the kit in the app’s build script.

```rust
//! Compile app views against the standard controls and our design kit.

/// Register both component inventories and generate native page modules for this crate.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    rustyui_kit::views().library(studio_kit::COMPONENTS).build()
}
```

A filename such as `session-card.html` exports the tag `<session-card>`. A folder move inside the kit preserves the tag. Each template has one root. Declare inputs with `props="title:text action:action"` and optional inputs with `?`, such as `tone?:enum(moss,blue,plum)`. Use `<slot/>` for caller-provided children. Use named slots when a component has several insertion points. [Slot examples and supported prop types](components.md) · [Kit build script](../examples/studio-kit/build.rs) · [Kit API](../examples/studio-kit/src/lib.rs)

## Route pages and handle forms

```sh
cargo run --locked -p monitor
cargo test --locked -p monitor --features verify-composition
```

Open **Settings**, change the volume, use the tabs in the popover, then return to the monitor. The app keeps one Rust session and one SDL window. Its page selector returns either generated `PAGE`. Its draw callback builds props for that page from the same session. Match an activation against the active page’s action map. The settings page maps its drawer and slider to existing session fields with `bind_model!`. Its update callback decodes `event.edit(settings::edit)` and applies the proposed value. [Connect controls to the model](component-state.md)

Dialogs and drawers in this example use the fixed-layout backend. It supplies focus entry and restoration, dismissal and modal background blocking. A route switch resets transient input. Keep settings, preferences and domain state in the application to retain them across navigation. [Settings markup](../examples/monitor/views/settings.html) · [Routing and painting](../examples/monitor/src/settings.rs) · [Native test](../examples/monitor/src/navigation_test.rs)

## Embed in an existing event loop

Use `rustyui-canvas` directly if your Rust app owns its renderer and loop. Enable its `responsive` feature for grid and flex pages. Use the same build script and import the output with `rustyui_canvas::views!();`. The host implements the `Painter` operations used by its screens. Responsive labels require `ellipsized`. Modal overlays require `backdrop`. [Painter interface](../crates/rustyui-canvas/src/lib.rs)

| When | Host responsibility |
| --- | --- |
| Open a page | Allocate one `Interaction` for that page instance. Call `state.resize(&page::PAGE, (width, height))?` for responsive pages, then call the generated paint function with the initial model values. |
| Receive input | Translate the event into logical window coordinates and pass it to `state.handle_page(&page::PAGE, input)`. Combine its return value with application changes to decide whether to repaint. |
| Dispatch an action | Use `state.take_action().and_then(\|hit\| hit.action(page::action))`. The same call works for ordinary and keyed buttons. A slider also exposes `take_change()`, which feeds the page’s generated change function. |
| Resize or update | Resize with the actual logical viewport. Supply the current row slice and values on repaint. Collection pages also expose `layout_with_props` for headless layout or input testing. |
| Paint and present | Draw to the host’s current surface and present once. Wait for input, a service wakeup, or the next application deadline. On a route switch, create a fresh interaction for the new page. |

Root scrolling uses authored `overflow-y:auto` on a responsive `<main>`. The host sends `Input::Scroll(pixels)` with positive values for downward motion, or forwards `PageUp` and `PageDown`. Tab reveals the newly focused button. The generated paint function draws the scrollbar. `bounds(node)` returns viewport-relative coordinates for overlays or inspection. A host that supplies its own low-level `Page.reflow` callback now returns `PageGeometry`. Existing custom layouts can return `Ok(rects.into())` for a zero scroll range. The generated `page::reflow(size)` convenience function still returns a rectangle vector. [Native window loop](../crates/rustyui-sdl2/src/app.rs) · [Headless layout example](../examples/library/examples/queue_layout.rs)

## Diagnose a build or interaction problem

| Symptom | Inspect |
| --- | --- |
| A tag or prop is unknown | Open the reported HTML location. Check the component filename, its declared props and the app’s kit registration in `build.rs`. |
| Rust reports a missing method on a row | An authored row field changed. Implement that accessor on the domain model or update the generated item initializer. |
| A duplicate-key error names a collection and index | The new snapshot contains the same ID twice. Correct its identity mapping. The previous successful geometry and input state are retained. |
| An HTML preview shows sample values after the Rust model changes | The preview reads the sibling design fixture. Use the native executable to exercise actions, I/O and scheduled updates. |
| A long grid squeezes labels or rows | Use `overflow-y:auto` on the page and `flex-shrink:0` on flex children that must keep their height. The scroll container currently supported is the root. |
| Cargo asks which workspace member to inspect | Pass `-p` with the package from its manifest, for example `cargo rustyui source queue -p cue-library`. |

## Qualify an application release

Build with the app’s lockfile and selected features. Inspect ordinary target dependencies separately from compiler dependencies. The emitted pages use SDL and Taffy according to their feature selection. Account for the host’s native SDL library and fonts when distributing an executable. The current kits are consumed by local Cargo paths.

```sh
cargo test --workspace --locked --all-targets
cargo build --release --locked -p cue-library --bin cue-queue
cargo tree --locked -p cue-library -e normal
```

Use the supported-feature matrix to check a proposed screen before migrating it. The current responsive backend handles single-line text and independently scrolling panes. Full text editing, official Tailwind integration and a platform accessibility tree remain release work. Measure startup, memory and frame cost on the hardware you intend to ship. [Responsive coverage](responsive-layout.md) · [Release gates](frontend-roadmap.md) · [Verification protocol](verification.md)
