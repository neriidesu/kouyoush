use amane::{Rectangle, Size::Parent};

pub fn separator(vertical: bool) -> Rectangle {
    if vertical {
        Rectangle::new()
            .width(1.0)
            .height(Parent)
            .radius(4.0)
            .opacity(0.5)
    } else {
        Rectangle::new()
            .width(Parent)
            .height(1.0)
            .radius(4.0)
            .opacity(0.5)
    }
}
