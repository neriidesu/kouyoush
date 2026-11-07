mod theme;

use amane::{App, Full, Layer, LayerWindow, Parent, Rectangle, Text, Vertical, Zone};

fn main() {
    App::new().window(view).run();
}

fn view() -> LayerWindow {
    let theme = theme::current();

    LayerWindow::new()
        .width(Full)
        .height(30.0)
        .anchor_vertical(Vertical::Top)
        .layer(Layer::Top)
        .space(Zone::Reserve)
        .namespace("kouyouSH-bar")
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .fill(theme.background)
                .child(Text::new("hello world").size(20.0).color(theme.text)),
        )
}
