use amane::{Animation, Monitor};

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

    pub fn show(&mut self, monitor: String) {
        let all_monitors: Vec<String> = vec![String::from("DP-2"), String::from("DP-3")];
        // TODO: set in settings or dynamically?

        if monitor == "ALL" {
            self.monitors = Some(all_monitors);
        } else {
            self.monitors = Some(vec![monitor]);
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

    pub fn toggle(&mut self, monitor: Monitor) {
        if self.shown {
            self.hide();
        } else {
            self.show(monitor.name);
        }
    }
}
