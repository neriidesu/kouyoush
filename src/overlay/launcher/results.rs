use amane::{Apps, Service};

const COMMAND_PREFIX: &str = ">";

pub enum Kind {
    // its place in Apps::list()
    App(usize),

    // generate neko
    Neko,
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
    if let Some(search) = query.strip_prefix(COMMAND_PREFIX) {
        return commands(&search.trim().to_lowercase());
    }

    apps(&query.trim().to_lowercase())
}

// already sorted by name, so only the filter is left
// TODO: aditionally sort by usage
fn apps(search: &str) -> Vec<Entry> {
    let apps = Apps::read();

    // let described = Settings::read().flag("launcher_descriptions");
    let described = true;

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
    let all = [("Neko", "\u{f0493}", "command_neko", Kind::Neko)];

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

// fn clipboard(search: &str) -> Vec<Entry> {

// }

pub fn launch_app(index: usize) {
    let apps = Apps::read();
    let Some(app) = apps.list().get(index) else {
        return;
    };
    app.launch();
}
