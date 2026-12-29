use super::super::page::Page;
use super::super::{field, switch};

pub fn build(page: &mut Page) {
    field::add(
        page,
        "path_from_home",
        "Wallpaper directory",
        "Folder scanned by the wallpaper picker and shuffle timer, from $HOME",
    );

    field::add(
        page,
        "animated_subpath",
        "Animated Wallpaper Subfolder",
        "Subfolder in wallpaper directory where animated previews live",
    );

    page.end_group();
}
