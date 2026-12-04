//! Generate a direct field projection for an application-owned Rust model.
/// Map every writable field of a generated fixed-layout page to fields of an application model.
/// For example, `bind_model!(settings for Session { volume => transport.volume, drawer_open });`.
#[macro_export]
macro_rules! bind_model {
    ($page:ident for $model:ty { $($field:ident $(=> $($path:ident).+)?),+ $(,)? }) => {
        impl $page::Model for $model {
            /// Borrow the current bindings for a draw. Other page props retain their authored defaults.
            fn bound_props(&self) -> $page::BoundProps<'_> {
                #[allow(clippy::needless_update)]
                $page::Props { $($field: Some($crate::bind_model!(@field self, $field $(=> $($path).+)?))),+, ..Default::default() }
            }
            /// Borrow only editable model fields while applying one typed input event.
            fn edit_targets(&mut self) -> $page::EditTargets<'_> {
                $page::EditTargets { $($field: &mut $crate::bind_model!(@field self, $field $(=> $($path).+)?)),+ }
            }
        }
    };
    (@field $owner:ident, $field:ident) => { $owner.$field };
    (@field $owner:ident, $field:ident => $($path:ident).+) => { $owner.$($path).+ };
}
