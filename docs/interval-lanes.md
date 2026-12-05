<!-- Integrate proportional interval lanes in a compiled responsive view and choose application behavior. -->
# Interval lanes

Use `rustyui_canvas::lanes` to place records along an integer axis inside an authored view. An interval can be three working days, a span of audio samples, or half an hour of listings. Both examples below use the same public module through `rustyui_sdl2::canvas::lanes`.

| Run from this workspace | Axis and pinned labels | App behavior |
| --- | --- | --- |
| `cargo run --locked -p cue-library --example project_planner` | Working days and teams | Two-day ticks, a clickable deadline, and vertical moves to the nearest task’s start |
| `cargo run --locked -p cue-library --example programme_guide` | Milliseconds and channels | Half-hour ticks, a click-through clock, and vertical moves that retain the exact time |

## Give the layout a surface

```html
<surface id="work" alt="Team workload by day"
         style="flex:1;min-height:0;background-color:#222e2a"/>
```

Keep the records in Rust. Supply stable lane IDs and interval IDs unique within each lane. Positions share one integer unit and use half-open ranges. `Lanes::new` checks for duplicate keys, overlaps, unsorted intervals and empty intervals before accepting the model.

```rust
use rustyui_sdl2::canvas::lanes::*;

let work = Lanes::new(vec![Lane {
    id: 42,
    intervals: vec![Interval { id: 8, start: 2, end: 6 }],
}])?;
let mut state = State::new(0..20, 10)?; // twenty project days, ten in view
let mut frame = Frame::default();
```

## Project, paint and pick

In the host surface callback, pass its measured bounds and clip to the projection. Keep the state and frame between paints. `rect` uses logical window coordinates; clip text and artwork to that same rectangle.

```rust
let viewport = Viewport::from_slot(slot, Metrics {
    label_width: 112, ruler_height: 28, row_height: 44,
})?;
let deadline = Marker { id: 7, position: 6, width: 4, input: MarkerInput::Capture };
frame.project(&work, &state, viewport, Decorations {
    ticks: Some(Ticks::new(0, 2)?),
    markers: &[deadline],
});
for region in frame.regions() {
    paint_region(region)?; // Resolve labels and colours from your keyed app model.
}
```

The ruler stays fixed at the top. Labels scroll vertically with their lanes and stay pinned on the left. A zero ruler height or label width hides that strip. `Decorations::default()` draws cells without ticks or markers. Markers paint in slice order. The last visible capturing marker under a pointer wins. A pass-through marker leaves the underlying hit intact.

Use `frame.hit(x, y)` for pointer down and up. Compare `Hit::item()` to activate the same key. `Hit::Interval` also includes the axis coordinate under that pixel. Clear the frame when its surface disappears. Route modal input through the existing layer owner. For wheel or drag input, check `viewport.contains(x, y)` and call `state.pan_pixels(&work, viewport, dx, dy)`.

## Choose what arrows do

`state.focus(&work, viewport, Cursor { lane: 42, position: 3 })` restores a keyed selection. `state.navigate(&work, viewport, direction, policy)` returns `Moved` or `Boundary`. `FocusPolicy::default()` preserves the coordinate across lanes and centers focus in adjacent intervals. The planner chooses `FocusPolicy { across: Across::NearestInterval, anchor: Anchor::Start }`. A vertical move into an empty lane with that policy returns a boundary.

The app can open details, fetch more records, or leave the surface at a boundary. Rebuild the validated model when data changes. Extending the range with `set_window` preserves the scroll origin and focus coordinate. Use `set_start` for an absolute pan. If filtering removes the focused lane, the app can inspect the retained cursor and choose a fallback.

## Cost and limits

One shared projection supplies painting and input geometry. It starts at the visible lanes, binary-searches their interval lists, and skips intervals collapsed into one pixel. It processes the supplied markers once per projection and checks visible capturing markers in reverse order per hit. Supply only markers relevant to the view. The frame reuses its allocations; the module adds no dependencies or timers.

Rows have a uniform height. Intervals in one row must be ordered and non-overlapping. Independently overlapping tracks can occupy separate lanes. Subpixel intervals may have zero painted width while remaining keyboard-navigable. The app owns its records, paging and clock. Give interactive cells an authored keyed button to include them in Tab order, modal focus restoration and host control visitation. The planner uses this for tasks and its deadline. [Surface controls](surface-controls.md)

The planner test samples the native deadline pixel and selects it. The TV tests exercise a click-through clock and restricted playback. Both compile their own HTML shell. [Planner source](../examples/library/examples/project_planner.rs) · [TV integration](programme-guide.md) · [Projection tests](../crates/rustyui-canvas/tests/interval_lanes.rs)
