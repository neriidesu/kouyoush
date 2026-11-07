use amane::{Center, Color, Row, Text, children};

use crate::theme::Theme;

pub fn label(text: &str, color: Color) -> Text {
    Text::new(text).size(14.0).color(color)
}
pub fn separator(theme: &Theme, direction: i8) -> Row {
    let mut text = "|";

    if direction < 0 {
        text = "[";
    } else if direction > 0 {
        text = "]";
    }

    Row::new(children![Text::new(text).size(14.0).color(theme.primary)])
        .width(16.0)
        .justify(Center)
}
