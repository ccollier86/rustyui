//! Reusable HTML components for native applications. Consumers import this kit in build.rs.
/// Public component tags discovered under components/ in this package.
pub static COMPONENTS: &[rustyui_build::ComponentSource] = rustyui_build::component_library!();
