use amane::{Center, Media, Monitor, Row, Service, Size::Parent, Start, Widget};

use crate::{
    bar::{commons::separator, media, tray, workspaces},
    theme::Theme,
};

pub fn view(monitor: &Monitor, theme: &Theme, width: f32) -> Row {
    let mut items: Vec<Box<dyn Widget>> = Vec::new();

    items.push(Box::new(separator(theme, -1)));
    items.push(Box::new(workspaces::view(monitor, theme)));
    items.push(Box::new(separator(theme, 0)));
    items.push(Box::new(tray::view(theme, &monitor.name)));

    if Media::read().active() != None {
        items.push(Box::new(separator(theme, 0)));
        items.push(Box::new(media::view(theme)));
    }

    items.push(Box::new(separator(theme, 1)));

    Row::new(items)
        .width(width)
        .height(Parent)
        .gap(2.0)
        .justify(Start)
        .align(Center)
}
