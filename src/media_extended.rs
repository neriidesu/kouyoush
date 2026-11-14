/*
* Extended media service to allow changing volume per player via playerctl
*/

use std::{fmt, time::Duration};

use amane::{Media, MediaPlayer, Service};

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum LoopState {
    None,
    Playlist,
    Track,
}

impl fmt::Display for LoopState {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

pub struct MediaExtended {
    current_album: String,
    shuffle: bool,
    loop_state: LoopState,
}

impl Service for MediaExtended {
    fn new() -> Self {
        let o = amane::output("playerctl shuffle");

        let shuffle = if o.to_lowercase() == "on" {
            true
        } else {
            false
        };

        let o = amane::output("playerctl loop");

        let loop_state = match o.to_lowercase().as_str() {
            "playlist" => LoopState::Playlist,
            "track" => LoopState::Track,
            _ => LoopState::None,
        };

        Self {
            current_album: String::from(""),
            shuffle,
            loop_state,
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

            let o = amane::output(&format!("playerctl shuffle -p {}", Self::get_name(player)));

            let shuffle = if o.to_lowercase() == "on" {
                true
            } else {
                false
            };

            if self.shuffle != shuffle {
                self.shuffle = shuffle;
                return true;
            }

            let o = amane::output("playerctl loop");

            let loop_state = match o.to_lowercase().as_str() {
                "playlist" => LoopState::Playlist,
                "track" => LoopState::Track,
                _ => LoopState::None,
            };

            if self.loop_state != loop_state {
                self.loop_state = loop_state;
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

    pub fn shuffle(&self) -> bool {
        self.shuffle
    }

    pub fn loop_state(&self) -> LoopState {
        self.loop_state
    }

    pub fn toggle_shuffle() {
        if let Some(player) = Media::read().active() {
            amane::output(&format!(
                "playerctl shuffle toggle -p {}",
                Self::get_name(player)
            ));
        }
    }

    pub fn next_loop_state() {
        if let Some(player) = Media::read().active() {
            let state = match MediaExtended::read().loop_state() {
                LoopState::None => LoopState::Playlist,
                LoopState::Playlist => LoopState::Track,
                LoopState::Track => LoopState::None,
            };

            amane::output(&format!(
                "playerctl loop {} -p {}",
                state,
                Self::get_name(player)
            ));
        }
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
