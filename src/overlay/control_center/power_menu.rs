use std::collections::HashMap;

use amane::{
    Align::Center, Button, Color, Column, Cursor::Pointer, Justify::SpaceEvenly, Lock, Rectangle,
    Service, Size::Parent, Text, children,
};

use crate::{
    motion::quick,
    overlay::{
        Overlay,
        control_center::{fade_target, hover},
    },
    theme::{self, Theme},
};
pub(crate) const POWER_BUTTON_SIZE: f32 = 60.0;
const POWER_BUTTON_GAP: f32 = 8.0;

use super::{CARD_PADDING, CARD_RADIUS};

pub fn view(overlay: &Overlay, theme: &Theme) -> Rectangle {
    let card_width = POWER_BUTTON_SIZE + CARD_PADDING * 2.0;
    let card_height = 400.0;

    let buttons = Column::new(children![
        button(overlay, theme, 0, String::from("󰌾"), on_lock),
        button(overlay, theme, 1, String::from("󰍃"), on_logout),
        button(overlay, theme, 2, String::from("󰤄"), on_sleep),
        button(overlay, theme, 3, String::from("󰜉"), on_reboot),
        button(overlay, theme, 4, String::from("󰐥"), on_shutdown)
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
    overlay: &Overlay,
    theme: &Theme,
    index: u8,
    icon: String,
    on_click: T,
) -> Rectangle {
    let mut hover_colors: HashMap<u8, Color> = HashMap::new();

    hover_colors.insert(0, theme.grey_0);
    hover_colors.insert(1, theme.purple);
    hover_colors.insert(2, theme.blue);
    hover_colors.insert(3, theme.yellow);
    hover_colors.insert(4, theme.status_err);

    let hover_name = format!("power_buttons:{index}");
    let amount = quick::fade(&hover_name, fade_target(overlay, &hover_name));

    Rectangle::new()
        .width(POWER_BUTTON_SIZE)
        .height(POWER_BUTTON_SIZE)
        .radius(8.0)
        .fill(theme.surface_container_highest)
        .border(2.0, theme::mix(theme.primary, hover_colors[&index], amount))
        .align_child(Center, Center)
        .child(
            Text::new(&icon)
                .size(POWER_BUTTON_SIZE - POWER_BUTTON_GAP)
                .tight()
                .color(theme::mix(theme.text, hover_colors[&index], amount)),
        )
        .cursor(Pointer)
        .on_click(on_click)
        .on_hover(move |inside| hover(hover_name.clone(), inside))
}

fn on_lock(_: Button) {
    let mut overlay = Overlay::write();
    overlay.control_center.hide();
    amane::spawn("loginctl lock-session");
}
fn on_logout(_: Button) {
    amane::spawn("umbriel msg session-quit skip-confirmation");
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
