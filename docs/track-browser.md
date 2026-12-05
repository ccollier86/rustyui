<!-- Walk through a native app with keyed state, virtual rows, worker messages, typed routes and a shared kit. -->
# Build a native track browser

Track Browser loads 5,000 records on a Rust worker, displays them in a resizable window and opens a detail page by record ID. Run it from the checkout with SDL2 installed.

```sh
cargo run --locked --release -p cue-library --bin track-browser
```

Open **Details** on track 0002. Choose **Filter favorites** to hide even-numbered tracks, then choose it again. Track 0002 is still expanded. Choose **Reverse order** and press End to find it near the bottom. Open its **Album**, then **Back to tracks**. The list restores your scroll position and the expanded row. [Page](../examples/library/views/catalog.html) · [Row component](../examples/library/views/components/track-entry.html) · [Rust app](../examples/library/src/bin/track-browser.rs)

## Author a row once

The page names a collection, a stable key, and the fields a component takes. The build generates a `TracksRow` trait from those uses. Bind it directly to the fields of your domain type, or use the generated borrowed `TracksItem`. The application passes an ordinary slice.

```html
<track-entry each="tracks as track" key="track.id" virtual="true"
             title="{track.title}" detail="{track.detail}"/>
```

Map the key and labels once in Rust. A differently named field can use `title => metadata.name`. A computed value can still use a handwritten implementation of the generated trait.

```rust
rustyui_sdl2::bind_row!(catalog::TracksRow for Track { key id; title, detail });
```

A template can declare `state="expanded=false"`, pass `toggle="{expanded}"` to a kit action, and put `data-if="{expanded}"` on the details. The generated dependency table identifies the elements controlled by that flag. Native layout removes hidden boxes from the flow. An ordinary action inside the same row delivers `catalog::Action::OpenAlbum { key }`. Page-level declarations use the same `state` syntax. A flag passed into a child retains its declaring component's scope. [Row markup](../examples/library/views/components/track-entry.html) · [Generated interface in use](../examples/library/src/bin/tracks/model.rs)

## Bound the layout work

For an ordinary list, omit `virtual` and call `paint_with_props`. For a virtual list, place the repeated component last in a root flex column with `overflow-y:auto`. Give the row and any header siblings a positive whole-pixel CSS height and `flex-shrink:0`. Put padding, gaps and conditional content **inside** those boxes. The compiler reports unsupported stride rules at build time.

The native layout mounts the visible rows plus up to two on either side. At 820 × 560, the example's 100 px toolbar and 82 px rows produce eight mounted records at the top and twelve at the tested midpoint. Rust owns all 5,000 records. The host keeps a validated key sequence, mounted geometry and sparse entries for toggled row flags. Duplicate keys reject the update while preserving the previous layout.

`paint_with_props` checks the key sequence on each requested draw. For a large collection, `paint_versioned` skips that scan while the revision is unchanged. A regression test counts 5,000 key reads at mount and zero more across ten scroll-and-paint steps at the same revision. Increase the revision whenever records are added, deleted, filtered or reordered. Label-only updates can reuse it. If your slice represents a filtered projection, supply a membership test against the backing collection. RustyUI then releases a row's edited state when its record is deleted. With a slice alone, removing a key from the slice ends its state lifetime.

```rust
let props = catalog::Props {
    tracks: library.visible(),
    summary: Some(&library.summary),
};
let version = RowVersion::new(library.revision);
catalog::paint_versioned(
    painter, interaction, &props,
    version.with_membership(&|_, id| library.contains(id)),
)?;
```

Import `RowVersion` from `rustyui_sdl2::canvas`. The first membership argument is the authored collection name, for pages that use multiple lists. Fixed-height virtualization currently supports one repeated block per page. [Model and sort order](../examples/library/src/bin/tracks/model.rs)

## Deliver a background result

`run_frontend` gives its startup callback the model and a `UiSender<T>`. Keep a sender on the model if later actions need to start work. Call `run_task` for a single query. A long-lived producer such as a device listener can keep a clone and call `send` for each update. Choose a struct or enum for `T`, including an error variant when the operation can fail. The example sends its whole initial result as one message.

```rust
rustyui_sdl2::run_frontend(
    App::new(),
    |app| app.history.screen(),
    |_| None,
    |_, ui| ui.run_task("catalog", Track::demo),
    App::update,
    |app, state, painter| app.draw(state, painter),
)
```

`run_task` starts one detached native thread. Its return value becomes a message. A launch error returns to the caller immediately. An in-flight task can finish after the window closes. For streaming producers or explicit handling of an undelivered value, use `UiSender::send` directly.

The SDL loop sleeps between events when the deadline returns `None`. The first queued message wakes it. A burst shares that wake and the UI thread applies queued messages in order. Return `true` from the update callback when the model needs repainting. A send after the window closes returns `Err(value)`. The inbox retains every queued message until delivery. For a high-rate meter, aggregate samples before sending if you only display the latest reading. [Message channel](../crates/rustyui-sdl2/src/messages.rs)

## Navigate with typed destinations

A view named `album.html` with `route-param="id"` on its main element generates `views::Route::Album { id: u64 }`. A parameterless view generates a unit variant. Nested view paths contribute to the variant name. Rust checks the destination and its payload when compiling the app.

```rust
let mut history = History::new(Route::Catalog, ());
history.retain_ui();
history.push(Route::Album { id: 42 }, ());
assert!(history.back());
assert_eq!(history.route(), &Route::Catalog);
```

Each entry stores the application view state you pass to `new` or `push`. Use `()` when the route carries enough information. Call `retain_ui()` on entries where Back should restore native scroll, focus and component flags. A fresh entry starts with default native state. The host treats Album 42 and Album 43 as distinct destinations even though they share a compiled page. [Album view](../examples/library/views/album.html) · [History implementation](../crates/rustyui-canvas/src/navigation.rs)

## Share a kit and expose control labels

The standard build-time kit includes `ui-action`, `ui-command-menu` and `ui-icon-album` for responsive views. The menu is an inline command disclosure with keyboard-focusable actions. Fixed-layout pages can use `ui-slider`, `ui-popover`, `ui-dialog` and the other fixed controls. Override tokens such as `--action-bg` in the app's `views/theme.css`. Only components reached by a view contribute native painting code. [Shared components](../crates/rustyui-kit/components) · [Publish your own kit](components.md)

The shipped album icon is a monochrome SVG compiled to rectangle coordinates. The supported artwork uses an integer `viewBox` starting at zero, `fill="currentColor"`, and `preserveAspectRatio="none"`. It draws with the host's ordinary rectangle primitive and needs no SVG library at run time. Paths and multicolor artwork are outside this first icon format. [Icon source](../crates/rustyui-kit/components/ui-icon-album.html)

After layout, call `catalog::visit_controls(&interaction, |control| { /* forward to host */ })`. Each entry provides a role, authored label, optional bound label field, keyed identity, logical bounds, focus and enabled state. For responsive controls, the bounds cover the part inside the window and every enclosing scroll pane. Fully clipped and hidden rows are omitted. Visible disabled rows are included with `enabled == false`. Keyboard navigation can still reveal an offscreen row. When a modal is open, visit its view with the interaction returned by `input_layer`. Sliders additionally expose the current value. Supply `aria-label` on an icon-only control. When a name comes from bound text, the host can resolve the returned field using the row key and its current model. This is the adapter interface for an embedding host. OS screen-reader bridges are still open work.

## Verify it locally

```sh
cargo test --locked -p cue-library --bin track-browser
cargo rustyui preview catalog -p cue-library --open
cargo rustyui source catalog -p cue-library
```

With Playwright installed, run the browser regression with `node scripts/check-track-preview.mjs "$(scripts/view-output preview catalog -p cue-library)" "$(scripts/view-output preview album -p cue-library)"`. The preview uses three sample records and has working independent disclosures. The native executable owns sorting, filtering, record loading and navigation. The tests exercise the real generated views, verify the mounted row counts, check Back and deletion, and deliver ordered worker messages through a waiting SDL event loop. [Tests](../examples/library/src/bin/tracks/tests.rs) · [Browser fixture](../examples/library/views/catalog.preview.json)
