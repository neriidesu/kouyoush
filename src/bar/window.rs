use std::time::Duration;

use amane::{
    Animation, Button, Center, Color, Cursor::Pointer, Easing, Monitor, Rectangle, Row, Service,
    Size::Parent, Text, Widget,
};

use crate::{
    bar::commons::label,
    overlay::Overlay,
    theme::{self, Theme},
};

pub fn view(theme: &Theme, monitor: &Monitor) -> Rectangle {
    let window_service = WindowService::read();
    let mut items: Vec<Box<dyn Widget>> = Vec::new();

    items.push(Box::new(
        label(&window_service.focused_window, window_service.color.value()).elide(),
    ));

    let mo = monitor.clone();

    Rectangle::new()
        .width(window_service.text_width.value())
        .height(Parent)
        .clip()
        .child(
            Row::new(items)
                .height(Parent)
                .width(window_service.text_width.value())
                .gap(10.0)
                .justify(Center)
                .align(Center),
        )
        .cursor(Pointer)
        .on_hover(move |inside| hover(inside, mo.clone()))
}

fn hover(hover: bool, monitor: Monitor) {
    if hover {
        WindowService::write().color.to(theme::current().primary);
        Overlay::toggle_control_center(monitor);
    } else {
        WindowService::write()
            .color
            .to(theme::current().secondary_text);
    }
}

struct WindowService {
    focused_window: String,
    text_width: Animation,
    color: Animation<Color>,
}

impl Service for WindowService {
    fn new() -> Self {
        let required_width = match Text::new("紅葉sh").size(14.0).width() {
            Parent => 14.0,
            amane::Size::Fixed(s) => s,
        };

        Self {
            focused_window: "紅葉sh".to_string(),
            text_width: Animation::new(required_width)
                .duration(Duration::from_millis(100))
                .easing(Easing::InOut),
            color: Animation::new(theme::current().secondary_text),
        }
    }

    fn listen() {
        for line in amane::lines(
            "socat -U - UNIX-CONNECT:$XDG_RUNTIME_DIR/hypr/$HYPRLAND_INSTANCE_SIGNATURE/.socket2.sock",
        ) {
            if line.starts_with("activewindow>>") {
                let mut l = line.split(',');
                l.next();

                let mut text = l.next().unwrap_or("紅葉sh").to_string();

                if text.is_empty() {
                    text = String::from("紅葉sh");
                }

                let required_width = match Text::new(&text).size(14.0).width() {
                    Parent => 14.0,
                    amane::Size::Fixed(s) => s,
                } + 1.0;
                Self::write()
                    .text_width
                    .to(required_width.clamp(1.0, 550.0));
                Self::write().focused_window = text;
            }
        }
    }
}
