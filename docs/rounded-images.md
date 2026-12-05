<!-- Show how to fit and clip a cache-owned image in a responsive native view. -->
# Rounded images from a Rust texture cache

Set a uniform pixel radius on a responsive `img`. Its source can be a Rust prop or a field in a keyed row.

```html
<img src="{contact.photo}" alt="Contact portrait" class="portrait"/>
<style>
  .portrait {
    width: 40px;
    height: 40px;
    border-radius: 20px;
    object-fit: cover;
    background-color: #486078;
  }
</style>
```

The background paints while the image loads. The image uses its full authored box for `cover`, `contain` or `fill`. Scrolling clips the visible portion of that box. The exposed corners show the content behind the image.

```rust
let mut show = |p: &mut SdlPainter<'_>, slot: MediaSlot<'_>| {
    if let Some(texture) = photos.get(slot.source) {
        p.paint_texture(slot, texture)?;
    }
    Ok(())
};
contacts::paint_with_props(&mut MediaPainter::new(painter, &mut show), ui, &props)?;
```

The application owns the texture and its upload. Scrolling, resizing and reusing a source in several rows can all draw the same texture. SDL uses the existing texture copy for a square image. For rounded images it clips that same copy to non-overlapping horizontal bands, merging adjacent bands of equal width. The SDL software backend scales into one reusable texture for the visible area before drawing those bands. This avoids a source-sampling shift in clipped software blits. The original source crop and alpha are preserved. Work grows with the visible corner radius. Edges snap to logical pixels and scale with the SDL canvas.

A custom presenter gets `slot.bounds`, `slot.clip` and `slot.radius` in logical pixels. Use `slot.contains(x, y)` for a host interaction that belongs to the image itself. A button containing a portrait keeps its own clickable area, including any exposed corner or label. Keyboard focus stays on the button. The radius applies to the image. Rounded ancestor overflow and live surface masks are outside this API. Hosts that construct `MediaSlot` literals supply `radius: 0` for a rectangular slot.

Run `cargo test --locked -p cue-library --test rounded_media -- --test-threads=1` for the two native examples. The contact strip checks a partially visible portrait, button hits and outside pixels. The resized photo proof compares each pixel against the original rectangular cover sample or the page color at 1× and 2×. [Contact strip](../examples/library/views/contact_strip.html) · [Photo proof](../examples/library/views/photo_proof.html) · [Native regressions](../examples/library/tests/rounded_media.rs)
