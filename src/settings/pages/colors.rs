use amane::Service;

use crate::{
    settings::{choice, color_field},
    theme::ThemeService,
};

use super::super::page::Page;

pub fn build(page: &mut Page) {
    let mut schemes: Vec<(&str, &str)> = vec![("Auto", "auto")];

    let all_schemes = &ThemeService::read().color_schemes;

    for key in all_schemes.keys() {
        schemes.push((key, key))
    }

    choice::add(
        page,
        "color_scheme",
        "Color Scheme",
        "Color Scheme to use throughout kouyouSH. Select auto to generate according to selected Auto-type",
        schemes,
    );

    choice::add(
        page,
        "auto_type",
        "Auto-type",
        "If auto should follow color or wallpaper",
        vec![("Wallpaper", "wallpaper"), ("Color", "color")],
    );

    color_field::add(
        page,
        "from_color",
        "Accent Color",
        "Color to use if Auto-type is set to Color",
    );
}
