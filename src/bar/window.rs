use amane::{
    Center, Cursor::Pointer, Monitor, Rectangle, Row, Service, Size::Parent, Text, Widget,
};

use crate::{
    fonts,
    motion::{self, quick},
    overlay::Overlay,
    theme::Theme,
};

pub fn view(monitor: &Monitor, theme: &Theme) -> Rectangle {
    let window_service = WindowService::read();
    let mut items: Vec<Box<dyn Widget>> = Vec::new();

    let required_width = match Text::new(&window_service.focused_window)
        .size(fonts::SIZE)
        .width()
    {
        Parent => fonts::SIZE,
        amane::Size::Fixed(s) => s,
    }
    .clamp(0.0, 600.0);
    let width = quick::follow("bar:window_width", required_width, motion::FAST_EFFECTS);

    items.push(Box::new(
        Text::new(&window_service.focused_window)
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

struct WindowService {
    focused_window: String,
}

impl Service for WindowService {
    fn new() -> Self {
        Self {
            focused_window: "紅葉sh".to_string(),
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
                Self::write().focused_window = text;
            }
        }
    }
}
