use amane::{Center, Justify::SpaceBetween, Network, Row, Service, Size::Parent, Text, Widget};

use crate::theme::Theme;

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

    items.push(Box::new(Text::new(icon).color(color).size(14.0)));
    items.push(Box::new(Text::new(text).color(theme.text).size(14.0)));

    Row::new(items)
        .height(Parent)
        .align(Center)
        .gap(8.0)
        .justify(SpaceBetween)
}

// TODO: Add popup panel to connect to nearby wifis? Or handle through controlpanel
