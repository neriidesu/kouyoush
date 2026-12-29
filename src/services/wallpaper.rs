use std::{
    fs::{self, File},
    path::PathBuf,
};

use amane::Service;

use crate::{
    paths,
    services::compositor::Compositor,
    settings::state::{Page, Settings},
};

// the wallpaper picker writes the chosen file here, joined to shell state dir
const SELECTION: &str = "wallpaper";

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Static,
    Animated,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Entry {
    pub kind: Kind,
    pub path: PathBuf,
}

pub struct Wallpaper {
    pub chosen: Entry,
}

impl Service for Wallpaper {
    fn new() -> Self {
        let entry = read_selection();
        start_wallpaper(&entry);

        Self { chosen: entry }
    }

    fn listen() {
        let sel = selection_file();
        let sel = sel.to_str().unwrap_or("");

        let changes = amane::watch_file(sel);

        for _ in changes {
            let entry = read_selection();

            if entry == Self::read().chosen {
                continue;
            }

            Self::write().chosen = entry;
            apply_wallpaper();
        }
    }
}

fn start_wallpaper(entry: &Entry) {
    let path = if entry.kind == Kind::Static {
        &entry.path
    } else {
        let wallpaper_engine_path =
            paths::home_dir().join(".local/share/Steam/steamapps/workshop/content/431960/");

        if let Some(name) = entry.path.file_stem() {
            &wallpaper_engine_path.join(name)
        } else {
            &entry.path
        }
    };

    if let Some(path) = path.to_str() {
        amane::spawn(&format!("skwd-paper-v2 apply '*' {} --replace-all", path));
    }
}

fn apply_wallpaper() {
    let entry = &Wallpaper::read().chosen;
    let settings = Settings::read();

    if let Some(preview) = entry.path.to_str() {
        let path = if entry.kind == Kind::Static {
            &entry.path
        } else {
            let wallpaper_engine_path =
                paths::home_dir().join(".local/share/Steam/steamapps/workshop/content/431960/");

            if let Some(name) = entry.path.file_stem() {
                &wallpaper_engine_path.join(name)
            } else {
                &entry.path
            }
        };

        if let Some(path) = path.to_str() {
            Compositor::notify("Wallpaper changed", "", Some(&entry.path));

            amane::spawn(&format!("skwd-paper-v2 apply '*' {} --replace-all", path));
            amane::spawn(&format!(
                "magick {preview} /usr/share/sddm/themes/nerii-shell/Assets/wallpaper.png"
            ));

            if settings.get(&Page::Colors, "color_scheme") == "auto"
                && settings.get(&Page::Colors, "auto_type") == "wallpaper"
            {
                amane::spawn(&format!("matugen image {preview} --source-color-index 0"));
            }
        }
    }
}

pub fn run_matugen() {
    let entry = &Wallpaper::read().chosen;
    if let Some(preview) = entry.path.to_str() {
        amane::spawn(&format!("matugen image {preview} --source-color-index 0"));
    }
}

pub fn choose(entry: &Entry) {
    let path = entry.path.to_str().expect("failed to stringify path");

    let formatted = format!("{:?};;{}", entry.kind, path);

    if !selection_file().exists() {
        fs::create_dir_all(paths::state_dir()).expect("failed to create dir");
        File::create(selection_file()).expect("failed to create file");
    }

    fs::write(selection_file(), formatted).expect("failed to write wallpaper selection");
}

fn selection_file() -> PathBuf {
    paths::state_dir().join(SELECTION)
}

// the file holds a entry according to the format kind;;path
fn read_selection() -> Entry {
    let text = fs::read_to_string(selection_file()).unwrap_or_default();
    let text = text.trim();

    let text: Vec<&str> = text.split(";;").collect();

    let kind = text[0].to_uppercase();
    let path = PathBuf::from(text[1]);

    let kind = match kind.as_str() {
        "ANIMATED" => Kind::Animated,
        _ => Kind::Static,
    };

    Entry { kind, path }
}
