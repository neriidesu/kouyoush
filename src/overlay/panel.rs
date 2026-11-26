use amane::{Animation, Service};

use crate::services::compositor::Compositor;

pub struct Panel {
    pub monitors: Option<Vec<String>>,

    pub shown: bool,

    // whether the pointer is on it, and whether it has been since it opened
    pub hovered: bool,
    pub was_hovered: bool,

    // 0 when hidden behind the edge, 1 when fully out
    pub progress: Animation,
}

impl Panel {
    pub fn new() -> Self {
        Self {
            monitors: None,
            shown: false,
            hovered: false,
            was_hovered: false,
            progress: Animation::new(0.0),
        }
    }

    pub fn show(&mut self, monitor: &String) {
        if monitor == "ALL" {
            self.monitors = Some(Compositor::read().monitors.clone());
        } else {
            self.monitors = Some(vec![monitor.clone()]);
        }

        self.shown = true;
        self.was_hovered = false;

        self.progress.to(1.0);
    }

    pub fn hide(&mut self) {
        // self.monitor = None;
        self.shown = false;

        self.progress.to(0.0);
    }

    pub fn toggle(&mut self, monitor: &String) {
        if self.shown {
            self.hide();
        } else {
            self.show(monitor);
        }
    }
}
