use std::path::PathBuf;

use amane::Service;

pub struct Compositor {
    // used for layer space
    pub focused_monitor: Option<String>,
    pub has_fullscreen: Vec<String>,
    pub monitors: Vec<String>,
}

impl Service for Compositor {
    fn new() -> Self {
        let monitors = amane::output("hyprctl monitors | grep Monitor");

        let monitors: Vec<&str> = monitors.split('\n').collect();

        let monitors: Vec<String> = monitors
            .iter()
            .map(|line| line.split_whitespace().nth(1).unwrap_or("").to_string())
            .collect();
        dbg!(&monitors);

        Self {
            focused_monitor: None,
            has_fullscreen: Vec::new(),
            monitors,
        }
    }

    fn listen() {
        let lines = amane::lines(
            "socat -U - UNIX-CONNECT:$XDG_RUNTIME_DIR/hypr/$HYPRLAND_INSTANCE_SIGNATURE/.socket2.sock",
        );

        for line in lines {
            let mut overlay = Self::write();

            if line.starts_with("focusedmon>>") {
                let o = line.replace("focusedmon>>", "");
                let o: Vec<&str> = o.split(',').collect();
                let o = o.first();
                if let Some(o) = o {
                    overlay.focused_monitor = Some(o.to_string());
                }
            } else if line.starts_with("fullscreen>>") {
                let o: u8 = line.replace("fullscreen>>", "").parse().unwrap_or(0);

                let focus = overlay.focused_monitor.clone();

                if let Some(focus) = focus {
                    if o == 0 {
                        overlay.has_fullscreen.retain(|screen| *screen != focus);
                    }
                    if o == 1 {
                        overlay.has_fullscreen.push(focus.to_string());
                    }
                }
            }
        }
    }

    fn interval() -> std::time::Duration {
        std::time::Duration::from_secs(30)
    }

    fn update(&mut self) -> bool {
        let monitors = amane::output("hyprctl monitors | grep Monitor");

        let monitors: Vec<&str> = monitors.split('\n').collect();

        let monitors: Vec<String> = monitors
            .iter()
            .map(|line| line.split_whitespace().nth(1).unwrap_or("").to_string())
            .collect();

        let changed = self.monitors != monitors;

        dbg!(&monitors);
        self.monitors = monitors;

        changed
    }
}

impl Compositor {
    pub fn notify(summary: &str, body: &str, icon: Option<&PathBuf>) {
        let mut args = String::new();

        match icon {
            Some(i) => args.push_str(&format!("-i \"{}\" ", i.to_str().unwrap())),
            None => (),
        };

        args.push_str(&format!("\"{}\" \"{}\"", summary, body));

        amane::spawn(&format!("notify-send -a 紅葉sh {}", args));
    }
}
