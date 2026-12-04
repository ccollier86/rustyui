<!-- Exact supported language and native mapping of the poster prototype. -->
# Prototype authoring contract

Each component consists of one well-formed HTML fragment and a same-stem UTF-8 CSS file. The first output target is egui. Styles describe native controls in logical points. Widget defaults and text metrics come from the host theme. This release makes no claim of browser pixel parity.

## Elements and bindings

| Element | Content and bindings | CSS declarations |
| --- | --- | --- |
| `article` | One root with an ordered vertical column of direct children | `width` sets requested content width, `padding` sets all four inner margins, `gap` sets vertical item spacing, `background-color`, `border-radius` |
| `img` | Self-closing. `src="{cover}"` borrows a host texture ID. Required `alt` accepts literal text or a text binding. | Required `width` and `height` specify image size, optional `border-radius` |
| `p` | One literal text node or one whole-text `{title}` binding | `font-size`, `color` |
| `progress` | `value="{progress}" max="100"`. A `u8` value saturates at 100. | `width`, `height` as native widget requests, `accent-color` |
| `button` | Text as for `p`. Required `data-on-click="resume"` emits `Event::Resume` on native activation. | `font-size`, `color`, `background-color` |

Any child may have `data-if="flag"`. A false value skips construction and drawing. Every element may have a literal space-separated `class` attribute. Required props are inferred from uses and exposed as named fields of `Props`. Text borrows `&str`, image sources are `egui::TextureId`, percentages are `u8` and conditions are `bool`. Reusing one name with different types is an error. A prop-free component uses an empty `Props {}`. An action-free component returns `None`.

Prop and event names use lowercase ASCII words separated by underscores. `self`, `super` and `crate` are reserved. Words in event names become UpperCamelCase. Escape HTML entities in the usual XML-compatible form. Quoted attributes, explicit closing tags and a self-closing `img` are required. Insignificant whitespace and source comments are allowed. Literal text is trimmed at its ends and must fit on one source line. Rich text and mixed interpolation are later features.

## CSS

A stylesheet consists of `.class { property: value; ... }` rules and comments. Duplicate declarations use the last value. When two classes set the same property, the later rule in the file wins regardless of the order of names in markup. A class must be defined in the sibling CSS. All colors use six-digit hex. Lengths use unsigned integer `px` or bare zero. The permitted maxima are 4,096 for width, height and gap, 127 for uniform padding, 255 for corner radius and 512 for font size. Font size must be positive. These bounds are deliberate proof limits.

Native layout treats width as a request subject to the host and its content. Labels use the host's available width, font and shaping. Progress height can be clamped by the native widget. Native focus and button interaction use the host theme. A requested rounded card background does not imply descendant clipping.

An unknown element, attribute, selector, class, property or incompatible property/element pair is a build error. The same applies to scripts, nested child markup, inline style attributes, custom properties, pseudo-classes, at-rules and Tailwind syntax. Future features and their admission criteria are in the [product specification](specification.md).

## Generated source

`rustyui_build::translate` is a pure front-end entry point for editors and tests. `rustyui_build::compile` reads the files, registers Cargo inputs and writes Rust source. Its output contains a documented `Props`, an `Event` enum and a `show` function. Events are returned for the current pass, with at most one action per call. With multiple simultaneously activated buttons the last in document order wins. When mounting multiple instances, the host should use stable native ID scopes, especially for a reordered shelf.

The compiler uses roxmltree's source byte ranges for HTML attributes and reports user-facing positions from the original source. The egui widgets consume already-typed arguments in the resulting app. [roxmltree attribute positions](https://docs.rs/roxmltree/0.20.0/roxmltree/struct.Attribute.html)
