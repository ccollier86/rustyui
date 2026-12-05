<!-- Integrate a controlled, single-line RustyUI editor with an application-owned SDL event loop. -->
# Edit a field from your own SDL loop

Paint the current model once to establish focus and text geometry. After each paint or window focus change, call `sync_editor_session(&video, &base::PAGE, &mut ui, window_focused)`. This starts or stops SDL text input for the editor that owns keyboard focus. A modal can own that editor while the underlying surface keeps drawing.

Offer each keyboard or text event to the editor first. A consumed event may move the caret, change the selection or update IME preedit without proposing a model change. Repaint before processing the next event. Accept a proposed edit by storing its value in Rust. To reject it, supply the previous value on that repaint.

```rust
if window_focused && rustyui_sdl2::handle_editor_event(
    &event, &base::PAGE, &mut ui, &video, |edit| {
        if let Some(search::Change::Query(value)) = search::edit(edit) {
            model.query = value;
        }
    },
)? {
    redraw = true;
} else if let Some(input) = rustyui_sdl2::translate(&event) {
    let (page, owner) = ui.input_layer(&base::PAGE);
    redraw |= owner.handle_page(page, input);
}
```

Here `search` is the currently displayed form. If multiple views contain editors, decode edits using the owning view's generated `edit` function. Send ordinary clicks, keyboard navigation and actions through that same layer. Route an unconsumed Escape to your normal Back/dismiss handler and repaint the new layer before dispatching another event.

Left/Right, Home/End and Shift move or extend the selection. Backspace/Delete operate on graphemes. Ctrl or Command supports A, C, X and V. SDL preedit is visible while Rust retains the committed value. Escape cancels an active composition; a subsequent Escape reaches the host. The native single-line editor currently places the preedit caret at the end of the composition. Candidate-window placement and composition segment styling are host/IME capabilities outside this adapter.

The adapter uses the caller's video subsystem and active interaction state. It adds no event loop, timers or dependencies. [Authored search form](../examples/library/views/find_place.html) · [Retained-host SDL test](../examples/library/tests/editor_adapter.rs)
