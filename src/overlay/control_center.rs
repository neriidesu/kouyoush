mod media;
mod power_menu;

use std::time::SystemTime;

use amane::{
    Center, Column, Justify::SpaceBetween, Padding, Rectangle, Row, Service, Size::Parent, Text,
    children,
};

use crate::{
    clock::Clock,
    overlay::{PanelContainer, PanelView, Region, state::Overlay},
    theme::Theme,
};

const MAX_WIDTH: f32 = 680.0;
const HEIGHT: f32 = 700.0;
const RADIUS: f32 = 12.0;

// how far past its own height it slides to let go of the edge
const HIDDEN_MARGIN: f32 = 32.0;

const PADDING: Padding = Padding {
    top: 18.0,
    right: 18.0,
    bottom: 18.0,
    left: 18.0,
};

const INNER_HEIGHT: f32 = HEIGHT - PADDING.top - PADDING.bottom;

const GAP: f32 = 14.0;

const CARD_RADIUS: f32 = 12.0;
const CARD_PADDING: f32 = 12.0;

const VOLUME_ICON: &str = "󰕾";
const MICROPHONE_ICON: &str = "󰍬";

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
        monitor: overlay.control_center.monitor.clone(),
        container,
        input,
        reach,
    })
}

fn content(overlay: &Overlay, theme: &Theme, width: f32) -> Rectangle {
    let row = Row::new(children![power_menu::view(theme), media::view(theme)]).gap(GAP);

    let splash = Row::new(children![
        Text::new(get_greeting()).color(theme.text).size(24.0),
        Text::new("紅葉")
            .color(theme.surface)
            .size(50.0)
            .font("Yu Mincho"),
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

    if clock.hour < 6 {
        String::from("おやすみ〜")
    } else if clock.hour < 10 {
        String::from("おはよう〜")
    } else if clock.hour < 18 {
        String::from("こんいちは〜")
    } else {
        String::from("こんばんは〜")
    }
}
