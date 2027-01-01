mod bar;

mod fonts;
mod lockscreen;
mod motion;
mod overlay;
mod paths;
mod services;
mod settings;
mod theme;
mod tray;
mod widgets;

use amane::{
    App, Color, Full, Image, LayerWindow, Monitor, Rectangle, Service, Size::Parent, Stack,
    children,
};

use lockscreen::Logind;

use crate::{lockscreen::Curtain, services::wallpaper::Wallpaper};

fn main() {
    // listens for logind asking to lock, like `loginctl lock-session` from the power menu
    drop(Logind::read());

    App::new()
        .font(fonts::BODY)
        .window_per_monitor(curtain_cover)
        .window_per_monitor(bar::view)
        .window_per_monitor(overlay::view)
        .lock(lockscreen::view)
        .ipc("launcher", overlay::launcher::ipc)
        .ipc("wallpaper", overlay::wallpaper_picker::ipc)
        .ipc("media", overlay::control_center::media::ipc)
        .ipc("control", overlay::control_center::ipc)
        .ipc("reload", theme::reload)
        .ipc("settings", settings::ipc)
        .ipc("lock", lockscreen::ipc)
        .ipc("help", ipc)
        .run();
}

fn curtain_cover(monitor: &Monitor) -> LayerWindow {
    let wallpaper = Wallpaper::read();

    let curtain = Curtain::read();

    let backdrop = Rectangle::new()
        .width(Parent)
        .height(Parent)
        .fill(Image::cover(&wallpaper.chosen.path))
        .opacity(curtain.dark.value());

    let dim = Rectangle::new()
        .width(Parent)
        .height(Parent)
        .fill(Color::rgba(0, 0, 0, lockscreen::DIM))
        .opacity(curtain.dark.value());

    LayerWindow::new()
        .width(Full)
        .height(Full)
        .layer(amane::Layer::Overlay)
        .space(amane::Zone::Ignore)
        .namespace("kouyoush_curtain_cover")
        .click_through()
        .child(
            Stack::new(children![backdrop, dim])
                .width(Parent)
                .height(Parent),
        )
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
        lock
    ",
    )
}
