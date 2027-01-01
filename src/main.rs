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
        .ipc("help", ipc)
        .run();
}

fn ipc(_arguments: &[String]) -> String {
    String::from(
        "紅葉sh:
        launcher <show|hide> (toggle if none)
        wallpaper <show|hide> (toggle if none)
        media (help if none)
        control (help if none)
        reload (reloads theme)
        settings (opens settings)
    ",
    )
}
