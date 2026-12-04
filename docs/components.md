<!-- How to build a native canvas app from HTML pages, reusable components and Cargo kits. -->
# Pages, components and kits

Start with one page. Move a piece into a local component when it needs a name or another instance. Move that template into a Cargo kit when another app needs it. All three forms produce native painter calls during a normal Cargo build.

## Wire an app

The [counter manifest](../examples/counter/Cargo.toml), [build script](../examples/counter/build.rs), [page](../examples/counter/views/home.html) and [Rust entry point](../examples/counter/src/main.rs) make up a runnable app. The example uses workspace paths. An independent app can use the [pinned Git dependencies](getting-started.md#add-one-view-to-an-existing-crate). The supplied SDL2 host needs SDL2 and pkg-config. An app with its own rendering surface implements the small [Painter trait](../crates/rustyui-canvas/src/lib.rs) and feeds input to an Interaction.

A standard SDL app uses two path dependencies. Add `rustyui-sdl2` to `[dependencies]` and `rustyui-kit` to `[build-dependencies]`. The build dependency exports the shared components and their compiler. Applications supplying their own painter can use `rustyui-canvas` directly. Add `rustyui-build` to build dependencies when registering your own kits.

```rust
//! Compile the app's views using the built-in controls.
/// Discover pages, apply the app's theme, and report authoring errors to Cargo.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    rustyui_kit::build()
}
```

Place `rustyui_sdl2::views!();` at module scope. A file named `views/settings/audio.html` becomes `views::settings::audio`. Every generated module exposes a static `PAGE` with its title, dimensions and input metadata. Pages with bindings expose typed `Props`. Pages with application buttons expose an `Action` enum and lookup function.

## Route pages and handle events

`rustyui_sdl2::run_app(model, page_for, deadline, update, draw)` runs the pages in one native window. Return a reference to a generated `PAGE` from `page_for` based on your Rust model. Dispatch with `event.action(page::action)`, update the model and return `true` to redraw. Draw the active module using `page::paint_with_props(painter, state, &props)`. The host resets focus and closes overlays when the active page changes. Return `None` from the deadline callback for an event-driven form. A host embedding the canvas in its own loop can use `Interaction::handle_page(&page::PAGE, input)` and `take_action().and_then(|hit| hit.action(page::action))`. Paint once with the initial props before accepting input, and repaint after a model change.

The [session router](../examples/monitor/src/settings.rs) and [application entry point](../examples/monitor/src/session.rs) show both pages using one live transport.

## Extract a component

A local component lives anywhere under `views/components/`. Its filename defines a unique, lowercase hyphenated tag. Each template declares its props, optional stylesheet and one root element. Component classes are private to that definition. IDs inside the template are private to each instance.

```html
<!-- views/components/session-label.html -->
<template props="title:text tone?:enum(quiet,accent)">
  <style>
    .label { font-size:24rem; font-weight:700; color:var(--label-ink, #f3f7e8) }
    .quiet { color:#939b8a }
    .accent { color:#b7e886 }
  </style>
  <h2 class="label {tone}">{title}</h2>
</template>
```

```html
<!-- views/home.html -->
<main data-viewport="640x360">
  <session-label title="{track_title}" tone="accent" style="left:24rem;top:24rem"/>
  <session-label title="Up next" tone="quiet" style="left:24rem;top:84rem"/>
  <ui-button action="skip_track" style="left:24rem;top:128rem">Skip track</ui-button>
</main>
```

The first instance reads `home::Props { track_title: Some(title) }`. The second embeds a literal. The button emits `home::Action::SkipTrack`. To give the browser preview a sample for dynamic text, write `<h2 data-text="{title}">Sample track</h2>` inside the component. The shorthand `{title}` by itself previews an empty label until Rust supplies its value.

| Prop declaration | Call site | Consumer |
| --- | --- | --- |
| `title:text` | `title="Today"` or `title="{headline}"` | A text element or another text prop. |
| `level:ratio` | `level="{progress}"` | `data-fill="{level}"` on a meter fill. A normalized `f32`. |
| `values:samples` | `values="{history}"` | `data-samples="{values}"` on a chart. A borrowed slice of normalized `f32` values. |
| `enabled:bool` | `enabled="{allowed}"` or `enabled="true"` | Bind `data-if` on a subtree or `data-disabled` on an ordinary button. |
| `press:action` | `press="save"` | `data-action="{press}"` on a button. |
| `target:id` | `target="details"` | `popovertarget="{target}"` resolves to the named panel in the caller's scope. |
| `tone?:enum(quiet,accent)` | `tone="quiet"` or omitted | A class token `{tone}` selects a declared variant at build time. |

Append `?` before the colon to make a prop optional. Props can be forwarded through several components. A binding contains one field name. Format dates or combine strings in the app's Rust model. The compiler reports invalid props, wrong types, invalid enum choices and unknown slot names at the authoring site.

## Supply content and styles

```html
<ui-button target="info" style="left:24rem;top:24rem">Details</ui-button>
<ui-popover id="info" heading="Session" style="left:24rem;top:80rem">
  <p slot="caption" style="left:24rem;top:20rem;font-size:12rem">STUDIO A</p>
  <p data-text="source" style="left:24rem;top:102rem;font-size:17rem">No file loaded</p>
</ui-popover>
```

The panel declares `<slot name="caption"/>` and `<slot/>`. Supplied children keep their caller's classes, IDs and bindings. Content inside a slot declaration is its fallback. A whole-value label such as `<ui-button action="save">{save_label}</ui-button>` borrows the calling page’s Rust string. Compose a sentence in Rust when it contains multiple fields. An instance can set `class`, `id`, `aria-label` and `style` on its root. The canvas subset supports auto popovers as direct children of the page and supports text inside buttons.

Use `views/theme.css` to customize a kit across the app. A leading `:root` block defines literal tokens. Components can use a whole-property reference such as `background-color:var(--button-bg, #34422b)`. Global class rules can follow the tokens. See the [counter theme](../examples/counter/views/theme.css) and the [button template](../crates/rustyui-kit/components/ui-button.html).

## Let the layout place the controls

The Settings page uses CSS Flexbox for its header, title, cards and footer. The cards have no authored widths or coordinates. Each receives one share of the available width. The card's column then lays out its heading, description and button in document order. These are the declarations for the two containers.

```css
.cards { display:flex; height:178rem; gap:48rem }
.card { display:flex; flex-direction:column; flex:1; padding:22rem 26rem 27rem; justify-content:space-between; background-color:#252824 }
```

Use `<div class="cards">` and `<section class="card">`, or use the kit’s `<ui-row>` and `<ui-column>` shorthand. Nest containers to build a page. The root supplies its design dimensions. Cross-axis stretch, fixed sizes, positive whole-number flex weights, gap, one-to-four-value padding, centering, edges and space-between are supported. Text in a column takes its line height from its resolved font size. A row with intrinsic-width text needs a width or a flex weight. Wrap dynamic content in a stable flex item when its siblings need fixed native hit regions.

Cargo invokes Taffy while compiling the page. Generated Rust contains the final rectangles and hit regions. Resizing the native window scales the authored design. Changing the design width, gap or number of cards and recompiling recalculates their positions. A resizable page opts into native Grid and Flexbox with `data-responsive="true"`. Its coordinates update at the actual window size. [Responsive layout](responsive-layout.md)

Use `place="center"` on a dialog or popover and `place="right"` on an edge drawer to place them relative to the viewport. Keep top-layer elements directly under the page. Both are available in the [Settings HTML](../examples/monitor/views/settings.html).

## Compose interactive controls

A drawer uses the same native modal behavior as a confirmation dialog. Put overlays directly under the page and reference their IDs from buttons. A close button can also emit a typed Rust action. A modal moves focus inside, traps Tab and Shift+Tab, and restores focus to its opener on dismissal. Auto popovers support outside-click dismissal. One top-layer panel can be open at a time.

```html
<ui-button dialog="confirm" command="show-modal">Delete draft…</ui-button>
<ui-dialog id="confirm" heading="Delete draft?" aria-label="Delete draft" style="left:180rem;top:80rem">
  <ui-button dialog="confirm" command="close" style="left:20rem;top:140rem">Cancel</ui-button>
  <ui-button dialog="confirm" command="close" action="delete" style="left:230rem;top:140rem">Delete</ui-button>
</ui-dialog>
```

A `ui-tabs` group contains `ui-tab` buttons that reference sibling `ui-tab-panel` IDs. Declare one tab with `selected="true"`. Click, Left, Right, Home and End select a panel. Panels may contain application buttons. A tab group can sit within a popover. See the [complete settings page](../examples/monitor/views/settings.html). Keyboard behavior follows the [tabs pattern](https://www.w3.org/WAI/ARIA/apg/patterns/tabs/) and the [modal dialog pattern](https://www.w3.org/WAI/ARIA/apg/patterns/dialog-modal/).

Use `<div data-if="can_undo" hidden="">…</div>` to hide an entire subtree until the Rust model supplies `Some(true)`. Use `<ui-button disabled="{empty}" action="reset">Reset count</ui-button>` to keep a button visible while removing it from hit testing and keyboard focus. Missing model values fall back to the HTML attributes. Conditional children inside a dialog or tab panel are supported. Put conditions inside those structural widgets so their ownership relationships stay valid. The [counter page](../examples/counter/views/home.html) and [model](../examples/counter/src/main.rs) exercise both forms.

A kit slider is `<ui-slider value="{volume}" aria-label="Preview volume"/>`. Read `event.change(settings::change)` and match `settings::Change::Volume(value)` in Rust. Supplying `Some(volume)` in `settings::Props` updates the thumb on the next frame. Custom horizontal ranges can declare integer `min`, `max`, `step` and `value` on `<input type="range" data-value="field" aria-label="…"/>`. Both endpoints and the initial value must lie on the step grid. Pointer drags remain captured outside the track. Arrow keys step the value and Home/End reach its limits. [Slider keyboard pattern](https://www.w3.org/WAI/ARIA/apg/patterns/slider/)

## Collections owned by Rust

Nested collections can bind a reusable component directly to a child slice such as `entries="{shelf.cards}"`. Rows can supply text, boolean conditions, selection and progress. [Nested model and binding examples](discover.md)

A responsive page can pass its collection to a component with `<cue-queue entries="{cues}"/>`. The reusable component declares the collection once. Its row can itself come from another kit.

```html
<template props="entries:rows">
  <section>
    <cue-card each="entries as cue" key="cue.id" action="select"
              title="{cue.title}" detail="{cue.detail}" tone="moss"/>
  </section>
</template>
```

The compiler infers `CuesRow` from the fields actually used. `rustyui_sdl2::bind_row!(queue::CuesRow for Cue { key id; title, detail })` maps those accessors to a domain model. Use `title => metadata.name` for a nested field, or implement the trait for computed values. Assign `cues: &model.cues` in the page props. For small views, construct the generated `CuesItem { id, title, detail }` directly. A single handler covers all rows.

```rust
if let Some(queue::Action::Select { key }) = event.action(queue::action) {
    model.select(key);
}
```

A key is a unique `u64` within a collection. Sorting preserves focus on the same control and row. Removing the focused row clears focus. Changing the set or order cancels an outstanding press. Empty slices render zero rows. An unchanged key sequence reuses layout on a repaint at the same viewport. The default `paint_with_props` checks the supplied keys on each paint and mounts every row in a regular list. For large collections, use the [fixed-height virtual list and `paint_versioned`](track-browser.md#bound-the-layout-work). Nested iteration, row-local IDs and row fields other than display strings and the key currently produce compiler errors. [Runnable model](../examples/library/src/bin/queue/model.rs) · [Native interaction scenarios](../examples/library/src/bin/queue/tests.rs)

To design with sample data, put `queue.preview.json` next to `queue.html`. Top-level strings fill text props. An array of objects supplies the stable keys and row strings. Missing lists in a supplied fixture are empty. The build writes those example values only to the standalone browser preview. The app receives its real data from Rust. `cargo rustyui preview queue -p cue-library --open` opens that HTML, and `cargo rustyui source queue -p cue-library` locates its native implementation. [Example fixture](../examples/library/views/queue.preview.json)

## Export a kit

For an app and its own ready-to-edit kit together, run `cargo rustyui new my-studio`. The responsive set list is the default for new apps. The existing `--responsive` flag selects it explicitly, and `--fixed` creates the fixed-layout counter. The responsive app already imports its `ui-kit/` package. When updating RustyUI, keep the app and any kits that export its types on the same source and revision. Run `cargo test` inside the app to exercise row edits, keyboard focus and selection through the native window.

Create a kit with `cargo rustyui new-kit studio-kit`. Add templates under `components/` and Cargo exports them by their lowercase hyphenated filename. Subfolders organize templates. The tag name stays the same when a template moves between folders. Duplicate tags identify both files in the build error. The scaffold includes the build script, library entry point and package include list. One template can call another in the same kit. The standard controls use the same discovery mechanism. [Runnable kit](../examples/studio-kit)

1. Add the kit to your application's build dependencies with `cargo add --build --path ../studio-kit`.
2. In the app's build script, call `rustyui_kit::views().library(studio_kit::COMPONENTS).build()`. Chain another `.library(...)` to use a second kit.
3. Use the tag in a page or a local component. The starter action card uses responsive CSS. Enable the host's `responsive` Cargo feature and mark the page with `data-responsive="true"`.

```html
<action-card action="open_session" tone="moss">
  <h2>{project_title}</h2>
  <p>Open session</p>
</action-card>
```

The app supplies `project_title` through the page’s generated props and handles `Action::OpenSession` in Rust. The kit owns the button, spacing, theme fallbacks, hover and focus styles. The caller owns its slot content and action. Only reachable templates contribute native paint code. Authors needing an explicit list can still export `ComponentSource` values with `component!()`. [Composed cue card](../examples/library/views/components/cue-card.html) · [Registered kit](../examples/library/build.rs)

## Inspect and verify

```sh
cargo install --locked --git https://github.com/ccollier86/rustyui cargo-rustyui
cargo rustyui new my-studio
cargo rustyui check -p counter
cargo rustyui list -p monitor
cargo rustyui preview settings -p monitor --open
cargo rustyui source settings -p monitor
cargo test --locked --workspace --features monitor/verify-composition
```

The optional Cargo subcommand uses the current package or an explicit `-p` and reads Cargo's build-script output. Omit the page name in a single-page app. The project commands create a new directory with pinned Git dependencies. An explicit `--library PATH` uses that local checkout for each RustyUI package. The HTML preview is a self-contained file that can be opened offline and exercises browser hover, focus and popovers. App actions and timed data updates run in the native executable. The parity test compares Signal Desk's generated module, native framebuffer and emitted actions with its standalone reference. The counter test checks a native button changing the model, the painted label and keyboard popover dismissal.

## Component state

A component can declare private boolean flags with `state="expanded=false"` and expose typed inputs through its usual props. Use `bind_model!` to connect shared drawer visibility and slider values to an existing Rust struct. [Model and local state walkthrough](component-state.md) · [Responsive row state and kit controls](track-browser.md)
