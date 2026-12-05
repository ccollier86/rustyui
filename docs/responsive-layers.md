<!-- Show how to keep one responsive page and player mounted while an authored modal or drawer owns input. -->
# Open a drawer over a running page

The TV Browser example opens Categories over a playing channel. Press Enter on an episode to enter the guide, activate Categories, move between choices with the D-pad, then press Back. The guide retains its player, scroll position and invoking control. Run the example with `cargo run --locked -p cue-library --example tv_browser`. [Runnable app](../examples/library/examples/tv_browser.rs)

## Author the two views

Keep the player in the guide. Give the toolbar a fallback button for when a background update removes both the opener and the selected channel.

```html
<surface id="channel" style="width:100%;height:160px;background-color:#101216"/>
<button type="button" data-action="categories" data-focus-fallback="true">
  <span>Categories</span>
</button>
```

Create a separate responsive page for the drawer. Its root fills the current window. The translucent root paints above the guide, and the opaque aside occupies the right side. For a centered dialog use `justify-content:center;align-items:center` and size its panel in CSS. Give category buttons stable keys and bind selection and disabled state to the application model.

```html
<main data-responsive="true" data-viewport="400x200" title="Categories"
      style="display:flex;justify-content:flex-end;background-color:#00000040">
  <aside style="display:flex;flex-direction:column;width:40%;height:100%;background-color:#24364a">
    <button type="button" each="categories as category" key="category.id"
            aria-selected="{category.selected}" data-disabled="{category.locked}" data-action="choose">
      <span>{category.name}</span>
    </button>
  </aside>
</main>
```

## Compose the frame

Keep the base route and its `Interaction` for the lifetime of the guide. Pass the same host painter on every frame. Generated responsive `Props` implement `LayerView`, including props that borrow nested application rows.

```rust
let base = guide::Props { caption: Some("Full screen") };
let panel = categories::Props { categories: &choices };
state.paint_layers(&mut painter, &base, model.categories_open.then_some(&panel))?;
```

The base draws first. Its existing `MediaPainter` callback still receives the same surface ID, bounds and clip while the drawer is visible. The layer has independent layout, focus, pointer capture and scroll offsets. Resizing the window reflows both pages. A closed layer releases its state. [Guide rendering](../examples/library/examples/tv_browser/render.rs) · [Drawer markup](../examples/library/views/tv_categories.html)

## Handle input and Back

The SDL application and routed frontend loops send input to the active layer. While the drawer is open, decode actions with `categories::action`. Continue delivering playback ticks and worker messages to their owners. The app owns visibility, so Back and a Close button can apply the same change.

```rust
if let AppEvent::Navigate(nav) = &event {
    if model.categories_open && nav.key == NavigationKey::Back {
        nav.consume();
        model.categories_open = false;
        return true;
    }
}
```

In a custom host, call `state.resize(&guide::PAGE, viewport)?` before drawing. Use `input_layer` for hit-testing, text editing, focus inspection and action delivery. Check Back before normal traversal. Frame deadlines and presentation stay in your event loop.

```rust
if model.categories_open && matches!(input, Input::Escape) {
    model.categories_open = false;
    return Ok(true);
}
let (page, owner) = state.input_layer(&guide::PAGE);
let dirty = owner.handle_page(page, input);
// Read any nested row path before take_action drains the activation.
let path = owner.activated_row_path().map(<[u64]>::to_vec);
if let Some(target) = owner.take_action() {
    // Decode target with the active view's generated action function.
}
```

Opening focuses the first eligible selected control, or the first enabled one. Tab wraps inside the drawer and D-pad navigation uses its geometry. Clicking the backdrop preserves focus and consumes the click. When the drawer closes, focus returns to the original control and its complete row-key path. A missing or disabled opener falls back to an eligible selected control, then the button marked `data-focus-fallback="true"`, then the first enabled control. Restoration preserves the base scroll offset. Layout still clamps an offset when the content or viewport shrinks. Each page may mark one non-repeated button as its fallback.

The compositor supports one modal or drawer at a time. Switching its page retains the original opener. Paint the video into the host UI surface for this compositing order. A separate native window or KMS hardware plane has its own platform stacking rules. The native regression uses a changing SDL texture and exercises selection, clipping, duplicate row keys, reorder, removal and the toolbar fallback. Physical Pi decoder and remote qualification belongs to the consuming application. [Native regression](../examples/library/tests/top_layers.rs) · [Controller test](../examples/library/examples/tv_browser/remote_test.rs)
