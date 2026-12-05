<!-- Explain how keyed HTML buttons use host-supplied geometry, native focus and modal input. -->
# Buttons on a native surface

When Rust already knows where something belongs, give its rectangle to an HTML button. On a seating plan that rectangle comes from the venue. On a planner it comes from a task's start and duration. Both use ordinary typed actions, focus and control visitation.

## Put a button on the floor plan

```html
<surface id="floor" alt="Auditorium seating" style="height:192px;background-color:#20313a">
  <button each="seats as seat" key="seat.id" type="button"
          data-region="{seat.rect}" data-disabled="{seat.unavailable}"
          data-action="inspect">{seat.label}</button>
</surface>
```

Rust supplies logical pixels relative to the surface's top-left corner, including when a parent scrolls. A collection key must stay stable across frames and be unique within that collection.

```rust
let seats = [floor::SeatsItem {
    id: 17,
    label: "A1",
    rect: [8, 18, 76, 42], // x, y, width, height
    unavailable: false,
}];
let base = floor::Props { seats: &seats };
ui.resize(&floor::PAGE, window_size)?;
ui.paint_layers(painter, &base, details.as_ref())?;
```

The compiler generates the row type and `floor::Action::Inspect { key }`. You can bind your existing row type through the generated row trait. A reusable HTML component can declare a `rect` prop and forward it to `data-region`. For a standalone HTML preview, give each sample row a rectangle in the sibling `.preview.json` file. [Seat markup](../examples/library/views/seat_map.html) · [Sample data](../examples/library/views/seat_map.preview.json) · [Runnable app](../examples/library/examples/seat_map.rs)

## Feed a measured layout

If your records already have local rectangles, pass them directly. If the host computes a layout in window coordinates, read the named slot after resizing the page. It exposes the full `bounds` and visible `clip` of the current layout. A fully clipped slot returns `None`.

```rust
if let Some(slot) = planner::surface_slot(&ui, "work") {
    // Each projected task has a window-space rectangle and a durable application key.
    for task in project_visible_tasks(slot) {
        rows.push(planner::TasksItem {
            id: task.id,
            rect: slot.local_rect(task.bounds),
            title: task.title,
        });
    }
}
```

Supply only visible records for a large model. The planner consumes `lanes::Frame::regions()`. A label or a click-through marker can stay in the host's paint callback. A task or clickable marker becomes a button. If interval IDs are unique only within a lane, give each (lane, interval) pair a stable application key before combining them into one collection. [Planner projection and input](../examples/library/examples/project_planner/board.rs)

### When the surrounding layout changes

Suppose the user opens a toolbar or resizes the window while details are open. Keep the domain cursor in the app and keep the last projected rows until you have measured the new layout.

1. Call `ui.resize(&view::PAGE, window_size)?`. Build the base props with the **new** toolbar, filter and header values and the **previous** projected rows. Import `rustyui_sdl2::canvas::LayerView` and call `base.prepare(&mut ui)?` to apply those layout changes. On the first frame the previous rows can be empty.
2. Read `view::surface_slot(&ui, id)` from the prepared layout. Reproject against its current bounds and clip, convert visible rectangles with `slot.local_rect`, and replace the projected rows. If the slot disappears, supply an empty slice. Projected buttons occupy no space in the surrounding layout, so this step does not require a measurement loop.
3. Pass the final base props and current dialog to `ui.paint_layers`. Keep dispatching input through `ui.input_layer` while the dialog is open. On close, the compositor restores the opener using the final row keys and geometry.
4. For a user-initiated move along the host's axis, the app chooses its cursor and next key. Prepare the final props before calling `ui.focus_action` on the active base view. A pass-through marker belongs in the surface paint callback and needs no button row.

The seat-map regression narrows the window under an open dialog, changes row order, remeasures the surface and moves the opener to its new right edge. Closing the dialog restores that same seat at its new bounds. [Resize and restoration test](../examples/library/tests/surface_controls.rs)

## Input, focus and accessibility

- Route input through `ui.input_layer(&floor::PAGE)` and call `owner.handle_page(page, input)`. Decode `owner.take_action()` with the active view's generated action function. Pointer release, Enter and Space use the same key. Tab includes the surrounding toolbar. Enable `ui.set_directional_navigation(true)` for spatial arrow navigation.
- A button clipped by the surface, an enclosing scroll pane or the window responds only within the visible rectangle. Overlapping enabled buttons are hit in reverse paint order. A fully clipped region leaves focus and control visitation. Moving a pressed region cancels that pointer press.
- To use application-specific arrow behavior, prepare the rows and call `ui.focus_action(&planner::PAGE, planner::action, planner::Action::Inspect { key })`. Focusing leaves activation to the user. The planner uses this to jump between teams while retaining its domain cursor.
- `floor::visit_controls` exposes each visible button's key, clipped bounds, role, focus and enabled state. A literal accessible name is available as `label`. For bound text, read `label_field` and resolve it against your keyed row. The host provides the connection to platform accessibility APIs.
- Use `ui.paint_layers` to open a dialog over the surface. The dialog owns input and the covered base yields no controls to visitation. When it closes, RustyUI restores the keyed opener if available and otherwise uses the page's focus fallback. [Modal ownership and restoration](responsive-layers.md)

## Supported geometry

A projected control is a repeated leaf button directly inside a named responsive surface. The rectangle controls placement and size. Custom painters implement `Painter::with_clip` so glyphs and rounded corners retain their origin as the control scrolls past an edge. The SDL2 painter already implements it. CSS can set its fill, corner radius, text color, weight and size. Hit targets are axis-aligned rectangles. Negative origins can be partially visible. Zero or negative dimensions give an empty target. Geometry updates for unchanged keys reuse the mounted controls and their layout.

Run `cargo run --locked -p cue-library --example seat_map` for the seating dialog or `cargo run --locked -p cue-library --example project_planner` for task navigation. The native regression exercises both clipped and disabled controls, scrolling, focus, pointer input, reordering and modal restoration. [Native seat test](../examples/library/tests/surface_controls.rs) · [Native planner test](../examples/library/examples/project_planner/board_test.rs)
