pub mod control_center;
pub mod launcher;
mod panel;
mod popups;
mod region;
mod state;
pub mod tray;
pub mod wallpaper_picker;

use amane::{
    Canvas, Color, Horizontal, InputArea, Key, Keyboard, Layer, LayerWindow, Monitor, Path,
    Rectangle, Row, Service, Shape, Size::Parent, Stack, Vertical, Widget, Zone, children, shapes,
};

use crate::{
    bar,
    lockscreen::Curtain,
    services::{compositor::Compositor, wallpaper::Wallpaper},
    theme::{self, Theme},
};

pub use region::Region;
pub use state::Overlay;
pub struct PanelView {
    pub monitors: Option<Vec<String>>,
    pub container: PanelContainer,
    pub input: Region,
    pub reach: Region,
}

pub fn view(monitor: &Monitor) -> LayerWindow {
    let theme = theme::current();
    let overlay = Overlay::read();

    // immediatly read then drop to activate wallpaper on startup
    drop(Wallpaper::read());

    let screen = Region {
        x: 0.0,
        y: 0.0,
        width: monitor.width as f32,
        height: monitor.height as f32 - bar::reserved(),
    };

    let mut panels: Vec<PanelView> = Vec::new();

    if let Some(panel) = launcher::view(&overlay, &theme, screen) {
        panels.push(panel);
    }

    if let Some(panel) = wallpaper_picker::view(&overlay, &theme, screen) {
        panels.push(panel);
    }

    if let Some(panel) = control_center::view(&overlay, &theme, screen) {
        panels.push(panel);
    }

    if let Some(panel) = tray::view(&overlay, &theme, screen) {
        panels.push(panel);
    }

    if let Some(panel) = popups::view(&overlay, &theme, screen) {
        panels.push(panel);
    }

    let Some(first) = panels.first() else {
        return empty(screen);
    };

    /*
     * the launcher and a password field are typed into, so they take the
     * keyboard while open; the utility center takes it once clicked, for escape
     */
    let keyboard = if overlay.launcher.shown || overlay.wallpaper_picker.shown {
        Keyboard::Exclusive
    // } else if overlay.utility.shown {
    // Keyboard::OnDemand
    } else {
        Keyboard::None
    };

    let mut reach = first.reach;

    for panel in &panels {
        reach = reach.join(panel.reach);
    }

    let reach: Region = reach.within(screen).snapped();

    let mut panel_containers = Vec::new();
    let mut areas = Vec::new();

    for panel in panels {
        if let Some(mon) = panel.monitors {
            if mon.contains(&monitor.name) {
                areas.push(input_area(panel.input.within(reach)));

                panel_containers.push(panel.container);
            }
        }
    }

    let space = if Compositor::read().has_fullscreen.contains(&monitor.name) {
        Zone::Ignore
    } else {
        Zone::Respect
    };

    LayerWindow::new()
        .width(screen.width)
        .height(screen.height)
        .align_vertical(Vertical::Top)
        .align_horizontal(Horizontal::Left)
        .layer(Layer::Overlay)
        .space(space)
        .keyboard(keyboard)
        .on_key(key_pressed)
        .input_region(areas)
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .opacity(Curtain::read().items.value())
                .child(stack_containers(&theme, panel_containers)),
        )
}

// only one panel is out at a time, so only one of these acts on the key
fn key_pressed(key: Key) {
    launcher::key_pressed(key);
    wallpaper_picker::key_pressed(key);
}
fn input_area(region: Region) -> InputArea {
    InputArea {
        x: region.x as i32,
        y: region.y as i32,
        width: region.width as i32,
        height: region.height as i32,
    }
}

fn stack_containers(theme: &Theme, panel_containers: Vec<PanelContainer>) -> Stack {
    let mut layers: Vec<Box<dyn Widget>> = Vec::new();

    for container in panel_containers {
        let Some(content) = container.content else {
            continue;
        };

        let outer_corner_size = container.radius * 2.0;

        let left_outer_corner = Canvas::new()
            .width(outer_corner_size)
            .height(outer_corner_size)
            .shapes(shapes![
                Path::new()
                    .move_to(0.0, 0.0)
                    .arc(0.0, outer_corner_size, outer_corner_size, 0.0, 90.0)
                    .line_to(outer_corner_size, outer_corner_size)
                    .line_to(outer_corner_size, 0.0)
                    .close()
                    .fill(theme.background)
            ]);

        let right_outer_corner = Canvas::new()
            .width(outer_corner_size)
            .height(outer_corner_size)
            .shapes(shapes![
                Path::new()
                    .move_to(0.0, 0.0)
                    .line_to(outer_corner_size, 0.0)
                    .arc(
                        outer_corner_size,
                        outer_corner_size,
                        outer_corner_size,
                        0.0,
                        -90.0
                    )
                    .line_to(0.0, 0.0)
                    .close()
                    .fill(theme.background)
            ]);

        let content = Rectangle::new()
            .width(container.width)
            .height(Parent)
            .radius_bottom_left(container.radius)
            .radius_bottom_right(container.radius)
            .clip()
            .child(Stack::new(vec![content]).width(Parent).height(Parent));

        let holder = Rectangle::new()
            .width(container.width + outer_corner_size * 2.0)
            .height(container.height)
            .translate(container.x - outer_corner_size, container.y)
            .child(Row::new(children![
                left_outer_corner,
                content,
                right_outer_corner
            ]));

        layers.push(Box::new(holder));
    }

    Stack::new(layers).width(Parent).height(Parent)
}

fn empty(screen: Region) -> LayerWindow {
    LayerWindow::new()
        .width(screen.width)
        .height(screen.height)
        .align_vertical(Vertical::Top)
        .align_horizontal(Horizontal::Left)
        .layer(Layer::Overlay)
        .space(Zone::Respect)
        .click_through()
        .child(Stack::new(children![
            Rectangle::new()
                .width(1.0)
                .height(1.0)
                .fill(Color::rgba(0, 0, 0, 1)),
        ]))
}

pub struct PanelContainer {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    radius: f32,
    content: Option<Box<dyn Widget>>,
}

impl PanelContainer {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
            radius: 0.0,
            content: None,
        }
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;

        self
    }

    pub fn child(mut self, content: impl Widget + 'static) -> Self {
        self.content = Some(Box::new(content));

        self
    }
}
