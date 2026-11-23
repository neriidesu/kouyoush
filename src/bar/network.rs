use amane::{Center, Network, Row, Service, Size::Parent, Text, Widget};

use crate::{fonts, theme::Theme};

pub fn view(theme: &Theme) -> Row {
    let network = Network::read();

    let mut items: Vec<Box<dyn Widget>> = Vec::new();

    let (icon, text, color) = match network.link() {
        amane::Link::Offline => (String::from("󰲜"), String::from("offline"), theme.status_err),
        amane::Link::Wired => (String::from("󰲝"), String::from("wired"), theme.purple),
        amane::Link::Wifi => (
            String::from("󰖩"),
            format!("{}", network.ssid()),
            theme.purple,
        ),
        amane::Link::Other => (String::from("󰖩"), String::from("connected"), theme.purple),
    };

    items.push(Box::new(Text::new(icon).color(color).size(fonts::SIZE)));
    items.push(Box::new(
        Text::new(text).color(theme.text).size(fonts::SIZE),
    ));

    Row::new(items).height(Parent).align(Center).gap(8.0)
}

// TODO: Add popup panel to connect to nearby wifis? Or handle through controlpanel
