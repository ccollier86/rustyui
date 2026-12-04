//! Implement a generated row interface from fields of an application-owned Rust type.

/// Bind a stable `u64` key and borrowed text fields to a generated responsive row trait.
/// Use `=>` to map an authored name to a differently named or nested Rust field.
/// For computed labels or keys, implement the generated trait directly.
///
/// ```
/// use rustyui_canvas::bind_row;
/// trait TracksRow {
///     /// Stable identity used by the view.
///     fn id(&self) -> u64;
///     /// Label shown in this row.
///     fn title(&self) -> &str;
/// }
/// struct Metadata { name: String }
/// struct Track { database_id: u64, metadata: Metadata }
/// bind_row!(TracksRow for Track { key id => database_id; title => metadata.name });
/// let track = Track { database_id: 7, metadata: Metadata { name: "Still Air".into() } };
/// assert_eq!((track.id(), track.title()), (7, "Still Air"));
/// assert!(std::ptr::eq(track.title(), track.metadata.name.as_str()));
/// ```
///
/// The compiler checks the stable key type against the generated interface.
/// ```compile_fail
/// trait Row {
///     /// Stable identity used by the view.
///     fn id(&self) -> u64;
/// }
/// struct Album { id: String }
/// rustyui_canvas::bind_row!(Row for Album { key id; });
/// ```
#[macro_export]
macro_rules! bind_row {
    ($($view:ident)::+ for $model:ty { key $key:ident $(=> $($id:ident).+)?; $($label:ident $(: $ty:ty)? $(=> $($path:ident).+)?),* $(,)? $(; children $($member:ident : $assoc:ident = $child:ty $(=> $($childpath:ident).+)?),+ $(,)?)? }) => {
        impl $($view)::+ for $model {
            /// Read the application-owned stable key.
            fn $key(&self) -> u64 {
                $crate::bind_row!(@field self, $key $(=> $($id).+)?)
            }
            $(
                $crate::bind_row!(@method $label $(:$ty)? $(=> $($path).+)?);
            )*
            $($(type $assoc=$child;
                #[doc=concat!("Borrow the ordered child collection ",stringify!($member),".")]
                fn $member(&self)->&[Self::$assoc]{&$crate::bind_row!(@field self,$member $(=> $($childpath).+)?)}
            )+)?
        }
    };
    (@method $label:ident : $ty:ty $(=> $($path:ident).+)? ) => {
        #[doc=concat!("Read the model value for ",stringify!($label),".")]
        fn $label(&self)->$ty { $crate::bind_row!(@field self,$label $(=> $($path).+)?) }
    };
    (@method $label:ident $(=> $($path:ident).+)? ) => {
        #[doc=concat!("Borrow the model label for ",stringify!($label),".")]
        fn $label(&self)->&str {::core::convert::AsRef::<str>::as_ref(&$crate::bind_row!(@field self,$label $(=> $($path).+)?))}
    };
    (@field $owner:ident, $field:ident) => { $owner.$field };
    (@field $owner:ident, $field:ident => $($path:ident).+) => { $owner.$($path).+ };
}
