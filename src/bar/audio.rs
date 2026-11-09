use amane::{
    Audio, Button, Center, Justify::SpaceBetween, Rectangle, Row, Scroll, Service, Size::Parent,
    Text, Widget,
};

use crate::theme::Theme;

pub fn view(theme: &Theme) -> Rectangle {
    let audio = Audio::read();

    let mut items: Vec<Box<dyn Widget>> = Vec::new();

    let (icon, color) = if audio.muted() {
        (String::from("󰖁"), theme.red)
    } else if audio.volume() == 0 {
        (String::from("󰖁"), theme.text)
    } else if audio.volume() < 34 {
        (String::from("󰕿"), theme.text)
    } else if audio.volume() < 67 {
        (String::from("󰖀"), theme.text)
    } else {
        (String::from("󰕾"), theme.text)
    };

    let text = format!("{}%", audio.volume().to_string());

    items.push(Box::new(Text::new(icon).size(16.0).color(color)));
    items.push(Box::new(Text::new(&text).size(12.0).color(color)));
    Rectangle::new()
        .width(50.0)
        .height(Parent)
        .align_child(Center, Center)
        .on_click(clicked)
        .on_scroll(scrolled)
        .child(
            Row::new(items)
                .width(Parent)
                .height(Parent)
                .align(Center)
                .justify(SpaceBetween),
        )
}

fn clicked(_: Button) {
    Audio::toggle_mute();
}

fn scrolled(scroll: Scroll) {
    let volume = i32::from(Audio::read().volume());

    let step = if scroll.y < 0.0 { 5 } else { -5 };

    let changed = (volume + step).clamp(0, 100);

    Audio::set_volume(changed as u8);
}
