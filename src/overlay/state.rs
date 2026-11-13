use amane::{Monitor, Service};

use super::panel::Panel;

pub struct Overlay {
    pub control_center: Panel,
}

impl Service for Overlay {
    fn new() -> Self {
        Self {
            control_center: Panel::new(),
        }
    }

    fn listen() {}
}

impl Overlay {
    pub fn toggle_control_center(monitor: Monitor) {
        let mut overlay = Self::write();

        overlay.control_center.toggle(monitor);
    }
}
