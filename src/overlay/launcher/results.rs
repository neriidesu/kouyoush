use amane::{Apps, Service};
use evalexpr::eval;
use regex::Regex;
use serde_json::Value;

use crate::settings::state::{Page, Settings};

const COMMAND_PREFIX: &str = ">";

pub enum Kind {
    // its place in Apps::list()
    App(usize),

    // generate neko
    Neko,

    Equation,

    // open settings
    Settings,
}

pub struct Entry {
    pub name: String,

    // an app's description, shown under its name when turned on
    pub description: Option<String>,

    // a nerd font glyph, for entries that have no app icon
    pub glyph: Option<&'static str>,

    pub kind: Kind,
}

pub fn empty_text(query: &str) -> &'static str {
    if query.starts_with(COMMAND_PREFIX) {
        return "No commands found";
    }

    "No applications found"
}

pub fn find(query: &str) -> Vec<Entry> {
    if is_math_expression(query) {
        return expr(query);
    }

    if let Some(search) = query.strip_prefix(COMMAND_PREFIX) {
        return commands(&search.trim().to_lowercase());
    }

    apps(&query.trim().to_lowercase())
}

// already sorted by name, so only the filter is left
fn apps(search: &str) -> Vec<Entry> {
    let apps = Apps::read();

    let described = Settings::read().flag(&Page::Launcher, "launcher_descriptions");

    let mut found = Vec::new();

    for (index, app) in apps.list().iter().enumerate() {
        if !app.name().to_lowercase().contains(search) {
            continue;
        }

        let description = if described {
            app.description().map(String::from)
        } else {
            None
        };

        found.push(Entry {
            name: String::from(app.name()),
            description,
            glyph: None,
            kind: Kind::App(index),
        });
    }

    found
}

fn commands(search: &str) -> Vec<Entry> {
    let all = [
        ("Neko", "\u{eeed}", "command_neko", Kind::Neko),
        ("Settings", "\u{f0493}", "command_settings", Kind::Settings),
    ];

    let mut found = Vec::new();

    for (name, glyph, _key, kind) in all {
        if !name.to_lowercase().contains(search) {
            continue;
        }

        found.push(Entry {
            name: String::from(name),
            description: None,
            glyph: Some(glyph),
            kind,
        });
    }

    found
}

fn expr(expression: &str) -> Vec<Entry> {
    let res = eval(expression);

    let result = match res {
        Ok(ref r) => r.to_string(),
        Err(_) => String::from("Math Error"),
    };

    let description = match res {
        Ok(_) => None,
        Err(ref err) => Some(err.to_string()),
    };

    vec![Entry {
        name: result,
        description: description,
        glyph: Some("\u{f00ec}"),
        kind: Kind::Equation,
    }]
}

pub fn launch_app(index: usize) {
    let apps = Apps::read();
    let Some(app) = apps.list().get(index) else {
        return;
    };
    app.launch();
}

pub fn neko() {
    let o = amane::output("curl https://nekos.moe/api/v1/random/image?nsfw=false");

    let json: Value = serde_json::from_str(&o).unwrap();

    let id: String = (&json["images"][0]["id"]).to_string();

    amane::spawn(&format!("zen-browser https://nekos.moe/image/{id}"));
}

fn is_math_expression(expr: &str) -> bool {
    // Allow: digits, operators, parentheses, decimal points,
    // whitespace, letters (for functions), commas, and colons.
    let allowed = Regex::new(r"^[\d\s+\-*/:().%^a-zA-Z,]+$").unwrap();

    if !allowed.is_match(expr) {
        return false;
    }

    // Must contain at least one operator OR a function call.
    let has_operator = Regex::new(r"[+\-*/%^]").unwrap();
    let has_function = Regex::new(r"[a-zA-Z]\s*\(").unwrap();

    if !has_operator.is_match(expr) && !has_function.is_match(expr) {
        return false;
    }

    // Reject expressions ending with an operator.
    let ends_with_operator = Regex::new(r"[+\-*/%^]\s*$").unwrap();

    if ends_with_operator.is_match(expr) {
        return false;
    }

    // Reject expressions containing only letters and whitespace.
    let only_letters = Regex::new(r"^[a-zA-Z\s]+$").unwrap();

    if only_letters.is_match(expr) {
        return false;
    }

    true
}
