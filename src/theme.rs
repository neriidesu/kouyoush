mod scheme;

use std::{fs::File, io::Read};

use anyhow::Error;
use serde::{Deserialize, Serialize};

use amane::{Color, Service};

use scheme::{KOUYOU, Scheme};

use crate::paths::config_dir;

#[derive(Clone, PartialEq, Debug)]
pub struct Theme {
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

pub struct ThemeService {
    pub cached_theme: Option<Theme>,
}

impl Service for ThemeService {
    fn new() -> Self {
        Self { cached_theme: None }
    }
}

pub fn alpha(color: &Color, alpha: f32) -> Color {
    let r = color.red();
    let g = color.green();
    let b = color.blue();
    let a = (alpha.clamp(0.0, 1.0) * 255.0) as u8;

    Color::rgba(r, g, b, a)
}

pub fn current() -> Theme {
    let service = ThemeService::read();

    if let Some(theme) = &service.cached_theme {
        return theme.clone();
    }

    match read_colors() {
        Ok(t) => t,
        Err(_) => fixed(&KOUYOU),
    }
}

fn fixed(scheme: &Scheme) -> Theme {
    Theme {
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

#[derive(Serialize, Deserialize)]

struct MatugenTheme {
    pub background: String,
    pub surface: String,                   // md3 surface container
    pub surface_container_highest: String, //md3 surface container highest
    pub surface_variant: String,

    pub primary: String,
    pub on_primary: String,
    pub inverse_primary: String,
    pub secondary: String,
    pub tertiary: String,

    pub text: String,           // md3 on_surface
    pub secondary_text: String, // md3 on_surface_variant
}

impl MatugenTheme {
    pub fn build_theme(&self) -> Theme {
        let mut theme = fixed(&KOUYOU);

        theme.background = from_hex(self.background.clone());
        theme.surface = from_hex(self.surface.clone());
        theme.surface_container_highest = from_hex(self.surface_container_highest.clone());
        theme.surface_variant = from_hex(self.surface_variant.clone());
        theme.primary = from_hex(self.primary.clone());
        theme.on_primary = from_hex(self.on_primary.clone());
        theme.inverse_primary = from_hex(self.inverse_primary.clone());
        theme.secondary = from_hex(self.secondary.clone());
        theme.tertiary = from_hex(self.tertiary.clone());
        theme.text = from_hex(self.text.clone());
        theme.secondary_text = from_hex(self.secondary_text.clone());

        theme
    }
}

fn from_hex(hex: String) -> Color {
    let rgb = decode_hex(&hex).unwrap();

    Color::rgb(rgb[0], rgb[1], rgb[2])
}

pub fn decode_hex(s: &str) -> Result<Vec<u8>, String> {
    if s.len() != 6 {
        return Err("Color hex must have 6 characters".into());
    }

    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|e| e.to_string()))
        .collect()
}

pub fn reload(_arguments: &[String]) -> String {
    match read_colors() {
        Ok(t) => {
            ThemeService::write().cached_theme = Some(t);
            String::from("ok")
        }
        Err(err) => String::from(err.to_string()),
    }
}

fn read_colors() -> anyhow::Result<Theme> {
    let path = config_dir().join("matugen-colors.json");

    if path.exists() {
        let mut file = File::open(path)?;
        let mut contents = String::new();

        file.read_to_string(&mut contents)?;

        let t: MatugenTheme = serde_json::from_str(&contents)?;

        Ok(t.build_theme())
    } else {
        Err(Error::msg("No path"))
    }
}

/*
 * amount 0 gives first, 1 gives second; each channel is weighted by its
 * color's alpha, so mixing from transparent fades in instead of passing black
 */
pub fn mix(first: Color, second: Color, amount: f32) -> Color {
    let first_alpha = f32::from(first.alpha()) / 255.0;
    let second_alpha = f32::from(second.alpha()) / 255.0;

    let alpha = first_alpha + (second_alpha - first_alpha) * amount;

    if alpha == 0.0 {
        return Color::TRANSPARENT;
    }

    let blend = |from: u8, to: u8| {
        let from = f32::from(from) * first_alpha;
        let to = f32::from(to) * second_alpha;

        ((from + (to - from) * amount) / alpha).round() as u8
    };

    Color::rgba(
        blend(first.red(), second.red()),
        blend(first.green(), second.green()),
        blend(first.blue(), second.blue()),
        (alpha * 255.0).round() as u8,
    )
}
