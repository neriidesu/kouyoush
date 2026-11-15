mod audio;
mod center;
mod commons;
mod left;
mod media;
mod network;
mod right;
mod window;
mod workspaces;
use amane::{
    Full, LayerWindow, Monitor, Padding, Rectangle, Row, Size::Parent, Stack, Vertical::Top, Zone,
    children,
};
// TODO Add system tray
use crate::theme;

pub fn reserved() -> f32 {
    30.0
}

pub fn view(monitor: &Monitor) -> LayerWindow {
    let theme = theme::current();
    let height: f32 = reserved();
    let padding = 12.0;

    let third = (monitor.width as f32 - (padding * 2.0)) / 3.0;

    let sections = Row::new(children![
        left::view(monitor, &theme, third),
        center::view(&theme, third, monitor),
        right::view(&theme, third)
    ]);

    let content = Rectangle::new()
        .width(Parent)
        .height(height)
        .padding(Padding {
            right: padding,
            left: padding,
            top: 0.0,
            bottom: 0.0,
        })
        .child(sections);

    let background = Rectangle::new()
        .width(Parent)
        .height(Parent)
        .fill(theme.background)
        .clip();

    let bar = Stack::new(children![background, content])
        .width(Parent)
        .height(height);

    LayerWindow::new()
        .width(Full)
        .height(height)
        .anchor_vertical(Top)
        .layer(amane::Layer::Top)
        .space(Zone::Reserve)
        .namespace("kouyouSH-bar")
        .child(bar)
}
