use amane::{
    Center, Color, Column,
    Justify::SpaceBetween,
    Padding, Pointer, Rectangle, Row, ScrollArea, Service,
    Size::{self, Parent},
    Text, Widget, children,
};

use crate::{
    fonts,
    overlay::{Overlay, PanelContainer, PanelView, Region},
    theme::{self, Theme},
    tray::{MenuEntry, MenuKind, Tray},
};

const MAX_WIDTH: f32 = 300.0;
const MAX_HEIGHT: f32 = 800.0;
const RADIUS: f32 = 12.0;

// how far past its own height it slides to let go of the edge
const HIDDEN_MARGIN: f32 = 32.0;

const EDGE_OVERLAP: f32 = 32.0;

const PADDING: Padding = Padding {
    top: 18.0,
    right: 18.0,
    bottom: 18.0,
    left: 18.0 + EDGE_OVERLAP,
};

const GAP: f32 = 14.0;

const CARD_RADIUS: f32 = 12.0;
const CARD_PADDING: f32 = 12.0;

const ROW_HEIGHT: f32 = 36.0;
const BASE_HEIGHT: f32 = GAP * 3.0 + 18.0;

pub fn view(overlay: &Overlay, theme: &Theme, screen: Region) -> Option<PanelView> {
    let progress = overlay.tray.progress.value();

    if progress <= 0.001 {
        return None;
    }

    let width = MAX_WIDTH.min(screen.width - 64.0) + EDGE_OVERLAP;

    let x = 0.0 - EDGE_OVERLAP;
    let id = overlay.tray_id;
    let tray = Tray::read();
    let Some(item) = tray.items().iter().find(|item| item.id() == id) else {
        return None;
    };

    if item.menu().is_empty() {
        return None;
    }

    let height = MAX_HEIGHT.min(BASE_HEIGHT + calculate_height(item.menu()));

    let hidden = -(height + HIDDEN_MARGIN);

    let y = hidden * (1.0 - progress);

    let container = PanelContainer::new(x, y, width, MAX_HEIGHT)
        .radius(RADIUS)
        .child(content(overlay, theme, width, height));

    let input = Region {
        x,
        y,
        width,
        height: MAX_HEIGHT,
    };

    let reach = Region {
        x: x,
        y: 0.0,
        width: width,
        height: MAX_HEIGHT,
    };

    Some(PanelView {
        monitors: overlay.tray.monitors.clone(),
        container,
        input,
        reach,
    })
}

fn content(overlay: &Overlay, theme: &Theme, width: f32, height: f32) -> Rectangle {
    let tray = Tray::read();

    let id = overlay.tray_id;

    // the program quit while its menu was open
    let Some(item) = tray.items().iter().find(|item| item.id() == id) else {
        return empty(theme, width);
    };

    if item.menu().is_empty() {
        return empty(theme, width);
    }

    let title = if item.title().is_empty() {
        item.app_id()
    } else {
        item.title()
    };

    let header = Rectangle::new()
        .width(width)
        .height(18.0)
        .child(Text::new(title).color(theme.text));

    let mut rows: Vec<Box<dyn Widget>> = Vec::new();

    add_entries(theme, id, item.menu(), 0, &mut rows);

    let list = ScrollArea::new("tray", Column::new(rows).width(Parent).gap(4.0));

    let col = Column::new(children![header, separator(Parent, theme.primary), list]).gap(GAP);

    Rectangle::new()
        .width(width)
        .height(height)
        .padding(PADDING)
        .fill(theme.background)
        .radius_bottom_right(RADIUS)
        .on_hover(Overlay::hover_tray)
        .child(col)
}

fn empty(theme: &Theme, width: f32) -> Rectangle {
    Rectangle::new()
        .width(width)
        .height(RADIUS * 4.0)
        .fill(theme.background)
        .padding(PADDING)
        .radius_bottom_right(RADIUS)
        .child(Text::new("Nothing to show...").color(theme.text))
}

fn separator(width: Size, color: Color) -> Rectangle {
    Rectangle::new().width(width).height(1.0).fill(color)
}

// a submenu is shown right under its entry, one step in
fn add_entries(
    theme: &Theme,
    id: u32,
    entries: &[MenuEntry],
    depth: usize,
    rows: &mut Vec<Box<dyn Widget>>,
) {
    for entry in entries {
        rows.push(Box::new(row(theme, id, entry, depth)));

        add_entries(theme, id, entry.children(), depth + 1, rows);
    }
}

fn calculate_height(entries: &[MenuEntry]) -> f32 {
    let mut height = 20.0;

    for entry in entries {
        if entry.kind() == MenuKind::Separator {
            height += 1.0 + 4.0;
        } else {
            height += ROW_HEIGHT + 4.0;
        }
    }
    height
}

fn row(theme: &Theme, id: u32, entry: &MenuEntry, depth: usize) -> Rectangle {
    if entry.kind() == MenuKind::Separator {
        return separator(Parent, theme::alpha(&theme.primary, 0.5));
    }

    let label = format!("{}{}", "  ".repeat(depth), entry.label());

    let state = if !entry.enabled() {
        "disabled"
    } else if !entry.children().is_empty() {
        ">"
    } else {
        match entry.kind() {
            MenuKind::Check(true) | MenuKind::Radio(true) => "on",
            _ => "",
        }
    };

    let row = item(theme, &label, state);

    // a submenu opens by itself, and a disabled entry does nothing
    if !entry.enabled() || !entry.children().is_empty() {
        return row;
    }

    let entry = entry.id();

    row.on_click(move |_| {
        Tray::click_menu(id, entry);
        // panel::close();
    })
}

fn item(theme: &Theme, name: &str, state: &str) -> Rectangle {
    let name = Text::new(name).size(fonts::SIZE).color(theme.text);
    let state = Text::new(state).size(12.0).color(theme.text);

    let line = Row::new(children![name, state])
        .width(Parent)
        .justify(SpaceBetween)
        .align(Center);

    Rectangle::new()
        .width(Parent)
        .height(ROW_HEIGHT)
        .fill(theme.surface)
        .radius(8.0)
        .padding(10.0)
        .cursor(Pointer)
        .child(line)
}
