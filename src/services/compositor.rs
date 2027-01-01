use std::path::PathBuf;

use amane::Service;
use serde::Deserialize;
use serde_json::Value;

pub struct Compositor {
    // used for layer space
    pub focused_monitor: Option<String>,
    pub has_fullscreen: Vec<String>,
    pub monitors: Vec<String>,
    pub active_window: Option<String>,
}

#[derive(Deserialize)]
struct Output {
    name: String,
    focused: bool,
}

fn outputs_to_string_vec(outputs: &Vec<Output>) -> Vec<String> {
    let mut out = Vec::new();

    for mon in outputs {
        out.push(mon.name.clone());
    }

    out
}

fn get_focused_output(outputs: &Vec<Output>) -> Option<String> {
    for mon in outputs {
        if mon.focused {
            return Some(mon.name.clone());
        }
    }

    None
}

#[derive(Deserialize)]

struct Window {
    fullscreen: bool,
    active: bool,
    title: String,
    output: String,
}
fn has_fullscreen(output: &String, windows: &Vec<Window>) -> bool {
    for window in windows {
        if window.output == *output && window.fullscreen {
            return true;
        }
    }
    false
}
fn active_window(windows: &Vec<Window>) -> Option<String> {
    for window in windows {
        if window.active {
            return Some(window.title.clone());
        }
    }

    None
}

impl Service for Compositor {
    fn new() -> Self {
        let outputs = amane::output("umbriel outputs --json");

        let outputs: Vec<Output> = serde_json::from_str(&outputs).unwrap();

        let monitors = outputs_to_string_vec(&outputs);
        let focused_monitor = get_focused_output(&outputs);

        Self {
            focused_monitor,
            has_fullscreen: Vec::new(),
            monitors,
            active_window: None,
        }
    }

    fn listen() {
        let lines = amane::lines("umbriel subscribe outputs,windows");

        for line in lines {
            let mut compositor = Self::write();

            let data: Value = serde_json::from_str(&line).unwrap();

            if data["event"] == "outputs" {
                let outputs: Vec<Output> = serde_json::from_value(data["data"].clone()).unwrap();

                let monitors = outputs_to_string_vec(&outputs);
                let focused_monitor = get_focused_output(&outputs);

                compositor.monitors = monitors;
                compositor.focused_monitor = focused_monitor;
            } else if data["event"] == "windows" {
                let windows: Vec<Window> = serde_json::from_value(data["data"].clone()).unwrap();

                let mut fullscreen = Vec::new();

                for monitor in &compositor.monitors {
                    if has_fullscreen(&monitor, &windows) {
                        fullscreen.push(monitor.clone());
                    }
                }

                compositor.active_window = active_window(&windows);
                compositor.has_fullscreen = fullscreen;
            }
        }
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
