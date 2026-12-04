<!-- Show how to build a searchable native catalog from reusable, model-driven HTML components. -->
# Search, shelves, and playback controls

Open Discover and press Tab to focus the search field. Type **South**, press Enter, then Tab to the seek bar and press the right arrow. Both shelves show the updated watch progress for Southbound. Clear the search to bring the other titles back. Use a horizontal trackpad gesture or arrow-key focus to move through a shelf.

```sh
cargo run --locked -p cue-library --example discover
cargo rustyui preview discover -p cue-library --open
cargo rustyui source discover -p cue-library
```

The first command opens the native application. The second opens an HTML design preview populated by the page’s sibling JSON fixture. Filtering and playback state live in the Rust application. The third command locates the Rust that Cargo generated. [Page](../examples/library/views/discover.html) · [Preview data](../examples/library/views/discover.preview.json) · [Working Rust model](../examples/library/examples/discover/model.rs)

## Describe the rows once

The page repeats a shelf component for each application record. The component receives its own title and child collection.

```html
<media-shelf each="shelves as shelf" key="shelf.id"
            heading="{shelf.title}" entries="{shelf.cards}"/>
```

Inside the shelf, repeat a card from the borrowed collection. A bounded flex row with `overflow-x:auto` can scroll horizontally inside a vertical page. Give each card a width and `flex-shrink:0` to keep that width as the window narrows. [Shelf component](../examples/library/views/components/media-shelf.html) · [Card component](../examples/library/views/components/media-choice.html)

```html
<media-choice each="entries as card" key="card.id"
             title="{card.title}" locked="{card.locked}"
             chosen="{card.selected}" progress="{card.progress}" action="open"/>
```

Bind the generated interfaces to your own types, or use the generated `ShelvesItem` and `ShelvesCardsItem` structs directly. The `children` clause supplies the generated associated type and borrows a slice of records. Each key is a `u64` unique among its siblings.

```rust
bind_row!(view::ShelvesCardsRow for Card {
    key id; title, locked: bool, selected: bool, progress: f32
});
bind_row!(view::ShelvesRow for Shelf {
    key id; title; children cards: ShelvesCards = Card
});
```

A click yields `Action::Open { key }`. When a title appears on multiple shelves, `event.row_path()` gives the outer shelf ID followed by the card ID. Use `focus_row_action(&view::PAGE, view::action, action, &[shelf_id, card_id])` to focus a specific occurrence. Focus, scroll position and component-local flags follow their owning records when shelves move. A duplicate key in one sibling list returns an error and preserves the previous layout.

## Bind appearance and interaction

| Markup | Rust value and behavior |
| --- | --- |
| `data-if="{empty}"` | A `bool` includes the box in layout and input when true. |
| `data-disabled="{locked}"` | A `bool` suppresses pointer and keyboard activation. Style the disabled control with `.card:disabled`. |
| `aria-selected="{chosen}"` | A `bool` exposes application selection to the host. Style it with `.card[aria-selected="true"]`. Arrow-key focus can move independently. |
| `data-fill="{progress}"` | An `f32` paints a fraction of an empty element’s authored background. The value is clamped to 0–1. Its layout box retains its full width. |

These bindings work in reusable components and on the page. The compiler diagnoses a field used with incompatible types. A preview JSON file uses ordinary booleans, numbers, strings and nested arrays.

## Handle input in Rust

```html
<ui-search value="{query}" submit="submit" aria-label="Search catalog"/>
<input type="range" min="0" max="120" step="5" value="0"
       aria-label="Seek" data-value="{position}"/>
```

Pass `Some(query.as_str())` and `Some(position)` in the generated props. The view proposes typed edits through `event.edit(view::edit)`. The app can accept, transform or reject a value on its next paint. For a percentage slider, the shared kit also provides `<ui-seek value="{position}"/>`.

```rust
match event.edit(view::edit) {
    Some(view::Change::Query(value)) => catalog.filter_by(value),
    Some(view::Change::Position(value)) => player.seek(value),
    None => { /* Handle actions such as Submit or Open here. */ }
}
```

SDL supplies text commits, IME preedit, clipboard shortcuts, pointer selection and grapheme-aware keyboard editing. Preedit stays local until committed. The host sleeps between input events. Embedded painters implement `Painter::text_positions` and `Painter::with_clip` to render a focused editor. The seek control uses its current layout bounds after resize or scroll.

Editable fields currently belong to the page model. Horizontal shelves mount their child records. Use the existing root-level, fixed-height virtual list for very large collections. The tests cover software-rendered native windows on Linux and Apple Silicon and a sampled HTML preview in Chromium. [Native integration tests](../examples/library/tests/discover.rs) · [SDL event-loop test](../examples/library/examples/discover/input_test.rs) · [Chromium preview check](../scripts/check-discover-preview.mjs)
