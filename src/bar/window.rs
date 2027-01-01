use amane::{
    Center, Cursor::Pointer, Monitor, Rectangle, Row, Service, Size::Parent, Text, Widget,
};

use crate::{
    fonts,
    motion::{self, quick},
    overlay::Overlay,
    services::compositor::Compositor,
    theme::Theme,
};

pub fn view(monitor: &Monitor, theme: &Theme) -> Rectangle {
    let mut items: Vec<Box<dyn Widget>> = Vec::new();

    let compositor = Compositor::read();

    let text = match &compositor.active_window {
        Some(s) => s,
        None => "紅葉sh",
    };

    let required_width = match Text::new(text).size(fonts::SIZE).width() {
        Parent => fonts::SIZE,
        amane::Size::Fixed(s) => s,
    }
    .clamp(0.0, 600.0);
    let width = quick::follow("bar:window_width", required_width, motion::FAST_EFFECTS);

    items.push(Box::new(
        Text::new(text)
            .color(theme.secondary_text)
            .size(fonts::SIZE)
            .elide(),
    ));

    let mo = monitor.clone();

    Rectangle::new()
        .width(width)
        .height(Parent)
        .clip()
        .child(
            Row::new(items)
                .height(Parent)
                .width(width)
                .gap(10.0)
                .justify(Center)
                .align(Center),
        )
        .cursor(Pointer)
        .on_hover(move |inside| hover(inside, mo.clone()))
}

fn hover(hover: bool, monitor: Monitor) {
    if hover {
        Overlay::toggle_control_center(monitor);
    }
}
