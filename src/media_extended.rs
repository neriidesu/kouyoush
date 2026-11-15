/*
* Extended media service to allow changing volume per player via playerctl
*/

use std::{fmt, time::Duration};

use amane::{Media, MediaPlayer, Service};

use crate::overlay::{Overlay, control_center::player};

#[derive(Copy, Clone, Debug, PartialEq, Default)]
pub enum LoopState {
    #[default]
    None,
    Playlist,
    Track,
}

impl fmt::Display for LoopState {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[derive(Default)]
pub struct MediaExtended {
    current_album: String,
    shuffle: bool,
    loop_state: LoopState,
}

impl Service for MediaExtended {
    fn new() -> Self {
        let mut media = MediaExtended::default();

        media.update();

        media
    }

    fn interval() -> std::time::Duration {
        Duration::from_millis(1000)
    }

    fn update(&mut self) -> bool {
        let media = Media::read();
        let player = player::shown(&media, &Overlay::read());

        if let Some(player) = player {
            let album = Self::get_album(player);

            let o = amane::output(&format!("playerctl shuffle -p {}", Self::get_name(player)));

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

            let changed = self.current_album != album
                || self.shuffle != shuffle
                || self.loop_state != loop_state;

            self.loop_state = loop_state;
            self.current_album = album;
            self.shuffle = shuffle;

            return changed;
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
        let media = Media::read();
        let player = player::shown(&media, &Overlay::read());

        if let Some(player) = player {
            amane::output(&format!(
                "playerctl shuffle toggle -p {}",
                Self::get_name(player)
            ));
        }
    }

    pub fn next_loop_state() {
        let media = Media::read();
        let player = player::shown(&media, &Overlay::read());

        if let Some(player) = player {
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

    pub fn previous() {
        let media = Media::read();
        let player = player::shown(&media, &Overlay::read());

        if let Some(player) = player {
            player.previous();
        }
    }

    pub fn next() {
        let media = Media::read();
        let player = player::shown(&media, &Overlay::read());

        if let Some(player) = player {
            player.next();
        }
    }

    pub fn play_pause() {
        let media = Media::read();
        let player = player::shown(&media, &Overlay::read());

        if let Some(player) = player {
            player.play_pause();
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

    // ipc target returns string
    pub fn volup() -> String {
        let media = Media::read();
        let player = player::shown(&media, &Overlay::read());

        if let Some(player) = player {
            let vol = Self::get_volume(player);
            let vol = vol + 0.05;
            Self::set_volume(player, vol);
            return format!("ok: vol {}", vol);
        }

        String::from("err: no media player found")
    }

    pub fn voldown() -> String {
        let media = Media::read();
        let player = player::shown(&media, &Overlay::read());

        if let Some(player) = player {
            let vol = Self::get_volume(player);
            let vol = vol - 0.05;
            Self::set_volume(player, vol);
            return format!("ok: vol {}", vol);
        }

        String::from("err: no media player found")
    }

    fn get_name(player: &MediaPlayer) -> &str {
        // 4th element of name split by '.' is the one playerctl wants
        player.name().split('.').nth(3).unwrap_or("")
    }
}
