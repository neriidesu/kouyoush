use amane::Service;

pub struct Bar {
    pub hovered: Option<String>,
}

impl Service for Bar {
    fn new() -> Self {
        Self { hovered: None }
    }
}

// remembers which control the pointer is on, for hover colors
pub fn hover(name: String, inside: bool) {
    let mut bar = Bar::write();

    if inside {
        bar.hovered = Some(name);
    } else if bar.hovered.as_ref() == Some(&name) {
        bar.hovered = None;
    }
}

pub fn hovered(bar: &Bar, name: &str) -> bool {
    bar.hovered.as_deref() == Some(name)
}

// where a hover color fades to: 1 while the pointer is on the control
pub fn fade_target(bar: &Bar, name: &str) -> f32 {
    if hovered(bar, name) { 1.0 } else { 0.0 }
}
