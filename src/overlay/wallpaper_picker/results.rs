use std::{fs, io, path::PathBuf};

use amane::Service;

use crate::{
    paths,
    services::wallpaper::{Entry, Kind},
    settings::state::{Page, Settings},
};

pub fn wallpapers() -> Vec<Entry> {
    let mut found = Vec::new();
    let settings = Settings::read();
    // parent dir to walk
    let wallpaper_path = paths::home_dir().join(PathBuf::from(
        settings.get(&Page::Wallpaper, "path_from_home"),
    ));
    let animated_subpath_name = settings.get(&Page::Wallpaper, "animated_subpath");

    match read_dir(&wallpaper_path, animated_subpath_name) {
        Ok(entries) => found = entries,
        Err(err) => println!("{}", err.to_string()),
    }

    found.sort();

    found
}

fn read_dir(dir: &PathBuf, anim: &str) -> io::Result<Vec<Entry>> {
    let mut entries = Vec::new();

    if dir.is_dir() {
        let dirname = dir.file_name().unwrap().to_str().unwrap();

        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.is_dir() {
                let mut e = read_dir(&path, anim)?;
                entries.append(&mut e);
            }

            if !is_supported(&path) {
                continue;
            }

            let kind = if dirname.contains(anim) {
                Kind::Animated
            } else {
                Kind::Static
            };

            entries.push(Entry { path, kind });
        }
    }

    Ok(entries)
}

fn is_supported(file: &PathBuf) -> bool {
    let supported_extentions = ["jpg", "jpeg", "png"];

    let ext = file.extension();

    if let Some(ext) = ext {
        if let Some(ext) = ext.to_str() {
            if supported_extentions.contains(&ext) {
                return true;
            }
        }
    }

    false
}
