mod art;
mod bar;
mod clock;
mod compositor;
mod fonts;
mod media_extended;
mod overlay;
mod paths;
mod theme;
mod tray;
mod wallpaper;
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
        .run();
}
