<!-- Document the supported CSS grammar and native interaction behavior for responsive button themes. -->
# Style responsive buttons

Use `:focus-visible` for the control that keyboard or remote input will activate. Use `aria-selected` for the choice your application has made. A user can move focus to a new row while the current choice keeps its styling. [File picker](../examples/library/views/file_picker.html)

```html
<button each="files as file" key="file.id" type="button" class="file"
        data-action="choose" aria-selected="{file.selected}" data-disabled="{file.locked}">
  <span>{file.name}</span>
</button>
```

```css
.file { border:2px solid transparent; color:#eeeeee }
.file[aria-selected="true"] { color:#90e6be; border-color:currentColor }
.file:focus-visible { outline:2px solid #ffcb45; outline-offset:2px }
.file:disabled { color:#808890; border-color:#586068 }
```

The example’s generated `Choose { key }` action identifies the file. Rust owns the selected and disabled flags. Disabled buttons keep their authored colors and are skipped during activation and keyboard traversal. A theme can live in a component’s scoped style or in the shared stylesheet.

| Declaration | Supported values | Where |
| --- | --- | --- |
| `background-color` | `#rrggbb`, `#rrggbbaa` | Base and state |
| `color` | Opaque `#rrggbb`, inherited by uncolored descendants and monochrome icons | Base and state |
| `border` | One whole-pixel width and `solid`, with optional color, or `none`, `0`, `0px` | Base only |
| `border-color` | `currentColor`, `transparent`, `#rrggbb`, `#rrggbbaa` | Base and state |
| `outline` | Same solid stroke syntax as `border`. An omitted color uses `currentColor`. | Base and state |
| `outline-offset` | A signed whole-pixel length or `0` | Base and state |

RustyUI accepts one class followed by `:hover`, `:active`, `:focus-visible`, `:disabled` or `[aria-selected="true"]`. When two matching state rules set the same property, the later rule wins. Inline declarations take precedence for the properties they set. A whole declaration value can reference a build-time theme token such as `outline:var(--keyboard-ring)`.

Set the border width once so text and children have consistent space. An outline adds paint around the border box and leaves layout, accessible bounds and hit testing alone. A positive offset leaves a gap. A negative offset draws inward. Rings follow the button’s uniform radius and are clipped by scrollports and host surfaces. The SDL painter uses logical-pixel rounded corners. [Desk light with an inset ring](../examples/library/views/desk_light.html) · [Audio patch panel with clipped port outlines](../examples/library/views/patch_panel.html)

The stroke grammar covers uniform solid strokes on responsive buttons. Per-side borders, dashed strokes, separate outline width/style/color declarations and compound state selectors are outside this subset. Fixed-coordinate views keep their existing background state syntax. Native hosts use the existing rectangle operations, with clip and alpha support where the authored style requires them.
