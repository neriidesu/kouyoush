use std::{env, path::PathBuf};

pub fn config_dir() -> PathBuf {
    resolve("config", &|key| std::env::var_os(key))
}
pub fn state_dir() -> PathBuf {
    resolve("state", &|key| std::env::var_os(key))
}
pub fn cache_dir() -> PathBuf {
    resolve("cache", &|key| std::env::var_os(key))
}
pub fn home_dir() -> PathBuf {
    env::home_dir().unwrap()
}

fn resolve(kind: &str, env: &impl Fn(&str) -> Option<std::ffi::OsString>) -> PathBuf {
    let absolute = |key| {
        env(key)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    if kind == "config"
        && let Some(path) = absolute("KOUYOU_CONFIG_DIR")
    {
        return path;
    }
    let (key, fallback) = match kind {
        "config" => ("XDG_CONFIG_HOME", ".config"),
        "state" => ("XDG_STATE_HOME", ".local/state"),
        _ => ("XDG_CACHE_HOME", ".cache"),
    };
    absolute(key)
        .unwrap_or_else(|| PathBuf::from(env("HOME").expect("HOME must be set")).join(fallback))
        .join("kouyouSH")
}
