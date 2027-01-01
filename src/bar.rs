mod audio;
mod media;
mod network;
mod state;
mod tray;
mod weather;
mod window;
mod workspaces;

use amane::Text;
use amane::{
    Center, End, Full, LayerWindow, Media, Monitor, Padding, Rectangle, Row, Service, Size::Parent,
    Stack, Start, Vertical::Top, Widget, Zone, children,
};

use crate::bar::state::Bar;
use crate::lockscreen::Curtain;
use crate::{services::clock::Clock, theme::Theme};

use crate::{fonts, theme};

pub fn reserved() -> f32 {
    30.0
}

pub fn view(monitor: &Monitor) -> LayerWindow {
    let bar = Bar::read();

    let theme = theme::current();
    let height: f32 = reserved();
    let padding = 12.0;

    let third = (monitor.width as f32 - (padding * 2.0)) / 3.0;

    let sections = Row::new(children![
        left(&bar, monitor, &theme, third),
        center(monitor, &theme, third),
        right(&theme, third)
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

    let bar = Rectangle::new()
        .width(Parent)
        .height(height)
        .child(
            Stack::new(children![background, content])
                .width(Parent)
                .height(Parent),
        )
        .opacity(Curtain::read().items.value());

    LayerWindow::new()
        .width(Full)
        .height(height)
        .align_vertical(Top)
        .layer(amane::Layer::Top)
        .space(Zone::Reserve)
        .namespace("kouyouSH-bar")
        .child(bar)
}

fn left(bar: &Bar, monitor: &Monitor, theme: &Theme, width: f32) -> Row {
    let mut items: Vec<Box<dyn Widget>> = Vec::new();

    items.push(Box::new(separator(theme, -1)));
    items.push(Box::new(workspaces::view(monitor, theme)));
    items.push(Box::new(separator(theme, 0)));
    items.push(Box::new(tray::view(theme, &monitor.name)));

    if Media::read().active() != None {
        items.push(Box::new(separator(theme, 0)));
        items.push(Box::new(media::view(bar, theme)));
    }

    items.push(Box::new(separator(theme, 1)));

    Row::new(items)
        .width(width)
        .height(Parent)
        .gap(2.0)
        .justify(Start)
        .align(Center)
}

fn center(monitor: &Monitor, theme: &Theme, width: f32) -> Row {
    let mut items: Vec<Box<dyn Widget>> = Vec::new();

    items.push(Box::new(separator(theme, -1)));
    items.push(Box::new(window::view(monitor, theme)));
    items.push(Box::new(separator(theme, 1)));

    Row::new(items)
        .width(width)
        .height(Parent)
        .gap(2.0)
        .justify(Center)
        .align(Center)
}

fn right(theme: &Theme, width: f32) -> Row {
    let mut items: Vec<Box<dyn Widget>> = Vec::new();
    items.push(Box::new(separator(theme, -1)));
    items.push(Box::new(weather::view(theme)));
    items.push(Box::new(separator(theme, 0)));
    items.push(Box::new(network::view(theme)));
    items.push(Box::new(separator(theme, 0)));
    items.push(Box::new(audio::view(theme)));
    items.push(Box::new(separator(theme, 0)));
    items.push(Box::new(clock(theme)));
    items.push(Box::new(separator(theme, 1)));

    Row::new(items)
        .width(width)
        .height(Parent)
        .gap(2.0)
        .justify(End)
        .align(Center)
}

fn clock(theme: &Theme) -> Row {
    let clock = Clock::read();

    Row::new(children![
        Text::new(format!(
            "󰅐 {:02}:{:02}",
            clock.now.time().hour(),
            clock.now.time().minute()
        ))
        .color(theme.text)
        .size(fonts::SIZE)
    ])
}
fn separator(theme: &Theme, direction: i8) -> Row {
    let mut text = "|";

    if direction < 0 {
        text = "[";
    } else if direction > 0 {
        text = "]";
    }

    Row::new(children![
        Text::new(text).size(fonts::SIZE).color(theme.primary)
    ])
    .width(16.0)
    .justify(Center)
}
