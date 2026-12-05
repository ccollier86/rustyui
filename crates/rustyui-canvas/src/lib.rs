//! Native paint operations for fixed-size screens. Hosts provide their own drawing surface.
#![deny(missing_docs)]
mod accessibility;
mod collection;
pub use accessibility::{AccessibleControl, ControlRole};
mod controls;
mod icon;
mod stroke;
pub use icon::paint_icon;
pub use stroke::paint_stroke;
mod icon_raster;
pub use icon_raster::{IconPixels, IconRaster};
mod edits;
mod entry_line;
mod text_entry;
mod text_width;
pub use text_entry::TextCommand;
pub use text_width::TextWidth;
mod media;
mod model;
pub mod rounded;
pub use edits::Edit;
pub use media::{MediaKind, MediaPainter, MediaSlot, ObjectFit};
mod surface_regions;
#[doc(hidden)]
pub use surface_regions::RegionReader;
mod geometry;
/// Proportional, keyed intervals in scrolling lanes with pinned headers.
pub mod lanes;
pub use geometry::PageGeometry;
mod input;
mod layer_view;
pub use layer_view::LayerView;
mod interaction;
#[cfg(feature = "responsive")]
pub mod layout;
mod navigation;
mod page;
pub use navigation::{Destination, History, Screen};
mod range;
mod row_binding;
mod row_state;
mod row_version;
pub use row_version::RowVersion;
mod windowed;
pub use collection::{Activation, CollectionReflow, CollectionTemplate, InstanceNode, RowKeys};
pub use controls::{Button, Controls, Popover};
pub use input::Input;
#[cfg(feature = "responsive")]
#[doc(hidden)]
pub use interaction::TextLeaf;
pub use interaction::{Interaction, NavigationKey};
pub use page::{Behavior, Command, Page, Tab};
pub use range::Range;
pub use row_state::{Flag, RowRules};

/// Macro support for consumers that rename or indirectly import the canvas crate.
#[doc(hidden)]
pub extern crate self as __runtime;

/// Import all native views compiled by rustyui_build::Views, using their directory hierarchy.
#[macro_export]
macro_rules! views {
    () => {
        #[allow(dead_code)]
        /// Native page modules generated from the application views directory.
        pub mod views {
            use $crate::__runtime as __rustyui_canvas;
            include!(concat!(env!("OUT_DIR"), "/rustyui/views.rs"));
        }
    };
}

/// Logical text families understood by the fixed-screen compiler.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Face {
    /// Regular proportional text.
    Sans,
    /// Bold proportional text.
    Bold,
    /// Regular fixed-width text.
    Mono,
    /// Bold fixed-width text.
    MonoBold,
}

/// Draw in logical pixels with opaque 0xRRGGBB colors. The caller owns presentation.
pub trait Painter {
    /// Draw a build-prepared icon in a logical box, using its ordered densities and the current clip.
    /// A supplied viewBox aspect ratio requests a centered fit. None stretches to the box. Ink tints alpha masks.
    fn raster_icon(
        &mut self,
        _bounds: [i32; 4],
        _variants: &'static [IconRaster],
        _aspect: Option<f64>,
        _ink: u32,
    ) -> Result<(), String> {
        Err("this painter does not implement compiled raster icons".into())
    }
    /// Draw within a logical rectangle intersected with the host clip and restore the previous clip on return.
    /// A custom painter needs this operation for pages with nested scroll containers.
    fn with_clip(
        &mut self,
        _rect: [i32; 4],
        _draw: impl FnOnce(&mut Self) -> Result<(), String>,
    ) -> Result<(), String>
    where
        Self: Sized,
    {
        Err("nested scrolling requires rectangular clipping in the host painter".into())
    }
    /// Fill a uniform rounded rectangle using an RGBA background in CSS byte order.
    fn panel(&mut self, _bounds: [i32; 4], _radius: u16, _rgba: u32) -> Result<(), String> {
        Err("this painter does not implement rounded or translucent backgrounds".into())
    }
    /// Present an image or video. Without a host presenter the authored background stays visible.
    fn media(&mut self, _slot: MediaSlot<'_>) -> Result<(), String> {
        Ok(())
    }
    /// Wrap a paragraph to its native width, clipping at the box and ellipsizing the last permitted line.
    fn paragraph(
        &mut self,
        _bounds: [i32; 4],
        _lines: u16,
        _face: Face,
        _size: u16,
        _rgb: u32,
        _label: &str,
    ) -> Result<(), String> {
        Err("this painter does not implement wrapped paragraphs".into())
    }
    /// Measure native text under the supplied inline constraint. A wrapped line limit is optional.
    /// Return the used content width and height in logical pixels, respecting the supplied line limit.
    fn measure_text(
        &mut self,
        _face: Face,
        _size: u16,
        _text: &str,
        _width: TextWidth,
        _lines: Option<u16>,
    ) -> Result<[f32; 2], String> {
        Err("content-sized text requires native font measurement".into())
    }
    /// Append (UTF-8 byte end, pixel advance) for each grapheme in a single editable line.
    fn text_positions(
        &mut self,
        _face: Face,
        _size: u16,
        _text: &str,
        _out: &mut Vec<(usize, i32)>,
    ) -> Result<(), String> {
        Err("editable text requires native font measurement".into())
    }
    /// Fit a single line inside (x, y, width), using an ellipsis when it overflows.
    fn ellipsized(
        &mut self,
        _bounds: (i32, i32, u32),
        _face: Face,
        _size: u16,
        _rgb: u32,
        _label: &str,
    ) -> Result<(), String> {
        Err("this painter does not implement single-line ellipsis".into())
    }
    /// Dim the page before drawing a modal. The host blends black at 50% opacity.
    fn backdrop(&mut self, _size: (u32, u32)) -> Result<(), String> {
        Err("this painter does not implement a modal backdrop".into())
    }
    /// Fill a rectangle at its top-left origin, preserving call order.
    fn rect(&mut self, x: i32, y: i32, width: u32, height: u32, rgb: u32) -> Result<(), String>;
    /// Draw a borrowed label from the top of its one-em line box.
    fn text(
        &mut self,
        x: i32,
        y: i32,
        face: Face,
        size: u16,
        rgb: u32,
        label: &str,
    ) -> Result<(), String>;
}

/// Compiled reader of model-owned (hidden, disabled) values at a mounted node.
pub type ModelConditions<'a> = dyn Fn(&InstanceNode) -> (bool, bool) + 'a;

/// Optional parent group and exclusive child endpoints in parent-row order.
pub type ChildRange<'a> = Option<(usize, &'a [usize])>;
