use amane::{Center, End, Row, Service, Size::Parent, Widget, children};

use crate::{
    bar::{
        audio,
        commons::{label, separator},
        network,
    },
    clock::Clock,
    theme::Theme,
};

pub fn view(theme: &Theme, width: f32) -> Row {
    let mut items: Vec<Box<dyn Widget>> = Vec::new();
    items.push(Box::new(separator(theme, -1)));
    items.push(Box::new(separator(theme, 0)));
    items.push(Box::new(network::view(theme)));
    items.push(Box::new(separator(theme, 0)));
    items.push(Box::new(audio::view(theme)));
    items.push(Box::new(separator(theme, 0)));
    items.push(Box::new(separator(theme, 0)));
    items.push(Box::new(clock(theme)));
    items.push(Box::new(separator(theme, 1)));

    Row::new(items)
        .width(width)
        .height(Parent)
        .gap(2.0)
        .justify(End)
        .align(Center)
}

fn clock(theme: &Theme) -> Row {
    let clock = Clock::read();

    Row::new(children![label(&clock.time, theme.text)])
}
