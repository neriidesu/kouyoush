use amane::{Button, Center, Pointer, Rectangle, Service, Text};

use super::{CARD_PADDING, CARD_RADIUS};
use crate::{
    motion::quick,
    overlay::{
        Overlay,
        control_center::{fade_target, hover},
    },
    services::audio::AudioSwitcher,
    settings::{
        self,
        state::{Page, Settings},
    },
    theme::{self, Theme},
};

const BUTTON_SIZE: f32 = 60.0;
const BUTTON_GAP: f32 = 8.0;

pub fn view(overlay: &Overlay, theme: &Theme) -> Rectangle {
    let card_width = 60.0 + CARD_PADDING * 2.0;
    let card_height = card_width;

    let icon = if AudioSwitcher::read().is_speaker {
        String::from("󰋋")
    } else {
        String::from("󰓃")
    };

    let button = button(overlay, theme, 0, icon, on_click);

    Rectangle::new()
        .width(card_width)
        .height(card_height)
        .fill(theme.surface)
        .radius(CARD_RADIUS)
        .child(button)
        .align_child(Center, Center)
}

fn on_click(_: Button) {
    AudioSwitcher::toggle();
}

fn button<T: Fn(Button) + 'static>(
    overlay: &Overlay,
    theme: &Theme,
    index: u8,
    icon: String,
    on_click: T,
) -> Rectangle {
    let hover_name = format!("audio_buttons:{index}");
    let amount = quick::fade(&hover_name, fade_target(overlay, &hover_name));

    Rectangle::new()
        .width(BUTTON_SIZE)
        .height(BUTTON_SIZE)
        .radius(8.0)
        .fill(theme.surface_container_highest)
        .border(2.0, theme::mix(theme.primary, theme.green, amount))
        .align_child(Center, Center)
        .child(
            Text::new(&icon)
                .size(BUTTON_SIZE - BUTTON_GAP)
                .tight()
                .color(theme::mix(theme.text, theme.green, amount)),
        )
        .cursor(Pointer)
        .on_click(on_click)
        .on_hover(move |inside| hover(hover_name.clone(), inside))
}
