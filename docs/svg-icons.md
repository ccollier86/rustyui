<!-- Describe how to ship static SVG artwork in responsive RustyUI components. -->
# SVG icons in native controls

Put an SVG file beside a view or kit component and reference it with `<icon>`. The Cargo build reads the artwork. The SDL app draws it using its existing renderer, and the generated HTML preview contains the original vector shapes.

```html
<button type="button" data-action="search" aria-label="Search documents"
        style="display:flex;width:44px;height:44px;align-items:center;justify-content:center;color:#ffda82">
  <icon src="icons/search.svg" style="width:24px;height:24px" data-scales="1 2"/>
</button>
```

Use `fill="currentColor"` or `stroke="currentColor"` in the asset to inherit the view’s text color. Fixed SVG colors can coexist with themed paint in one icon. Bind an action and give an icon-only button an accessible name on the button. Keyboard focus and pointer activation belong to that button, including its transparent interior. [Search toolbar](../examples/library/views/search_toolbar.html) · [Compass with mixed paint](../examples/library/views/field_compass.html)

## Files, sizes and density

- `src` is a literal local path relative to the HTML file that declares the icon. Reusable kits can ship their SVGs alongside their component files. Cargo tracks changes to each referenced SVG. Inline `<svg>` uses the same artwork rules.
- Supply a `viewBox` and set both design dimensions in whole CSS pixels through a class, inline style, or the SVG root’s `width` and `height`. The native layout uses those logical dimensions. The default fit centers the viewBox and preserves its aspect ratio. Use `preserveAspectRatio="none"` to stretch it.
- `data-scales` lists integer sample densities from 1 through 4. The default is `1 2`. A 24 px square at those densities gets 24×24 and 48×48 samples. Each sample is limited to 512 physical pixels per edge. SDL picks the smallest prepared size that covers the destination at the current renderer scale. Above the largest size it scales the last texture.
- Scrolling clips raster pixels to the visible pane. A button also clips oversized raster artwork to its rectangular bounds. Rounded backgrounds do not apply a rounded mask to children.

## Artwork

| Supported | Details |
| --- | --- |
| Geometry | SVG paths, groups, rectangles, circles, ellipses, lines, polygons and polylines. Unitless shape coordinates use viewBox units. Offset viewBox origins and nested transform lists are supported. |
| Paint | Static colors, `currentColor`, `none`, fill rules, stroke widths, caps, joins and miter limits. Group opacity and separate fill and stroke opacity are baked into alpha. |
| Boundaries | Use presentation attributes for the artwork. Text, filters, gradients, masks, external resources, stylesheets inside the asset and animation are outside this subset. Give the enclosing HTML its layout and CSS classes. |

## Shipping cost

Single-color artwork stores one byte of coverage per texel. Fixed or mixed-color artwork stores four straight RGBA bytes per texel. For a 24×24 icon at 1× and 2×, that is 2,880 bytes for a mask or 11,520 bytes for RGBA before metadata and executable packaging. The compiler interns matching artwork within a view. Repeated rows reference the same samples.

A button’s state foreground tints monochrome masks on each draw. An icon mixing fixed paint and `currentColor` gets a build-time RGBA variant per distinct inherited foreground. Fixed parts keep their authored colors. Rows with the same variants share the samples. [Themed map controls](../examples/library/views/map_tools.html)

The SDL host creates a texture on first use at each density and reuses it across frames and row instances. Its upload expands a mask to RGBA once, and subsequent draws apply the tint on the texture. The existing inline integer-rectangle icon format still emits rectangle fills. The SVG parser and rasterizer are build dependencies. Custom hosts using raster icons implement `Painter::raster_icon` and preserve the active clip.

The native regressions check transparent pixels, transformed fills, strokes, 1× and 2× rendering, and keyed activation at a scroll boundary. The Chromium check compares icon crops against the SDL framebuffer and reports channel error. [Native tests](../examples/library/tests/compiled_icons.rs) · [Browser comparison](../scripts/check-svg-preview.mjs)
