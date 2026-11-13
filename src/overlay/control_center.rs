use amane::{Padding, Rectangle, Row, children};

use crate::{
    overlay::{PanelContainer, PanelView, Region, state::Overlay},
    theme::Theme,
};

const MAX_WIDTH: f32 = 780.0;
const HEIGHT: f32 = 276.0;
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

const FADERS_WIDTH: f32 = 120.0;
const CARD_RADIUS: f32 = 20.0;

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
    let card_width = width - PADDING.left - PADDING.right - FADERS_WIDTH - GAP;

    let row = Row::new(children![
        // faders(theme),
        // media::view(overlay, theme, card_width, INNER_HEIGHT)
    ])
    .gap(GAP);

    Rectangle::new()
        .width(width)
        .height(HEIGHT)
        .padding(PADDING)
        .fill(theme.background)
        // .on_hover(Overlay::hover_control_center)
        .child(row)
}
