<!-- Integrate native remote focus, sticky panels, artwork and live player textures into a Rust app. -->
# Build a TV view

Run the episode browser from the RustyUI checkout.

```sh
cargo run --locked -p cue-library --example tv_browser
```

Start on Season 2 and press Down. The highlight moves to Season 4 and the original episodes stay visible. Press Right to select Season 4 and focus its first episode when the worker delivers the records. Left returns to the season. Enter on an episode opens the guide. Enter on the preview expands it. Escape or the controller’s B button takes you back. The example draws a moving synthetic channel. Your app supplies its own player and artwork cache. [HTML view](../examples/library/views/tv_details.html) · [Rust model](../examples/library/examples/tv_browser/model.rs) · [Native drawing](../examples/library/examples/tv_browser/render.rs)

## Focus and selection

Enable spatial traversal with `state.set_directional_navigation(true)` when drawing the page. The SDL host accepts keyboard arrows and mapped game-controller D-pads. Direction changes focus, Enter or A activates the focused button, and Tab keeps its usual order. Vertical traversal retains a horizontal anchor when programmes on adjacent channels have different widths. Hidden, disabled and unmounted controls are skipped.

Use `AppEvent::Navigate` when the app decides where a direction or Back should go. Read the focused button with the generated action function. Call `consume()` to claim that command. Return `true` from the update when the app needs a frame.

```rust
if let AppEvent::Navigate(nav) = &event {
    if nav.key == NavigationKey::Right {
        if let Some(details::Action::Season { key }) = nav.focused_action(details::action) {
            nav.consume();
            return self.select(key, true);
        }
    }
}
```

Keep the selection and the pending destination in the Rust model. When the worker returns the episode rows, reconcile them and focus the requested key during the next draw. `focus_action` returns `false` when the target is unavailable. A successful transfer reveals the row inside its pane without emitting an activation.

```rust
details::layout_with_props(state, &props)?;
if let Some(action) = self.focus.get() {
    if state.focus_action(&details::PAGE, details::action, action) {
        self.focus.set(None);
    }
}
details::paint_with_props(painter, state, &props)
```

The guide claims Back from a programme to its toolbar, then to Categories, then to Home. The app handles those destinations using the same typed action enum. [Guide markup](../examples/library/views/tv_live.html) · [Remote interaction test](../examples/library/examples/tv_browser/remote_test.rs)

## Draw a responsive modal over the guide

Activate Categories to open an authored drawer above the running preview. The app keeps the same guide route and player, and Back restores the invoking control. [Responsive layers](responsive-layers.md)

## Pin a scrollable column

```css
.seasons {
    position: sticky;
    top: 8px;
    height: 64px;
    overflow-y: auto;
}
```

Give the enclosing section enough height for the pane to travel. The top inset is measured from the nearest vertical scrollport, and the pane leaves with the bottom of its section. Its children move and clip together for drawing, wheel targeting and pointer input. This implementation covers a nonnegative pixel top inset and rectangular scroll clips. Use separate columns for adjacent content. Overlapping sticky stacking contexts, horizontal stickiness and viewport-relative `calc()` are outside the supported subset.

## Show cached artwork and a bounded overview

```html
<img src="{episode.art}" alt="Episode artwork" class="art"/>
<p class="overview">{episode.overview}</p>
```

```css
.art { width: 64px; height: 48px; object-fit: cover; background-color: #223344 }
.overview { font-size: 12px; -webkit-line-clamp: 2 }
```

`src` accepts a literal, a text prop or a keyed row field. RustyUI passes that string to the host when the image is visible. The background occupies the slot while the cache loads. A typed completion message can request a frame with the same row key and geometry.

The native text painter measures the available width, breaks at spaces, splits long words on grapheme boundaries, and ellipsizes the final line on overflow. With automatic height, the native font provider measures the lines used, up to the declared clamp. An explicit height reserves a stable slot. The browser preview gets the corresponding multiline CSS. This text path targets simple left-to-right labels. Complex-script shaping, bidirectional text and variable-height virtualization remain open.

Responsive cards accept a uniform whole-pixel `border-radius` and `#rrggbbaa` backgrounds, including a focused button background. Set a radius on an image to clip its texture and fallback. Buttons keep their own hit bounds. [Rounded images](rounded-images.md)

## Present an existing player in the page

```html
<surface id="channel" class="preview">
  <button type="button" data-action="expand"><span>{caption}</span></button>
</surface>
```

Set the surface dimensions in CSS. Its default fallback is opaque black, and you can set another opaque `background-color`. Put Retry, Full screen or other caption controls inside it. The renderer paints the fallback, calls the presenter, then draws the children.

Wrap the SDL painter for the duration of a draw. Here `cache` and `player` belong to the application.

```rust
let mut present = |p: &mut SdlPainter<'_>, slot: MediaSlot<'_>| {
    let texture = match slot.kind {
        MediaKind::Image => cache.get(slot.source),
        MediaKind::Surface => player.current_texture(slot.source),
    };
    if let Some(texture) = texture {
        p.paint_texture(slot, texture)?;
    }
    Ok(())
};
let mut painter = MediaPainter::new(host, &mut present);
guide::paint_with_props(&mut painter, state, &props)
```

Texture ownership stays with the host. `slot.bounds` is the full logical rectangle. `slot.clip` is its currently visible portion. Cover crops the source centrally, contain letterboxes it, and fill stretches it. The default is fill for images and contain for surfaces. The presenter runs for visible slots. A host that separately tracks visibility can query `state.visible_bounds(node)`, which returns `None` once the slot leaves the viewport.

Reuse the same player key and Rust playback session in the fullscreen view. Missing frames and playback errors leave the opaque fallback available for an authored caption. Texture presentation participates in SDL paint order. Decoder setup, synchronization and hardware-plane composition belong to the host. [Fullscreen view](../examples/library/views/tv_fullscreen.html) · [Frame and clipping regression](../examples/library/tests/tv_live.rs)

## Project a time-based programme guide

Use a bounded host slot for a schedule with variable programme durations. Its ruler, channel labels, keyboard navigation and pointer hits share one projection. [Programme guide integration](programme-guide.md)

## Run the regressions

```sh
cargo test --locked -p cue-library --test tv_details --test tv_live --test top_layers -- --test-threads=1
cargo test --locked -p cue-library --example tv_browser -- --test-threads=1
cargo test --locked -p rustyui-canvas --test tv_guide
```

The tests use SDL software rendering, synthetic controller events and a portrait texture with colored bands to verify cropping. The Chromium fixture checks the sticky section boundary, clip edge, cover rule and 24 px text slot at two viewport widths. Pi controller mappings, driver presentation and actual decoder integration need a run with the host app on its target device. [Chromium fixture](../scripts/check-tv-preview.mjs)
