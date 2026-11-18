use amane::{Button, Center, Image, Pointer, Rectangle, Row, Scroll, Service, Widget};

// use crate::panel::{self, Panel};
use crate::{
    overlay::Overlay,
    theme::Theme,
    tray::{Tray, TrayItem, TrayStatus},
};

const GAP: f32 = 2.0;
const ICON_SIZE: f32 = 16.0;

pub fn view(theme: &Theme, monitor_name: &String) -> Row {
    let tray = Tray::read();

    let mut icons: Vec<Box<dyn Widget>> = Vec::new();

    for item in tray.items() {
        // passive items have nothing to say, so the bar hides them
        if item.status() != TrayStatus::Passive {
            icons.push(Box::new(icon(theme, item, monitor_name.clone())));
        }
    }

    Row::new(icons).gap(GAP).align(Center)
}

fn icon(theme: &Theme, item: &TrayItem, monitor_name: String) -> Rectangle {
    let id = item.id();
    let is_menu = item.is_menu();
    let has_menu = !item.menu().is_empty();

    let picture = Rectangle::new().width(ICON_SIZE).height(ICON_SIZE);

    // a program with no icon at all still gets a place to click
    let picture = match item.icon_path() {
        Some(path) => picture.fill(Image::contain(path)),
        None => picture.fill(theme.surface).radius(10.0),
    };

    Rectangle::new()
        .width(ICON_SIZE / 4.0 * 5.0)
        .height(ICON_SIZE / 4.0 * 5.0)
        .radius(6.0)
        .cursor(Pointer)
        .align_child(Center, Center)
        .on_click(move |button| clicked(id, button, is_menu, has_menu, &monitor_name))
        .on_scroll(move |scroll| scrolled(id, scroll))
        .child(picture)
}

fn clicked(id: u32, button: Button, is_menu: bool, has_menu: bool, monitor_name: &String) {
    match button {
        // an item that is only a menu has nothing to activate
        Button::Left if !is_menu => Tray::activate(id, 0, 0),
        Button::Middle => Tray::secondary_activate(id, 0, 0),
        // a right click, or a left click on a menu
        _ if has_menu => Overlay::open_tray(id, monitor_name),
        // the program's own menu, when it has none we can draw
        _ => Tray::context_menu(id, 0, 0),
    }
}

// positive is down, like the scroll it comes from
fn scrolled(id: u32, scroll: Scroll) {
    if scroll.y != 0.0 {
        Tray::scroll(id, scroll.y.signum() as i32, false);
    }

    if scroll.x != 0.0 {
        Tray::scroll(id, scroll.x.signum() as i32, true);
    }
}
