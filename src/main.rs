mod bar;

mod fonts;
mod motion;
mod overlay;
mod paths;
mod services;
mod settings;
mod theme;
mod tray;
mod widgets;

use amane::App;

fn main() {
    App::new()
        .font(fonts::BODY)
        .window_per_monitor(bar::view)
        .window_per_monitor(overlay::view)
        .ipc("launcher", overlay::launcher::ipc)
        .ipc("wallpaper", overlay::wallpaper_picker::ipc)
        .ipc("media", overlay::control_center::media::ipc)
        .ipc("control", overlay::control_center::ipc)
        .ipc("reload", theme::reload)
        .ipc("settings", settings::ipc)
        .run();
}
