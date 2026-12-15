mod assets;
mod catalog;
mod i18n;
mod model;
mod selection;
mod settings;
mod store;
mod ui;
mod view;
mod winget;

use gpui_kit::{AppContext as _, WindowOptions, px};

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            let bounds = gpui_kit::Bounds::centered(None, gpui_kit::size(px(1000.), px(720.)), cx);
            let options = WindowOptions {
                window_bounds: Some(gpui_kit::WindowBounds::Windowed(bounds)),
                ..Default::default()
            };
            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| store::Store::new(window, cx))
            })
            .detach();
            cx.activate(true);
        });
}
