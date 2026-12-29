use core::fmt;
use std::{collections::HashMap, fs, path::PathBuf};

use amane::Service;
use serde::{Deserialize, Serialize};

use crate::{
    paths::{self, home_dir},
    services::compositor,
    theme,
};

#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
pub enum Page {
    Audio,
    Colors,
    Launcher,
    Wallpaper,
    Weather,
    About,
}

impl fmt::Display for Page {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

pub struct Settings {
    values: Vec<Category>,
    draft: Vec<Category>,
}

impl Service for Settings {
    fn new() -> Self {
        let mut values = defaults();

        let saved = fs::read_to_string(path()).unwrap_or_default();

        let saved: Vec<Category> = serde_json::from_str(&saved).unwrap_or_default();

        for category in saved {
            let Some(u) = values.iter().position(|cat| cat.page == category.page) else {
                continue;
            };

            let c = &mut values[u];

            for key in category.values.keys() {
                let Some(val) = category.values.get(key) else {
                    continue;
                };

                if let Some(slot) = c.values.get_mut(key) {
                    *slot = val.to_string();
                }
            }
        }

        // let sel = match values.first() {
        //     Some(c) => Some(c.name.clone()),
        //     None => None,
        // };

        Self {
            draft: values.clone(),
            values,
        }
    }
}

impl Settings {
    pub fn get_categories(&self) -> &Vec<Category> {
        &self.values
    }

    pub fn find_category_index(&self, page: &Page) -> Option<usize> {
        let categories = self.get_categories();
        let Some(u) = categories.iter().position(|cat| cat.page == *page) else {
            return None;
        };
        Some(u)
    }

    pub fn get(&self, page: &Page, key: &str) -> &str {
        let Some(u) = self.find_category_index(page) else {
            return "";
        };

        self.values[u].get(key)
    }

    pub fn flag(&self, page: &Page, key: &str) -> bool {
        let Some(u) = self.find_category_index(page) else {
            return false;
        };

        self.values[u].flag(key)
    }

    pub fn number(&self, page: &Page, key: &str) -> f32 {
        let Some(u) = self.find_category_index(page) else {
            return 0.0;
        };
        self.values[u].number(key)
    }

    // what the settings window shows, applied or not
    pub fn staged(&self, page: &Page, key: &str) -> &str {
        let Some(u) = self.find_category_index(page) else {
            return "";
        };

        self.draft[u].get(key)
    }

    pub fn staged_flag(&self, page: &Page, key: &str) -> bool {
        let Some(u) = self.find_category_index(page) else {
            return false;
        };

        self.draft[u].flag(key)
    }

    pub fn staged_number(&self, page: &Page, key: &str) -> f32 {
        let Some(u) = self.find_category_index(page) else {
            return 0.0;
        };

        self.draft[u].number(key)
    }

    // whether the draft holds something the shell doesn't use yet
    pub fn changed(&self) -> bool {
        self.draft != self.values
    }

    // into the draft only, applied later
    pub fn stage(page: &Page, key: &str, value: impl ToString) {
        let mut settings = Self::write();

        let value = value.to_string();

        let Some(u) = settings.find_category_index(page) else {
            return;
        };

        settings.draft[u].set(key, &value);
    }

    pub fn stage_toggle(page: &Page, key: &str) {
        let on = Self::read().staged_flag(page, key);

        Self::stage(page, key, !on);
    }

    // every setting back to its default, still to be applied
    pub fn stage_defaults() {
        let mut settings = Self::write();

        settings.draft = defaults();
    }

    // straight to the shell and the file, for switches outside the settings window
    pub fn set(page: &Page, key: &str, value: impl ToString) {
        let mut settings = Self::write();

        let value = value.to_string();

        let Some(u) = settings.find_category_index(page) else {
            return;
        };

        settings.values[u].set(key, &value);
        settings.draft[u].set(key, &value);

        settings.save();
    }

    pub fn apply() {
        let mut settings = Self::write();

        settings.values = settings.draft.clone();

        settings.save();
    }

    // the draft starts over from what the shell uses
    pub fn discard() {
        let mut settings = Self::write();

        settings.draft = settings.values.clone();
    }

    // losing the file only means the next start uses the defaults
    fn save(&self) {
        let text = serde_json::to_string_pretty(&self.values).unwrap_or(String::from("{}"));

        let path = path();

        let folder = path.parent().expect("failed to find the state folder");

        let _ = fs::create_dir_all(folder);
        let _ = fs::write(&path, text);
    }
}

#[derive(Clone, Deserialize, Serialize, PartialEq)]
pub struct Category {
    pub page: Page,
    values: HashMap<String, String>,
}

impl Category {
    pub fn get(&self, key: &str) -> &str {
        self.values
            .get(key)
            .expect(&format!("failed to find setting: unknown key {key}"))
    }

    pub fn flag(&self, key: &str) -> bool {
        self.get(key) == "true"
    }

    pub fn number(&self, key: &str) -> f32 {
        self.get(key).parse().unwrap_or(1.0)
    }

    pub fn set(&mut self, key: &str, val: &str) {
        self.values.insert(key.to_string(), val.to_string());
    }
}

fn defaults() -> Vec<Category> {
    let mut v = Vec::new();

    let mut audio = HashMap::new();

    audio.insert(String::from("speaker_sink"), String::from("@DEFAULT_SINK@"));
    audio.insert(
        String::from("headphone_sink"),
        String::from("@DEFAULT_SINK@"),
    );

    v.push(Category {
        page: Page::Audio,
        values: audio,
    });

    let mut colors = HashMap::new();

    colors.insert(String::from("color_scheme"), String::from("auto"));

    colors.insert(String::from("auto_type"), String::from("wallpaper"));

    colors.insert(String::from("from_color"), String::from("000000"));

    v.push(Category {
        page: Page::Colors,
        values: colors,
    });

    let mut launcher = HashMap::new();
    launcher.insert(
        String::from("monitor"),
        compositor::Compositor::read().monitors[0].clone(),
    );
    launcher.insert(String::from("current_monitor"), String::from("true"));
    launcher.insert(String::from("browser"), String::from("xdg-open"));

    v.push(Category {
        page: Page::Launcher,
        values: launcher,
    });

    let mut wallpaper = HashMap::new();

    wallpaper.insert(
        String::from("path_from_home"),
        String::from("Pictures/Wallpapers"),
    );
    wallpaper.insert(String::from("animated_subpath"), String::from("we"));

    v.push(Category {
        page: Page::Wallpaper,
        values: wallpaper,
    });

    let mut weather = HashMap::new();
    weather.insert(String::from("latitude"), String::from(""));
    weather.insert(String::from("longitude"), String::from(""));
    weather.insert(String::from("unit"), String::from(""));
    weather.insert(String::from("minutes"), String::from(""));
    v.push(Category {
        page: Page::Weather,
        values: weather,
    });
    v
}

fn path() -> PathBuf {
    paths::state_dir().join("settings")
}
