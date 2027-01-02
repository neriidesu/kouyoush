mod audio_buttons;
pub mod media;
pub mod notifications;
pub mod player;
mod power_menu;
mod weather;

use amane::{
    Audio, Center, Column, Justify::SpaceBetween, Padding, Rectangle, Row, Service, Size::Parent,
    Text, children,
};

use crate::{
    fonts,
    overlay::{PanelContainer, PanelView, Region, state::Overlay},
    services::{
        audio::{self, AudioSwitcher},
        clock::Clock,
    },
    theme::Theme,
};

const MAX_WIDTH: f32 = power_menu::POWER_BUTTON_SIZE
    + media::CARD_WIDTH
    + NOTIFICATION_WIDTH
    + WEATHER_WIDTH
    + GAP * 5.0
    + PADDING.left
    + PADDING.right;
const HEIGHT: f32 = 600.0;
const RADIUS: f32 = 12.0;

// how far past its own height it slides to let go of the edge
const HIDDEN_MARGIN: f32 = 32.0;

const PADDING: Padding = Padding {
    top: 18.0,
    right: 18.0,
    bottom: 18.0,
    left: 18.0,
};

const GAP: f32 = 14.0;

const CARD_RADIUS: f32 = 12.0;
const CARD_PADDING: f32 = 12.0;
const NOTIFICATION_WIDTH: f32 = 350.0 + GAP + power_menu::POWER_BUTTON_SIZE;
const WEATHER_WIDTH: f32 = 350.0;

pub fn view(overlay: &Overlay, theme: &Theme, screen: Region) -> Option<PanelView> {
    let progress = overlay.control_center.progress.value();

    if progress <= 0.001 {
        return None;
    }

    let width = MAX_WIDTH.min(screen.width - 64.0);

    let x = (screen.width - width) / 2.0;

    let hidden = -(HEIGHT + HIDDEN_MARGIN);

    let y = hidden * (1.0 - progress);

    let container = PanelContainer::new(x, y, width, HEIGHT)
        .radius(RADIUS)
        .child(content(overlay, theme, width));

    let input = Region {
        x,
        y,
        width,
        height: HEIGHT,
    };

    let reach = Region {
        x: x,
        y: 0.0,
        width: width,
        height: HEIGHT,
    };

    Some(PanelView {
        monitors: overlay.control_center.monitors.clone(),
        container,
        input,
        reach,
    })
}

fn content(overlay: &Overlay, theme: &Theme, width: f32) -> Rectangle {
    let left_col = Column::new(children![
        power_menu::view(overlay, theme),
        audio_buttons::view(overlay, theme),
    ])
    .gap(GAP);

    let row = Row::new(children![
        left_col,
        weather::view(theme, WEATHER_WIDTH, media::CARD_HEIGHT),
        media::view(overlay, theme),
        notifications::view(overlay, theme, NOTIFICATION_WIDTH, media::CARD_HEIGHT),
    ])
    .gap(GAP);

    let splash = Row::new(children![
        Column::new(children![
            Text::new(get_greeting()).color(theme.text).size(24.0),
            Text::new(Clock::read().format_jp_fulldate())
                .color(theme.secondary_text)
                .size(10.0),
        ]),
        Text::new("紅葉")
            .color(theme.surface)
            .size(50.0)
            .font(fonts::JP),
    ])
    .width(Parent)
    .justify(SpaceBetween)
    .align(Center)
    .gap(20.0);

    let col = Column::new(children![splash, row]).gap(10.0);

    Rectangle::new()
        .width(width)
        .height(HEIGHT)
        .padding(PADDING)
        .fill(theme.background)
        .on_hover(Overlay::hover_control_center)
        .child(col)
}

fn get_greeting() -> String {
    let clock = Clock::read();

    let hour = clock.now.hour();

    if hour < 6 {
        String::from("おやすみ〜")
    } else if hour < 10 {
        String::from("おはよう〜")
    } else if hour < 18 {
        String::from("こんにちは〜")
    } else {
        String::from("こんばんは〜")
    }
}

pub fn ipc(arguments: &[String]) -> String {
    let command = arguments.first().map(String::as_str).unwrap_or("");

    let second = arguments.get(1).map(String::as_str).unwrap_or("");
    // let mut overlay = Overlay::write();

    let response = match command {
        "volume" => match second {
            "increase" => volume(true),
            "decrease" => volume(false),
            "mute" => mute(),
            _ => help(),
        },
        "sink" => match second {
            "speaker" => {
                AudioSwitcher::to(audio::SINKTYPE::Speaker);
                String::new()
            }
            "headphones" => {
                AudioSwitcher::to(audio::SINKTYPE::Headphones);
                String::new()
            }
            _ => {
                AudioSwitcher::toggle();
                String::new()
            }
        },
        _ => help(),
    };

    if response.is_empty() {
        String::from("ok")
    } else {
        response
    }
}
fn help() -> String {
    String::from(
        "紅葉sh -> control:
        volume <increase|decrease|mute>
        sink <speaker|headphones> (toggle if none)
    ",
    )
}

fn volume(increase: bool) -> String {
    let volume = i32::from(Audio::read().volume());

    let step = if increase { 5 } else { -5 };

    let changed = (volume + step).clamp(0, 100);

    Audio::set_volume(changed as u8);

    format!("ok: new volume is {}", changed)
}

fn mute() -> String {
    let muted = Audio::read().muted();
    Audio::toggle_mute();
    format!("ok: mute is now {}", !muted)
}

// remembers which control the pointer is on, for hover colors
pub fn hover(name: String, inside: bool) {
    let mut overlay = Overlay::write();

    if inside {
        overlay.hovered = Some(name);
    } else if overlay.hovered.as_ref() == Some(&name) {
        overlay.hovered = None;
    }
}

pub fn hovered(overlay: &Overlay, name: &str) -> bool {
    overlay.hovered.as_deref() == Some(name)
}

// where a hover color fades to: 1 while the pointer is on the control
pub fn fade_target(overlay: &Overlay, name: &str) -> f32 {
    if hovered(overlay, name) { 1.0 } else { 0.0 }
}
