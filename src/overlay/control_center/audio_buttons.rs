use std::collections::HashMap;

use amane::{Animation, Button, Center, Color, Pointer, Rectangle, Service, Text};

use super::{CARD_PADDING, CARD_RADIUS};
use crate::theme::{self, Theme};

const BUTTON_SIZE: f32 = 60.0;
const BUTTON_GAP: f32 = 8.0;

const SPEAKER_SINK: &str = "alsa_output.usb-Generic_USB_Audio-00.HiFi__Speaker__sink";
const HEADPHONE_SINK: &str =
    "alsa_output.usb-Corsair_CORSAIR_VOID_ELITE_Wireless_Gaming_Dongle-00.analog-stereo";

pub fn view(theme: &Theme) -> Rectangle {
    let card_width = 60.0 + CARD_PADDING * 2.0;
    let card_height = card_width;

    let icon = if AudioSwitcher::read().is_speaker {
        String::from("󰋋")
    } else {
        String::from("󰓃")
    };

    let button = button(theme, 0, icon, on_click);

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

pub struct AudioSwitcher {
    is_speaker: bool,
}

impl Service for AudioSwitcher {
    fn new() -> Self {
        let o = amane::output("pactl get-default-sink");

        Self {
            is_speaker: &o == SPEAKER_SINK,
        }
    }

    fn listen() {}
}

impl AudioSwitcher {
    pub fn toggle() {
        if Self::read().is_speaker {
            Self::to(SINKTYPE::Headphones);
        } else {
            Self::to(SINKTYPE::Speaker);
        }
    }

    pub fn to(sink: SINKTYPE) {
        match sink {
            SINKTYPE::Speaker => {
                amane::spawn(&format!("pactl set-default-sink {SPEAKER_SINK}"));
                amane::spawn(&format!("pactl set-sink-mute {SPEAKER_SINK} 0"));
                amane::spawn(&format!("pactl set-sink-mute {HEADPHONE_SINK} 1"));

                Self::write().is_speaker = true;
            }
            SINKTYPE::Headphones => {
                amane::spawn(&format!("pactl set-default-sink {HEADPHONE_SINK}"));
                amane::spawn(&format!("pactl set-sink-mute {HEADPHONE_SINK} 0"));
                amane::spawn(&format!("pactl set-sink-mute {SPEAKER_SINK} 1"));

                Self::write().is_speaker = false;
            }
        }
    }
}

pub enum SINKTYPE {
    Speaker,
    Headphones,
}

fn button<T: Fn(Button) + 'static>(
    theme: &Theme,
    index: u8,
    icon: String,
    on_click: T,
) -> Rectangle {
    let anim = ButtonAnimation::read();

    Rectangle::new()
        .width(BUTTON_SIZE)
        .height(BUTTON_SIZE)
        .radius(8.0)
        .fill(theme.surface_container_highest)
        .border(2.0, anim.colors[&index].value())
        .align_child(Center, Center)
        .child(
            Text::new(&icon)
                .size(BUTTON_SIZE - BUTTON_GAP)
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

    hover_colors.insert(0, theme.green);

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

struct ButtonAnimation {
    colors: HashMap<u8, Animation<Color>>,
    icon_colors: HashMap<u8, Animation<Color>>,
}

impl Service for ButtonAnimation {
    fn new() -> Self {
        let theme = theme::current();

        let mut m: HashMap<u8, Animation<Color>> = HashMap::new();
        let mut i: HashMap<u8, Animation<Color>> = HashMap::new();

        for u in 0..=1 {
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
