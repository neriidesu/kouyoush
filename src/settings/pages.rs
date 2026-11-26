mod about;
mod audio;
mod colors;
mod launcher;
mod wallpaper;
mod weather;

use super::Page as Shown;
use super::page::Page;

// fills the page with the shown page's groups
pub fn build(shown: Shown, page: &mut Page) {
    match shown {
        Shown::Audio => audio::build(page),
        Shown::Colors => colors::build(page),
        Shown::Launcher => launcher::build(page),
        Shown::Wallpaper => wallpaper::build(page),
        Shown::Weather => weather::build(page),
        Shown::About => about::build(page),
    }
}
