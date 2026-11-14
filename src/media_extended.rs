/*
* Extended media service to allow changing volume per player via playerctl
*/

use std::time::Duration;

use amane::{Media, MediaPlayer, Service};

pub struct MediaExtended {
    current_album: String,
}

impl Service for MediaExtended {
    fn new() -> Self {
        Self {
            current_album: String::from(""),
        }
    }

    fn interval() -> std::time::Duration {
        Duration::from_secs(1)
    }

    fn update(&mut self) -> bool {
        if let Some(player) = Media::read().active() {
            let new = Self::get_album(player);

            if self.current_album != new {
                self.current_album = new;
                return true;
            }
        }

        false
    }
}

impl MediaExtended {
    pub fn current_album(&self) -> &str {
        &self.current_album
    }

    pub fn get_volume(player: &MediaPlayer) -> f32 {
        let cmd = format!("playerctl volume -p {}", Self::get_name(player));

        amane::output(&cmd).parse().unwrap_or(0.0)
    }

    pub fn set_volume(player: &MediaPlayer, vol: f32) {
        let cmd = format!(
            "playerctl volume {} -p {}",
            vol.clamp(0.0, 1.0),
            Self::get_name(player)
        );

        amane::spawn(&cmd);
    }

    pub fn set_pos(player: &MediaPlayer, pos: u64) {
        let cmd = format!("playerctl position {} -p {}", pos, Self::get_name(player));

        amane::spawn(&cmd);
    }

    pub fn get_album(player: &MediaPlayer) -> String {
        let cmd = format!(
            "playerctl metadata xesam:album -p {}",
            Self::get_name(player)
        );

        amane::output(&cmd)
    }

    fn get_name(player: &MediaPlayer) -> &str {
        // 4th element of name split by '.' is the one playerctl wants
        player.name().split('.').nth(3).unwrap_or("")
    }
}
