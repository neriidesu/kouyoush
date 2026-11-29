use amane::{Row, Service, Text, Widget};

use crate::{
    fonts::{self, JP},
    services::weather::Weather,
    theme::Theme,
};

pub fn view(theme: &Theme) -> Row {
    let weather = Weather::read();

    let mut items: Vec<Box<dyn Widget>> = Vec::new();

    items.push(Box::new(
        Text::new("外気温は")
            .color(theme.secondary_text)
            .size(fonts::SIZE)
            .font(JP),
    ));
    items.push(Box::new(
        Text::new(weather.data.current_weather.temperature())
            .color(theme.primary)
            .size(fonts::SIZE),
    ));
    items.push(Box::new(
        Text::new("です。")
            .color(theme.secondary_text)
            .size(fonts::SIZE)
            .font(JP),
    ));

    Row::new(items)
}
