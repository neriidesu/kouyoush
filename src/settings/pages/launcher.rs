use amane::Service;

use crate::{
    services::compositor::Compositor,
    settings::{choice, field},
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

    field::add(
        page,
        "browser",
        "Browser command",
        "What browser to use for commands such as >neko",
    );
}
// TODO: Add "open on current monitor" option
