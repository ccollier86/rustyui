//! Open a searchable native catalog whose shelves, selection and controls are authored as components.
rustyui_sdl2::views!();
use views::discover as view;
#[cfg(test)]
#[path = "discover/input_test.rs"]
mod input_test;
#[path = "discover/model.rs"]
mod model;
/// Run the model through the same native event loop as routed RustyUI apps.
fn main() -> Result<(), String> {
    rustyui_sdl2::run_app(
        model::Catalog::new(),
        |_| &view::PAGE,
        |_| None,
        model::Catalog::update,
        |model, state, p| {
            state.set_directional_navigation(true);
            view::paint_with_props(p, state, &model.props())
        },
    )
}
