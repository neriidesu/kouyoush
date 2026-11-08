use std::time::Duration;

use amane::{Animation, Center, Easing, Rectangle, Row, Service, Size::Parent, Text, Widget};

use crate::{bar::commons::label, theme::Theme};

pub fn view(theme: &Theme) -> Rectangle {
    let window_service = WindowService::read();
    let mut items: Vec<Box<dyn Widget>> = Vec::new();

    items.push(Box::new(label(
        &window_service.focused_window,
        theme.secondary_text,
    )));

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
}

struct WindowService {
    focused_window: String,
    text_width: Animation,
}

impl Service for WindowService {
    fn new() -> Self {
        Self {
            focused_window: "紅葉sh".to_string(),
            text_width: Animation::new(100.0)
                .duration(Duration::from_millis(100))
                .easing(Easing::InOut),
        }
    }

    fn listen() {
        for line in amane::lines(
            "socat -U - UNIX-CONNECT:$XDG_RUNTIME_DIR/hypr/$HYPRLAND_INSTANCE_SIGNATURE/.socket2.sock",
        ) {
            if line.starts_with("activewindow>>") {
                let mut l = line.split(',');
                l.next();

                let text = l.next().unwrap_or("紅葉sh").to_string();

                let required_width = match Text::new(&text).size(14.0).width() {
                    Parent => 14.0,
                    amane::Size::Fixed(s) => s,
                };
                Self::write()
                    .text_width
                    .to(required_width.clamp(100.0, 500.0));
                Self::write().focused_window = text;
            }
        }
    }
}
