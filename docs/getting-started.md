<!-- Take a Rust developer from a checkout to a tested, model-driven native page in an ordinary Cargo application. -->
# Build your first native view

A RustyUI app has three moving parts. HTML and CSS describe the view. A build script compiles that view to a Rust module. Your application lends the module values and handles its typed actions. This walkthrough ends with a native counter you can operate using a mouse or keyboard.

## Try the starter

Use Rust 1.88 or newer, Cargo, and an SDL2 installation visible to `pkg-config`. Check the native dependency with `pkg-config --modversion sdl2`. The SDL painter uses platform fonts. The tested Mac configuration uses Arial and Menlo. The current Linux font paths are under `/usr/share/fonts/truetype/dejavu`. This checkout provides local Cargo packages. [Dependency manifests](../examples/library/Cargo.toml) · [Font lookup](../crates/rustyui-sdl2/src/typeface.rs)

From the RustyUI checkout, install the optional starter, then create the app in a new sibling directory.

```sh
cargo install --locked --path tools/cargo-rustyui
cd ..
cargo rustyui new my-studio
cd my-studio
cargo test
cargo run
```

Select **Still Air**, choose **Reverse**, and then choose **Remove**. The selected cue moves and the Rust model removes that same cue. Narrow the window and add enough cues to overflow. Scroll using the wheel, grab the bar at the right, or press Tab to bring the next control into view. A held Space key shows the active button color and releasing it activates the button.

| To change | Edit in the new app |
| --- | --- |
| Page structure and toolbar CSS | `views/queue.html` |
| How a collection is laid out | `views/components/cue-queue.html` |
| A row’s content | `views/components/cue-card.html` |
| Card styling shared with other apps | `ui-kit/components/action-card.html` |
| Values, identity and application actions | `src/queue/model.rs` |
| Browser-only example data | `views/queue.preview.json` |

Run `cargo rustyui preview queue --open` to open the compiled standalone HTML. Run `cargo rustyui source queue` to print the generated Rust file’s location. Run `cargo run` after editing a source file. The browser displays the design fixture. The native window executes the application model.

## Add one view to an existing crate

The following complete example assumes the RustyUI checkout is a sibling of your application. Adjust the two dependency paths if you keep it elsewhere. If your crate already has a build script, add the view compilation call to it.

From the application directory, register the host and compiler and create the view directory.

```sh
cargo add --path ../rustyui/crates/rustyui-sdl2 --features responsive
cargo add --build --path ../rustyui/crates/rustyui-kit
mkdir -p views
```

### `build.rs`

```rust
//! Compile this application's HTML views during a normal Cargo build.

/// Discover views and components and return any located authoring errors to Cargo.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    rustyui_kit::build()
}
```

### `views/home.html`

```html
<!-- Show the current count and emit an increment action from a native button. -->
<main data-responsive="true" data-viewport="480x260" title="Tally" class="page">
  <style>
    .page {display:flex;flex-direction:column;gap:20px;padding:24px;background-color:#18221f;color:#eef5ef}
    .heading {font-size:24px;font-weight:700}
    .count {font-size:36px;font-weight:700}
    .add {width:148px;height:40px;display:flex;align-items:center;justify-content:center;background-color:#374e43}
    .add:hover {background-color:#486052}
    .add:focus-visible {background-color:#516e5d}
    .add:active {background-color:#698773}
    .label {width:112px}
  </style>
  <h1 class="heading">Tally</h1>
  <p class="count" data-text="total">0</p>
  <button type="button" class="add" data-action="increment"><span class="label">Add one</span></button>
</main>
```

### `src/main.rs`

```rust
//! Route native tally actions to the Rust model and borrow its value for painting.
use rustyui_sdl2::AppEvent;

rustyui_sdl2::views!();
use views::home;

/// Open the native window and ask for a redraw when the count changes.
fn main() -> Result<(), String> {
    rustyui_sdl2::run_app(
        0_u64,
        |_| &home::PAGE,
        |_| None,
        |count, event: AppEvent<'_>| match event.action(home::action) {
            Some(home::Action::Increment) => {
                *count += 1;
                true
            }
            None => false,
        },
        |count, state, painter| {
            let total = count.to_string();
            home::paint_with_props(painter, state, &home::Props { total: Some(&total) })
        },
    )
}

#[cfg(test)]
mod tests;
```

The third argument returns the next time the app needs a tick. `None` lets SDL wait for input. Returning `true` from the action handler requests a paint with the updated count. The borrowed string only needs to live through that paint call.

### `src/tests.rs`

```rust
//! Verify keyboard activation against the compiled page without opening a desktop window.
use super::home;
use rustyui_sdl2::canvas::{Input, Interaction};

#[test]
/// Move focus to the authored button and dispatch Enter through its generated action map.
fn keyboard_increments() -> Result<(), String> {
    let mut ui = Interaction::default();
    ui.resize(&home::PAGE, home::SIZE)?;
    ui.handle_page(&home::PAGE, Input::Tab(false));
    ui.handle_page(&home::PAGE, Input::Enter);
    let action = ui.take_action().and_then(|hit| hit.action(home::action));
    assert_eq!(action, Some(home::Action::Increment));
    Ok(())
}
```

Run `cargo test`, then `cargo run`. The initial count is zero. Click **Add one**, or Tab to the button and press Enter, to increment it. Rename `data-action="increment"` to `data-action="advance"` and rebuild to see how a change to HTML also changes the Rust enum your editor and compiler see.

## What to try next

| Task | Working example |
| --- | --- |
| Load 5,000 keyed rows, retain scroll on Back, and wake the UI from a worker | [Build a native track browser](track-browser.md) |
| Feed a view from files or a background service | [Load real rows and return to idle](app-cookbook.md#load-real-data-without-blocking-the-window) |
| Reuse a row across views or Cargo packages | [Compose and share a component](app-cookbook.md#share-a-card-across-applications) |
| Connect settings, dialogs and native form edits | [Route pages and handle forms](app-cookbook.md#route-pages-and-handle-forms) |
| Draw into an existing application's window | [Embed in an existing event loop](app-cookbook.md#embed-in-an-existing-event-loop) |
| Decide whether a screen fits today’s capabilities | [Responsive support](responsive-layout.md) · [Fixed-layout support](native-screen.md) |
