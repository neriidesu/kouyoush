use std::collections::HashMap;

use amane::{
    Align::Center, Animation, Button, Color, Column, Cursor::Pointer, Justify::SpaceEvenly,
    Rectangle, Service, Size::Parent, Text, children,
};

use crate::{
    overlay::Overlay,
    theme::{self, Theme},
};
const POWER_BUTTON_SIZE: f32 = 60.0;
const POWER_BUTTON_GAP: f32 = 8.0;

use super::{CARD_PADDING, CARD_RADIUS};

pub fn view(theme: &Theme) -> Rectangle {
    let card_width = POWER_BUTTON_SIZE + CARD_PADDING * 2.0;
    let card_height = 400.0;

    let buttons = Column::new(children![
        button(theme, 0, String::from("󰌾"), on_lock),
        button(theme, 1, String::from("󰍃"), on_logout),
        button(theme, 2, String::from("󰤄"), on_sleep),
        button(theme, 3, String::from("󰜉"), on_reboot),
        button(theme, 4, String::from("󰐥"), on_shutdown)
    ])
    .width(Parent)
    .height(Parent)
    .justify(SpaceEvenly)
    .align(Center);

    Rectangle::new()
        .width(card_width)
        .height(card_height)
        .fill(theme.surface)
        .radius(CARD_RADIUS)
        .child(buttons)
}

fn button<T: Fn(Button) + 'static>(
    theme: &Theme,
    index: u8,
    icon: String,
    on_click: T,
) -> Rectangle {
    let anim = ButtonAnimation::read();

    Rectangle::new()
        .width(POWER_BUTTON_SIZE)
        .height(POWER_BUTTON_SIZE)
        .radius(8.0)
        .fill(theme.surface_container_highest)
        .border(2.0, anim.colors[&index].value())
        .align_child(Center, Center)
        .child(
            Text::new(&icon)
                .size(POWER_BUTTON_SIZE - POWER_BUTTON_GAP)
                .tight()
                .color(anim.icon_colors[&index].value()),
        )
        .cursor(Pointer)
        .on_click(on_click)
        .on_hover(move |inside| button_hover(inside, index))
}

fn button_hover(inside: bool, index: u8) {
    let theme = theme::current();

    let mut hover_colors: HashMap<u8, Color> = HashMap::new();

    hover_colors.insert(0, theme.grey_0);
    hover_colors.insert(1, theme.purple);
    hover_colors.insert(2, theme.blue);
    hover_colors.insert(3, theme.yellow);
    hover_colors.insert(4, theme.status_err);

    if inside {
        if let Some(val) = ButtonAnimation::write().colors.get_mut(&index) {
            val.to(hover_colors[&index]);
        };
        if let Some(val) = ButtonAnimation::write().icon_colors.get_mut(&index) {
            val.to(hover_colors[&index]);
        };
    } else {
        if let Some(val) = ButtonAnimation::write().colors.get_mut(&index) {
            val.to(theme.primary);
        };
        if let Some(val) = ButtonAnimation::write().icon_colors.get_mut(&index) {
            val.to(theme.text);
        };
    }
}

fn on_lock(_: Button) {
    let mut overlay = Overlay::write();
    overlay.control_center.hide();
    amane::spawn("hyprlock");
}
fn on_logout(_: Button) {
    amane::spawn("hyprctl dispatch 'hl.dsp.exit()'");
}
fn on_sleep(_: Button) {
    amane::spawn("systemctl sleep");
}
fn on_reboot(_: Button) {
    amane::spawn("systemctl reboot");
}
fn on_shutdown(_: Button) {
    amane::spawn("systemctl poweroff");
}

struct ButtonAnimation {
    colors: HashMap<u8, Animation<Color>>,
    icon_colors: HashMap<u8, Animation<Color>>,
}

impl Service for ButtonAnimation {
    fn new() -> Self {
        let theme = theme::current();

        let mut m: HashMap<u8, Animation<Color>> = HashMap::new();
        let mut i: HashMap<u8, Animation<Color>> = HashMap::new();

        for u in 0..=5 {
            m.insert(u, Animation::new(theme.primary));
            i.insert(u, Animation::new(theme.text));
        }

        Self {
            colors: m,
            icon_colors: i,
        }
    }

    fn listen() {}
}
