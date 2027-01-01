mod curtain;
mod logind;
mod password;

use std::thread;

use crate::{
    fonts,
    lockscreen::password::Typing,
    motion::{DEFAULT_SPATIAL, quick},
    services::{clock::Clock, wallpaper::Wallpaper},
    theme::{self, Theme},
    widgets::media,
};
use amane::{
    Center, Color, Column, Image, LayerWindow, Lock, Monitor, Rectangle, Service, Size::Parent,
    Stack, Text, Weight, children,
};

pub use curtain::Curtain;
pub use logind::Logind;

// the wallpaper is darkened this much, so white text reads on any picture
pub const DIM: u8 = 122;

const LOCK_ICON: &str = "󰌾";

pub fn view(monitor: &Monitor) -> LayerWindow {
    let theme = theme::current();

    let width = monitor.width as f32;
    let height = monitor.height as f32;

    let background = Rectangle::new()
        .width(Parent)
        .height(Parent)
        .fill(Image::cover(&Wallpaper::read().chosen.path));

    let dim = Rectangle::new()
        .width(Parent)
        .height(Parent)
        .fill(Color::rgba(0, 0, 0, DIM));

    // the compositor sizes lock screens to the monitor, so the window's own size is never used
    LayerWindow::new()
        .width(1.0)
        .height(1.0)
        .child(Stack::new(children![
            background,
            dim,
            clock(width, height, &theme),
            unlock(width, height, &theme),
            media(width, height, &theme)
        ]))
}

// the time, big, with the date under it
fn clock(width: f32, height: f32, theme: &Theme) -> Rectangle {
    let clock = Clock::read();

    let time_size = (width * 0.075).clamp(78.0, 112.0);

    let column = Column::new(children![
        Text::new(format!("{:02}:{:02}", clock.now.hour(), clock.now.minute()))
            .size(time_size)
            .font(fonts::BODY)
            .weight(Weight::SemiBold)
            .color(theme.text),
        Text::new(format!(
            "{} ({})",
            clock.format_jp_date(),
            Clock::format_jp_short_weekday(clock.now.weekday()),
        ))
        .size(16.0)
        .font(fonts::BODY)
        .color(theme.primary),
    ])
    .gap(2.0)
    .align(Center);

    let top = (height * 0.18).max(72.0);

    Rectangle::new()
        .width(width)
        .height(time_size * 1.4 + 24.0)
        .translate(0.0, top)
        .align_child(Center, Center)
        .child(column)
}

fn media(width: f32, height: f32, theme: &Theme) -> Rectangle {
    let bottom = height * 0.33;

    Rectangle::new()
        .width(width)
        .height(height)
        .translate(0.0, bottom)
        .align_child(Center, Center)
        .child(media::view(theme))
}

/*
 * the password block rises in once a key is pressed; until then only a
 * hint at the bottom says what to do
 */
fn unlock(width: f32, height: f32, theme: &Theme) -> Stack {
    let lock = Lock::read();

    let awake = Typing::read().typing || lock.checking() || lock.failed();

    let shown = quick::follow("lock:awake", if awake { 1.0 } else { 0.0 }, DEFAULT_SPATIAL);

    let block = Rectangle::new()
        .width(width)
        .height(password::HEIGHT)
        .translate(0.0, height * 0.52 + 10.0 * (1.0 - shown))
        .opacity(shown)
        .align_child(Center, Center)
        .child(password::view(&lock, theme));

    let hint = Text::new(format!("{LOCK_ICON}   Type your password to unlock"))
        .size(11.0)
        .font(fonts::BODY)
        .color(Color::rgba(0xff, 0xff, 0xff, 0xb8));

    let hint = Rectangle::new()
        .width(width)
        .height(20.0)
        .translate(0.0, height - 48.0)
        .opacity(1.0 - shown)
        .align_child(Center, Center)
        .child(hint);

    Stack::new(children![block, hint])
        .width(width)
        .height(height)
}

// locks the session, the same as `loginctl lock-session`
pub fn ipc(_arguments: &[String]) -> String {
    thread::spawn(logind::start);

    String::from("ok")
}
