use amane::{Center, Row, Size::Parent, Widget};

use crate::{bar::commons::separator, bar::window, theme::Theme};

pub fn view(theme: &Theme, width: f32, monitor: &amane::Monitor) -> Row {
    let mut items: Vec<Box<dyn Widget>> = Vec::new();

    items.push(Box::new(separator(theme, -1)));
    items.push(Box::new(window::view(theme, monitor)));
    items.push(Box::new(separator(theme, 1)));

    Row::new(items)
        .width(width)
        .height(Parent)
        .gap(2.0)
        .justify(Center)
        .align(Center)
}
