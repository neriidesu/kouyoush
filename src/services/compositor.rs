use amane::Service;

pub struct Compositor {
    // used for layer space
    pub focused_monitor: Option<String>,
    pub has_fullscreen: Vec<String>,
}

impl Service for Compositor {
    fn new() -> Self {
        Self {
            focused_monitor: None,
            has_fullscreen: Vec::new(),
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
}
