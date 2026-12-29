use amane::{Color, Padding, Rectangle, Row, Service, Start, Text, TextInput, children};

use crate::{settings, theme};

use super::page::Page;
use super::{Settings, row};

const MOST_WIDTH: f32 = 260.0;

// a typed setting; the text input is named after the key
pub fn add(page: &mut Page, key: &'static str, title: &str, detail: &str) {
    let p = page.page;

    let input = TextInput::new(key)
        .size(14.0)
        .color(page.theme.text)
        .on_change(move |text| Settings::stage(&p, key, text));

    let row = view(page, title, detail, input, key);

    page.row(row::TALL_HEIGHT, row);

    fill();
}

// any text input in a field, like the display name that isn't a setting
pub fn view(page: &Page, title: &str, detail: &str, input: TextInput, key: &str) -> Rectangle {
    let width = MOST_WIDTH.min(page.width * 0.42);

    let preview = Rectangle::new()
        .width(16.0)
        .height(16.0)
        .radius(2.0)
        .fill(get_preview_color(page.page, key));

    let input_with_hint = Row::new(children![
        Text::new("#").size(14.0).color(page.theme.primary),
        input
    ]);
    let row = Row::new(children![preview, input_with_hint]).gap(8.0);

    let field = Rectangle::new()
        .width(width)
        .height(row::CONTROL_HEIGHT)
        .radius(12.0)
        .fill(page.theme.surface_container_highest)
        .padding(Padding {
            top: 0.0,
            right: 12.0,
            bottom: 0.0,
            left: 12.0,
        })
        .align_child(Start, amane::Center)
        .child(row);

    row::view(
        page.theme,
        page.width,
        row::TALL_HEIGHT,
        title,
        detail,
        field,
        width,
    )
}

// every setting that is typed, which the fields are named after
const KEYS: [&str; 1] = ["colors:from_color"];

// the fields show the draft, not what was typed before it was thrown away
pub fn fill() {
    let settings = Settings::read();
    for e in KEYS {
        let Some((cat, key)) = e.split_once(':') else {
            continue;
        };

        let p = match cat {
            "colors" => super::state::Page::Colors,
            _ => super::state::Page::About,
        };

        TextInput::set_text(key, settings.staged(&p, key));
    }
}

fn get_preview_color(page: settings::state::Page, key: &str) -> Color {
    let settings = Settings::read();
    let written_color = settings.staged(&page, key);

    match theme::decode_hex(written_color) {
        Ok(rgb) => Color::rgb(rgb[0], rgb[1], rgb[2]),
        Err(_) => Color::TRANSPARENT,
    }
}
