use amane::{
    Center, Column, Justify::SpaceBetween, Rectangle, Row, ScrollArea, Service, Size::Parent,
    Start, Text, Weight, Widget, children,
};
use time::{Date, format_description};

use crate::{
    fonts,
    overlay::control_center::{CARD_PADDING, CARD_RADIUS},
    services::{clock::Clock, weather::Weather},
    theme::Theme,
    widgets::separator::separator,
};

pub fn view(theme: &Theme, width: f32, height: f32) -> Rectangle {
    let weather = Weather::read();

    let child = Column::new(children![
        title_row(&weather, theme),
        today(&weather, theme)
    ]);

    Rectangle::new()
        .width(width)
        .height(height)
        .fill(theme.surface)
        .radius(CARD_RADIUS)
        .padding(CARD_PADDING)
        .child(child)
}

fn title_row(weather: &Weather, theme: &Theme) -> Row {
    let title = Text::new("Weather")
        .size(15.0)
        .font(fonts::BODY)
        .weight(Weight::SemiBold)
        .color(theme.text);

    let time = Text::new(format!(
        "fetched at {}",
        &weather.data.current_weather.hours_minutes()
    ))
    .size(8.0)
    .font(fonts::BODY)
    .color(theme.secondary_text);

    Row::new(children![title, time])
        .justify(SpaceBetween)
        .align(Center)
        .width(Parent)
        .height(30.0)
}

fn today(weather: &Weather, theme: &Theme) -> Column {
    let mut items: Vec<Box<dyn Widget>> = Vec::new();
    let color = match weather.data.current_weather.wind_speed() {
        32.7.. => theme.red,
        24.5.. => theme.orange,
        13.9.. => theme.yellow,
        8.0.. => theme.status_pending,
        3.4.. => theme.status_ok,
        _ => theme.text,
    };

    let wind = Row::new(children![
        Text::new(format!(
            " {:.1} m/s {}",
            weather.data.current_weather.wind_speed(),
            weather.data.current_weather.wind_direction()
        ))
        .color(color)
        .size(fonts::SIZE)
    ]);

    let (icon, color) = weather.data.current_weather.parse_wmo();

    let icon = Text::new(icon).color(color).size(24.0);
    let temperature = Text::new(weather.data.current_weather.temperature())
        .size(24.0)
        .color(theme.text);

    items.push(Box::new(Row::new(children![icon, temperature]).gap(10.0)));
    items.push(Box::new(wind));
    items.push(Box::new(separator(false).fill(theme.primary)));
    items.push(Box::new(days(weather, theme)));

    Column::new(items).align(Center).width(Parent).gap(10.0)
}

fn days(weather: &Weather, theme: &Theme) -> ScrollArea {
    let mut items: Vec<Box<dyn Widget>> = Vec::new();

    for (pos, _) in weather.data.daily.time.iter().enumerate() {
        items.push(Box::new(day(pos, weather, theme)));
    }

    ScrollArea::new("weather", Column::new(items).gap(4.0))
}

fn day(day: usize, weather: &Weather, theme: &Theme) -> Rectangle {
    let (date, (min_temp, max_temp), (wmo_icon, wmo_color), sunrise, sunset) =
        weather.data.daily.day(day);
    let mut items: Vec<Box<dyn Widget>> = Vec::new();

    let format = format_description::parse_borrowed::<3>("[year]-[month]-[day]").unwrap();
    let date: Date = Date::parse(&date, &format).unwrap();
    let title = Clock::format_jp_short_weekday(date.weekday());

    let title = if day == 0 {
        String::from("今日")
    } else if day == 1 {
        String::from("明日")
    } else {
        title
    };

    items.push(Box::new(
        Rectangle::new()
            .width(40.0)
            .height(Parent)
            .child(
                Text::new(title)
                    .color(theme.text)
                    .size(20.0)
                    .font(fonts::JP),
            )
            .align_child(Start, Center),
    ));
    items.push(Box::new(Text::new(wmo_icon).color(wmo_color).size(24.0)));
    items.push(Box::new(
        Column::new(children![
            Text::new(format!(r"{: >5} ", max_temp)).color(theme.red),
            Text::new(format!(r"{: >5} ", min_temp)).color(theme.blue),
        ])
        .gap(4.0),
    ));
    items.push(Box::new(
        Column::new(children![
            Text::new(format!(" {}", sunrise)).color(theme.orange),
            Text::new(format!(" {}", sunset)).color(theme.purple)
        ])
        .gap(4.0),
    ));

    Rectangle::new()
        .width(Parent)
        .height(60.0)
        .fill(theme.surface_container_highest)
        .radius(4.0)
        .padding(8.0)
        .child(
            Row::new(items)
                .width(Parent)
                .height(Parent)
                .justify(SpaceBetween)
                .align(Center)
                .gap(4.0),
        )
}
