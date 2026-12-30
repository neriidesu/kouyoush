use amane::Service;

use crate::{
    services::compositor::Compositor,
    settings::{choice, field, switch},
};

use super::super::page::Page;

pub fn build(page: &mut Page) {
    let compositor = Compositor::read();
    let monitors: Vec<(&str, &str)> = compositor
        .monitors
        .iter()
        .map(|mon| (mon.as_str(), mon.as_str()))
        .collect();
    choice::add(
        page,
        "monitor",
        "Main monitor",
        "Monitor which launcher and wallpaper picker displays on",
        monitors,
    );

    switch::add(
        page,
        "current_monitor",
        "Use Current Monitor",
        "Uses the current monitor instead of the one chosen above",
    );

    page.end_group();

    field::add(
        page,
        "browser",
        "Browser command",
        "What browser to use for commands such as >neko",
    );
    switch::add(
        page,
        "launcher_descriptions",
        "Launcher Descriptions",
        "Whether to show descriptions in the launcher or not",
    );
}
