<!-- Introduce RustyUI and show how to build a native app with reusable HTML and CSS components. -->
# RustyUI

RustyUI lets you build a native Rust app’s interface with HTML and CSS. Lay out a page with flexbox or grid, style a button on hover, and turn a card you use twice into a component. Your Rust structs supply the data and your Rust code handles the clicks.

`cargo build` compiles those views into Rust code. The finished app draws directly into a native window without shipping a webview or parsing HTML and CSS at runtime. Our 90-view SDL test app builds to a 2.10 MB stripped executable on ARM64 Linux with SDL linked dynamically. [Size and build-time measurements](benchmarks/many-views/README.md)

![Signal Desk with playback controls, stereo meters, and a loudness history graph](docs/images/signal-desk.png)

*Signal Desk running natively. Try the playback controls and live meters with `cargo run --locked --release -p monitor` from this repository.* [See how the screen is put together](examples/monitor/views/midnight.html)

## Start an app

You’ll need Rust 1.88 or later, SDL2, and `pkg-config`. On macOS, `brew install sdl2 pkg-config` installs the native dependencies. On Debian or Ubuntu, install `libsdl2-dev`, `pkg-config`, and `fonts-dejavu-core`.

```sh
cargo install --locked --git https://github.com/ccollier86/rustyui cargo-rustyui
cargo rustyui new my-studio
cd my-studio
cargo run
```

The starter opens a working set list. Select **Still Air**, click **Reverse**, and the same cue stays selected. To change the layout, edit `views/queue.html`. To change what a button does, edit `src/queue/model.rs`. Run `cargo run` again to see your change.

You can also open the HTML preview with `cargo rustyui preview queue --open` or find the generated Rust with `cargo rustyui source queue`. If you already have a Rust app, you can add a single view to it. [Existing app guide](docs/getting-started.md#add-one-view-to-an-existing-crate)

## What you write

Here’s the starter’s list component. Each cue gets a card. CSS Grid decides how many fit in a row as you resize the window.

```html
<template props="entries:rows">
  <style>
    .grid {
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(216px, 1fr));
      grid-auto-rows: 104px;
      gap: 12px;
      flex-shrink: 0;
    }
  </style>
  <section class="grid">
    <cue-card each="entries as cue" key="cue.id" action="select"
              title="{cue.title}" detail="{cue.detail}" tone="moss"/>
  </section>
</template>
```

On the Rust side, bind the fields of your existing `Cue` struct once.

```rust
rustyui_sdl2::bind_row!(queue::CuesRow for Cue { key id; title, detail });
```

Pass the page `&set.cues`. Click a card and the app receives `queue::Action::Select { key }` with that cue’s ID. The card uses a shared component from the starter’s `ui-kit/` package. You can reuse that kit in another app or start your own with `cargo rustyui new-kit studio-kit`. [Card component](examples/library/views/components/cue-card.html) · [Rust model](examples/library/src/bin/queue/model.rs) · [Sharing a kit](docs/components.md#export-a-kit)

## What works today

Responsive pages support flexbox, grid, scrolling, keyboard focus, and virtual lists. The Track Browser example loads 5,000 tracks on a Rust worker. Expand a track, filter the list, open its album, and go Back. The app remembers the expanded track and your scroll position. [Track Browser walkthrough](docs/track-browser.md)

TV-style pages can keep focus on a keyed item, pin a scrolling season picker, and paint textures from your own artwork cache or player. Run `cargo run -p cue-library --example tv_browser` to try the episode browser and guide with arrow keys. [TV views walkthrough](docs/tv-views.md) · [Open a responsive drawer over a running page](docs/responsive-layers.md)

Discover composes searchable shelves from your own Rust records. The same title can appear in two shelves, keep its own focus in each, and share watch progress through the app model. Try `cargo run -p cue-library --example discover`. [Search, shelves, and playback controls](docs/discover.md)

For fixed-layout screens, the kit includes sliders, tabs, popovers, dialogs, and drawers. RustyUI supports a subset of HTML and CSS today. Tailwind and OS screen-reader integration are on the roadmap. [Fixed-layout controls](docs/native-screen.md#supported-fixed-screen-authoring) · [Supported CSS](docs/responsive-layout.md#current-authoring-surface) · [Roadmap](docs/frontend-roadmap.md)

For a planner, calendar, or programme guide, place a native interval layout in an HTML surface. RustyUI computes the visible cells, pinned headers, and pointer targets. Your app supplies records and chooses how markers and arrow keys behave. [Interval layout with planner and TV examples](docs/interval-lanes.md)

You can also give a button its position from Rust. The seat map uses this to put clickable seats on a floor plan. The same buttons support Tab, arrow keys, disabled states and a details dialog. Try `cargo run -p cue-library --example seat_map`. [Author a control over a native surface](docs/surface-controls.md)

## License

[MIT](LICENSE)
