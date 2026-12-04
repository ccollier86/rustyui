<!-- Introduce RustyUI and take a new user from a native demo to a component in their own app. -->
# RustyUI

Write the view in HTML and CSS. Keep the application in Rust. RustyUI compiles pages and reusable components into ordinary Rust during `cargo build`. Your app supplies the data, handles typed actions, and draws into a native window. The HTML parser and CSS compiler stay on the build machine. The shipped app runs without a webview or JavaScript engine.

![Signal Desk running natively, with a stereo level meter, loudness history and playback controls](docs/images/signal-desk.png)

*Signal Desk, captured from the native SDL framebuffer. Its Rust model drives the transport, meters and settings.* [Explore the page and its components](examples/monitor/views/midnight.html)

## Run a native app

You'll need Rust 1.88 or later, SDL2, and `pkg-config`. On macOS with Homebrew, run `brew install sdl2 pkg-config`. On Debian or Ubuntu, install `libsdl2-dev`, `pkg-config`, and `fonts-dejavu-core`.

```sh
git clone https://github.com/ccollier86/rustyui.git
cd rustyui
cargo run --locked --release -p monitor
```

Press **Pause** to freeze the meters, open **Settings** to adjust the output gain, then return to the monitor. For a resizable layout, run the Cue Queue example. Select **Still Air**, reverse the list, then remove the selection. Rust receives the same cue ID after the row moves.

```sh
cargo run --locked --release -p cue-library --bin cue-queue
```

## Try a complete frontend

Track Browser loads 5,000 tracks on a Rust worker. Expand a track, filter the list, reverse the order, then open its album and go Back. The expanded state follows the record, and Back restores the scroll position. Layout mounts eight rows at startup in the example’s 820 × 560 window.

```sh
cargo run --locked --release -p cue-library --bin track-browser
```

The view composes a shared button, an icon and a keyed row component. The Rust side receives typed actions and background updates through the same sleeping SDL loop. To trace a click from HTML through to the model, start with the row and the app’s `update` method. [Row component](examples/library/views/components/track-entry.html) · [Rust app](examples/library/src/bin/track-browser.rs) · [Complete walkthrough](docs/track-browser.md)

## What you write

Here's the list component from Cue Queue. Its parent passes in a collection with `<cue-queue entries="{cues}"/>`. Each cue becomes a card with its own identity and a typed selection action.

```html
<template props="entries:rows">
  <style>
    .grid {
      display: grid;
      flex-shrink: 0;
      grid-template-columns: repeat(auto-fit, minmax(216px, 1fr));
      grid-auto-rows: 104px;
      gap: 12px;
    }
  </style>
  <section class="grid">
    <cue-card each="entries as cue" key="cue.id" action="select"
              title="{cue.title}" detail="{cue.detail}" tone="moss"/>
  </section>
</template>
```

Connect your own records to that component in one line.

```rust
rustyui_sdl2::bind_row!(queue::CuesRow for Cue { key id; title, detail });
```

The application's `Vec<Cue>` stays in Rust. The generated props borrow it for a draw, and a click comes back as `queue::Action::Select { key }`. Changing a field name in the markup changes the generated Rust interface, so the compiler points you to the model code that needs updating. The card itself composes a shared button from a separate Cargo package. [List component](examples/library/views/components/cue-queue.html) · [Card](examples/library/views/components/cue-card.html) · [Rust event handler and draw call](examples/library/src/bin/cue-queue.rs) · [Application model](examples/library/src/bin/queue/model.rs)

## Start your own app

Install the Cargo command and create a project wherever you keep your apps. The starter pins RustyUI to a public Git revision. You can commit the generated app and its `Cargo.lock` and build them on another machine with the same native prerequisites.

```sh
cargo install --locked --git https://github.com/ccollier86/rustyui cargo-rustyui
cargo rustyui new my-studio
cd my-studio
cargo test
cargo run
```

Use `cargo rustyui new-kit studio-kit` to start a standalone component library. When developing against a local RustyUI checkout, pass `--library /path/to/rustyui` to either starter.

Edit a page in `views/`, a local component in `views/components/`, or a shared component in `ui-kit/components/`. A normal Cargo build picks up the change. To inspect either side of the compiler, run `cargo rustyui preview queue --open` for the standalone HTML or `cargo rustyui source queue` for the generated Rust path.

Already have a Rust app? Add `rustyui-kit` as a build dependency, call `rustyui_kit::build()` from `build.rs`, and import the generated pages with `rustyui_sdl2::views!();`. An app that owns its window and renderer can implement the canvas painter directly. [Build your first view in an existing app](docs/getting-started.md#add-one-view-to-an-existing-crate) · [Embed in an existing event loop](docs/app-cookbook.md#embed-in-an-existing-event-loop)

## What works today

RustyUI is an early library with two native layout paths. Both accept reusable components, scoped styles, slots and Rust-owned data.

| For this kind of screen | Available today | Example |
| --- | --- | --- |
| A resizable collection or dashboard | Native Grid and Flexbox layout through Taffy, keyed and virtualized rows, private component flags, root scrolling, keyboard focus, hover and pressed states | [Cue Queue](examples/library/views/queue.html) |
| A fixed-design screen with layered controls | Build-time layout, page navigation, popovers, tabs, modal dialogs, drawers, sliders, meters and charts | [Signal Desk settings](examples/monitor/views/settings.html) |
| A view backed by real I/O | A background Rust worker, loading and error states, keyed file selection and refresh | [Local Files](docs/app-cookbook.md#load-real-data-without-blocking-the-window) |

Today you author the supported CSS subset directly. Official Tailwind integration, multiline text shaping, nested scrolling and OS screen-reader integration are roadmap items. Responsive and fixed-page controls have separate coverage tables. An experimental emitter also supports embedding a component in an existing egui app. [Responsive CSS](docs/responsive-layout.md#current-authoring-surface) · [Fixed-screen controls](docs/native-screen.md#supported-fixed-screen-authoring) · [egui example](docs/authoring.md) · [Roadmap](docs/frontend-roadmap.md)

## Footprint and layout accuracy

On an Apple M3 Pro, the signed Cue Queue release executable measured **904,272 bytes**. It dynamically links the host’s SDL2 library and uses system fonts. Across **524 rectangle comparisons** for Cue Queue and Cue Library, the largest position or size difference from Chromium was **0.797 CSS pixels**, including grid breakpoints and scrolled viewports. Chromium runs in the comparison harness only. The measurements cover executable size and element geometry on this setup. [Measurements and reproduction commands](docs/responsive-layout.md)

## Documentation

- [Track Browser](docs/track-browser.md) connects virtual rows, typed worker messages, navigation history and a shared kit in one native app.
- [Component state](docs/component-state.md) binds a drawer and slider to ordinary Rust fields and gives reusable components private UI state.
- [Getting started](docs/getting-started.md) builds a complete counter and tests its keyboard action.
- [Components and kits](docs/components.md) covers typed props, slots, themes, and sharing a kit between apps.
- [Application cookbook](docs/app-cookbook.md) connects views to data, forms, navigation, and a host event loop.
- [Verification](docs/verification.md) explains how to reproduce the native comparisons and interpret their results.

## License

RustyUI is available under the [MIT License](LICENSE).
