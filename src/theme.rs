mod scheme;

use amane::Color;

use scheme::{KOUYOU, Scheme};

pub struct Theme {
    pub light: bool,
    pub background: Color,
    pub surface: Color,                   // md3 surface container
    pub surface_container_highest: Color, //md3 surface container highest
    pub surface_variant: Color,

    pub primary: Color,
    pub on_primary: Color,
    pub inverse_primary: Color,
    pub secondary: Color,
    pub tertiary: Color,

    pub text: Color,           // md3 on_surface
    pub secondary_text: Color, // md3 on_surface_variant

    pub status_ok: Color,
    pub status_pending: Color,
    pub status_err: Color,

    pub grey_0: Color,
    pub grey_1: Color,
    pub grey_2: Color,
    pub red: Color,
    pub yellow: Color,
    pub green: Color,
    pub blue: Color,
    pub purple: Color,
    pub aqua: Color,
    pub orange: Color,
}

pub fn alpha(color: &Color, alpha: f32) -> Color {
    let r = color.red();
    let g = color.green();
    let b = color.blue();
    let a = (alpha.clamp(0.0, 1.0) * 255.0) as u8;

    Color::rgba(r, g, b, a)
}

pub fn current() -> Theme {
    // TODO: read matugen theme

    fixed(&KOUYOU)
}

fn fixed(scheme: &Scheme) -> Theme {
    Theme {
        light: false,
        background: scheme.background,
        surface: scheme.surface,
        surface_container_highest: scheme.surface_container_highest,
        surface_variant: scheme.surface_variant,
        primary: scheme.primary,
        on_primary: scheme.on_primary,
        inverse_primary: scheme.inverse_primary,
        secondary: scheme.secondary,
        tertiary: scheme.tertiary,
        text: scheme.text,
        secondary_text: scheme.secondary_text,
        status_ok: scheme.status_ok,
        status_pending: scheme.status_pending,
        status_err: scheme.status_err,
        grey_0: scheme.grey_0,
        grey_1: scheme.grey_1,
        grey_2: scheme.grey_2,
        red: scheme.red,
        yellow: scheme.yellow,
        green: scheme.green,
        blue: scheme.blue,
        purple: scheme.purple,
        aqua: scheme.aqua,
        orange: scheme.orange,
    }
}
