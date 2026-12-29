mod card;
mod results;
mod state;

use amane::{Key, Padding, Rectangle, Service, Size::Parent, Stack, Widget};

use crate::{
    overlay::{
        Overlay, PanelContainer, PanelView, Region,
        wallpaper_picker::{card::Place, state::Picker},
    },
    services::{
        compositor::Compositor,
        wallpaper::{Wallpaper, choose},
    },
    settings::{self, state::Settings},
    theme::Theme,
};

const MAX_WIDTH: f32 = 1000.0;
const HEIGHT: f32 = 400.0;
const RADIUS: f32 = 12.0;

// how far past its own height it slides to let go of the edge
const HIDDEN_MARGIN: f32 = 32.0;

const PADDING: Padding = Padding {
    top: 18.0,
    right: 18.0,
    bottom: 18.0,
    left: 18.0,
};

pub fn view(overlay: &Overlay, theme: &Theme, screen: Region) -> Option<PanelView> {
    let picker = Picker::read();

    let progress = overlay.wallpaper_picker.progress.value();

    if progress <= 0.001 {
        return None;
    }

    let width = MAX_WIDTH.min(screen.width - 64.0);

    let x = (screen.width - width) / 2.0;

    let hidden = -(HEIGHT + HIDDEN_MARGIN);

    let y = hidden * (1.0 - progress);

    let container = PanelContainer::new(x, y, width, HEIGHT)
        .radius(RADIUS)
        .child(content(&picker, theme, width));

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
        monitors: overlay.wallpaper_picker.monitors.clone(),
        container,
        input,
        reach,
    })
}

fn content(picker: &Picker, theme: &Theme, width: f32) -> Rectangle {
    let caro_width = width - PADDING.right - PADDING.left;
    let caro_height = HEIGHT - PADDING.bottom - PADDING.top;

    let child = Rectangle::new()
        .width(caro_width)
        .height(caro_height)
        .child(carousel(picker, caro_width, caro_height))
        .clip();

    Rectangle::new()
        .width(width)
        .height(HEIGHT)
        .padding(PADDING)
        .fill(theme.background)
        .child(child)
        .clip()
}

fn carousel(picker: &Picker, width: f32, height: f32) -> Stack {
    let count = picker.wallpapers.len() as f32;
    const MARGIN: f32 = 0.0;
    const OVERHANG: f32 = 0.0;
    const VISIBLE_CARDS: f32 = 5.0;

    let inside = width - MARGIN * 2.0;

    let line = inside * (1.0 + OVERHANG * 2.0);
    let spacing = line / VISIBLE_CARDS;

    let card_width = 160.0 * 3.0;
    let card_height = 90.0 * 3.0;

    let position = picker.position.value();

    let mut places = Vec::new();

    for (index, entry) in picker.wallpapers.iter().enumerate() {
        // how far from the middle, the short way round
        let distance = (index as f32 - position + count / 2.0).rem_euclid(count) - count / 2.0;

        let prominence = 1.0 - distance.abs() * spacing / (line / 2.0);

        if prominence < 0.0 {
            continue;
        }

        let place = Place {
            x: width / 2.0 + distance * spacing,
            y: height / 2.0,
            width: card_width,
            height: card_height,
            prominence,
            offset: distance.round() as i64,
        };

        places.push((entry, place));
    }

    // the middle card is drawn last, so it lies on top
    places.sort_by(|first, second| first.1.prominence.total_cmp(&second.1.prominence));

    let mut cards: Vec<Box<dyn Widget>> = Vec::new();

    for (entry, place) in places {
        cards.push(Box::new(card::view(entry, place)));
    }

    Stack::new(cards).width(Parent).height(Parent)
}

pub fn key_pressed(key: Key) {
    let mut overlay = Overlay::write();
    let mut picker = Picker::write();

    if !overlay.wallpaper_picker.shown {
        return;
    }

    let count = results::wallpapers().len();

    match key {
        Key::Left if count > 0 => {
            picker.slide(-1);
        }

        Key::Right if count > 0 => {
            picker.slide(1);
        }

        Key::Enter => {
            if let Some(entry) = picker.selected() {
                choose(entry);
            }

            overlay.wallpaper_picker.hide();
        }

        Key::Escape => overlay.wallpaper_picker.hide(),

        _ => {}
    }
}

fn show(overlay: &mut Overlay) {
    let settings = Settings::read();
    let compositor = Compositor::read();

    let monitor = if settings.flag(&settings::state::Page::Launcher, "current_monitor") {
        if let Some(focused) = &compositor.focused_monitor {
            &focused
        } else {
            &settings
                .get(&settings::state::Page::Launcher, "monitor")
                .to_string()
        }
    } else {
        &settings
            .get(&settings::state::Page::Launcher, "monitor")
            .to_string()
    };

    overlay.control_center.hide();
    overlay.launcher.hide();
    overlay.tray.hide();

    overlay.wallpaper_picker.show(&monitor.to_string());

    let wallpaper = Wallpaper::read();

    Picker::write().refresh(&wallpaper.chosen);
}

pub fn ipc(arguments: &[String]) -> String {
    let command = arguments.first().map(String::as_str).unwrap_or("toggle");

    let mut overlay = Overlay::write();

    match command {
        "show" => show(&mut overlay),
        "hide" => overlay.wallpaper_picker.hide(),
        _ if overlay.wallpaper_picker.shown => overlay.wallpaper_picker.hide(),
        _ => show(&mut overlay),
    }

    String::from("ok")
}
