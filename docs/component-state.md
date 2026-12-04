<!-- Connect native controls to an existing Rust model and give reusable components private UI state. -->
# State in a RustyUI component

Signal Desk has one volume value. The audio code reads it to set the preview gain, and the slider reads and writes that same field. The two help panels alongside the slider each own an independent expanded flag. The application never has to name those flags.

Run `cargo run --locked -p monitor`, open **Settings → Playback controls**, and try the slider and the two help buttons. Close the drawer with Escape and reopen it. Its help panels remember which ones you opened. Returning to the monitor unmounts the settings page. [Settings HTML](../examples/monitor/views/settings.html) · [Rust model integration](../examples/monitor/src/settings.rs)

## Bind shared values once

In a fixed-layout page, a kit component’s optional `open` prop binds a dialog, drawer or popover to a Rust boolean. A slider's `value` binds an `i32`. One name connects the prop in both directions. A button can keep using the regular HTML dialog command.

```html
<ui-button dialog="preferences" command="show-modal">Playback controls</ui-button>
<ui-drawer id="preferences" heading="Playback controls" place="right" open="{playback_open}">
  <ui-slider value="{volume}" aria-label="Preview volume"
             style="left:24rem;top:104rem"/>
  <ui-button dialog="preferences" command="close" style="left:24rem;top:180rem">Done</ui-button>
</ui-drawer>
```

Import the page module, then connect its writable props to fields on your model. The right side can traverse nested structs. The macro generates ordinary Rust field reads and mutable borrows. Rust checks every field name and type and flags a missing writable binding during compilation.

```rust
use crate::views::settings;
use settings::Model;

rustyui_sdl2::bind_model!(settings for Session {
    playback_open,
    volume => transport.volume,
});
```

Use the resulting projection in your draw and update callbacks. A page can mix bound controls with borrowed labels and other read-only props.

```rust
// In the draw callback
let label = format!("{}%", session.transport.volume);
let props = settings::Props {
    volume_label: Some(&label),
    ..session.bound_props()
};
settings::paint_with_props(painter, interaction, &props)?;
```

```rust
// In the active page's update callback
if let Some(change) = event.edit(settings::edit) {
    return session.apply_change(change);
}
```

A user edit yields a typed value such as `settings::Change::Volume(74)` or `settings::Change::PlaybackOpen(false)`. The adapter returns `true` only when it writes a different value. To apply a service call or validate an edit, match the variant in your update callback. You can accept it with `apply_change`, pass a different allowed value, or keep the current model value. The next paint reads your decision. The SDL host also repaints for transient control changes.

To open the drawer from a hardware button or completed background request, set `session.playback_open = true` on the window thread and request a redraw. Setting the volume from Rust moves the slider on that paint. The next arrow-key increment starts at the displayed value. Synchronizing from the model emits no user edit.

## Start with a form that owns its values

For a preferences dialog or draft editor that owns its values, the compiler generates a plain Rust struct. Supply the initial values and use the same draw and edit calls. Commit the struct to your database on Save, or drop it on Cancel.

```rust
use settings::Model;
let mut draft = settings::FormState { playback_open: false, volume: 50 };
draft.apply_change(settings::Change::Volume(74));
assert_eq!(draft.volume, 74);
```

Use the field adapter above when those values already have an owner. Both approaches produce the same typed `Change` events.

## Give a reusable component private state

Declare boolean flags on a fixed-layout component's template. Each name has an explicit initial value. Use the flag with `data-if` to show content, `data-disabled` to disable a control, or `data-toggle` on a native button to flip it. The kit’s `ui-button` exposes `toggle` as a prop. You can forward the same flag through another component's boolean prop.

```html
<template props="label:text" state="expanded=false">
  <div style="width:180rem;height:110rem">
    <ui-button label="{label}" toggle="{expanded}"/>
    <div data-if="{expanded}" style="top:54rem"><slot/></div>
  </div>
</template>
```

The standard kit ships this pattern as `<ui-disclosure>`. Use it twice on the same page to get two independent controls. A local toggle repaints its page automatically. The state lives in that page's `Interaction`, survives repaint and overlay hide/show, and resets when the host mounts a fresh page instance. Store values in your application model when they need to persist across navigation. The browser preview also supports local toggles. [Kit template](../crates/rustyui-kit/components/ui-disclosure.html) · [Native lifecycle tests](../examples/monitor/tests/state_bindings.rs)

## Host and support details

- **Optional bindings.** Omit `open` to let native commands manage a panel. If you construct props directly, `None` leaves it uncontrolled and `Some(false)` explicitly closes it. The host displays one overlay at a time. Supplying `true` for multiple panels returns a paint error with an explanation.
- **Custom event loops.** After `handle_page`, drain `take_open_edits()` and map each proposal through the generated `settings::edit`. A panel switch reports the close before the open. Map `take_change()` through `settings::change(index, value)` for sliders. Apply the edits to the current model and repaint before the next input. Routing away discards the previous page's pending input. [SDL event loop](../crates/rustyui-sdl2/src/app.rs)
- **Existing apps.** The explicit `Props`, numeric `change`, and typed button actions remain available. Exhaustive matches on SDL's `AppEvent` should handle the new `Overlay` variant. Custom hosts matching `Command` should handle `Toggle` or forward input to `Interaction`.
- **Current coverage.** Two-way bindings cover whole-number sliders and overlay visibility on fixed-layout pages. Template-local flags are boolean. Responsive pages and keyed rows can own private flags, including flags retained through sorting, filtering and navigation. [Responsive state and lifetimes](track-browser.md#bound-the-layout-work)

## Measured executable cost

On an Apple M3 Pro, two offline, stripped Cargo release builds used the same source path, target directory, lockfile and toolchain. The baseline was commit `a0bd058`. The second build was the fixed-layout bindings commit `f10964a`, which added the two help panels. The ordinary Cargo dependency graphs matched.

| Executable | Before | With this change |
| --- | ---: | ---: |
| Signal Desk, using the new state features | 643,312 bytes | 643,504 bytes |
| Cue Queue, using its existing responsive model | 891,328 bytes | 891,328 bytes |

These are on-disk executable sizes for this build, including linker padding. SDL2 is dynamically linked and fonts come from the system. The comparison measures the complete changes to the demos. Resident memory, power and startup latency require separate measurements. The generated field adapter adds no subscriptions or periodic timer. Each mounted page keeps its own flags, and the sparse flag list allocates on its first toggle.
