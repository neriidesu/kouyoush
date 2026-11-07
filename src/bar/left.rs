use amane::{Center, End, Row, Size::Parent, Widget};

use crate::theme::Theme;

pub fn view(theme: &Theme, width: f32) -> Row {
    let mut items: Vec<Box<dyn Widget>> = Vec::new();

    Row::new(items)
        .width(width)
        .height(Parent)
        .gap(2.0)
        .justify(End)
        .align(Center)
}
