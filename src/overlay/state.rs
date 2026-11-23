use amane::{Animation, Monitor, Notification, Notifications, Service};

use super::panel::Panel;

pub struct Overlay {
    // panels
    pub control_center: Panel,
    pub launcher: Panel,
    pub wallpaper_picker: Panel,
    pub tray: Panel,

    // launcher
    pub query: String,
    // the chosen result, and the first result the list shows
    pub selected: usize,
    pub first: usize,
    pub hovered_row: Option<usize>,

    // which result the highlight is on, and which one is at the top of the list, both sliding
    pub highlight: Animation,
    pub scroll: Animation,

    // what media player is preferred currently, none to use active
    pub player: Option<String>,
    pub player_switch: Animation,

    pub hovered_popup: Option<u32>,
    // popups closed by hand, which leave before their time
    pub closed_popups: Vec<u32>,

    // notifications closed in the list, fading out before they are dismissed
    pub dismissing: Vec<u32>,

    // the id of the open tray menu
    pub tray_id: u32,

    // the control under the pointer in the control center, like "tab:wifi"
    pub hovered: Option<String>,
}

impl Service for Overlay {
    fn new() -> Self {
        Self {
            control_center: Panel::new(),
            launcher: Panel::new(),
            wallpaper_picker: Panel::new(),
            tray: Panel::new(),

            query: String::new(),
            selected: 0,
            first: 0,
            hovered_row: None,

            highlight: Animation::new(0.0),
            scroll: Animation::new(0.0),

            player: None,
            player_switch: Animation::new(0.0),

            hovered_popup: None,
            closed_popups: Vec::new(),
            dismissing: Vec::new(),

            tray_id: 0,

            hovered: None,
        }
    }

    fn listen() {}
}

impl Overlay {
    pub fn open_tray(id: u32, monitor: &String) {
        let mut overlay = Self::write();
        overlay.tray_id = id;

        overlay.launcher.hide();
        overlay.wallpaper_picker.hide();
        overlay.control_center.hide();
        overlay.tray.toggle(monitor);
    }

    pub fn hover_tray(inside: bool) {
        let mut overlay = Self::write();

        overlay.tray.hovered = inside;

        if inside {
            overlay.tray.was_hovered = true;
        }

        overlay.dismiss_if_left();
    }

    pub fn toggle_control_center(monitor: Monitor) {
        let mut overlay = Self::write();

        overlay.launcher.hide();
        overlay.wallpaper_picker.hide();
        overlay.tray.hide();

        overlay.control_center.toggle(&monitor.name);
    }

    pub fn hover_control_center(inside: bool) {
        let mut overlay = Self::write();

        overlay.control_center.hovered = inside;

        if inside {
            overlay.control_center.was_hovered = true;
        }

        overlay.dismiss_if_left();
    }

    pub fn hover_popup(id: u32, inside: bool) {
        let mut overlay = Self::write();

        if inside {
            overlay.hovered_popup = Some(id);
        } else if overlay.hovered_popup == Some(id) {
            overlay.hovered_popup = None;
        }
    }

    // only the popup goes, the notification stays in the list
    pub fn close_popup(id: u32) {
        let listed: Vec<u32> = Notifications::read()
            .list()
            .iter()
            .map(Notification::id)
            .collect();

        let mut overlay = Self::write();

        // ids of notifications already gone are dropped, so the list stays short
        overlay
            .closed_popups
            .retain(|closed| listed.contains(closed));

        overlay.closed_popups.push(id);
    }

    fn dismiss_if_left(&mut self) {
        let panels = vec![&mut self.control_center, &mut self.tray];

        for panel in panels {
            let left = panel.was_hovered && !panel.hovered;

            if panel.shown && left {
                panel.hide();
            }
        }
    }
}
