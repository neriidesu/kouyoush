/*
* Extended media service to allow changing volume per player via playerctl
*/

use amane::MediaPlayer;

pub struct MediaExtended {}

impl MediaExtended {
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

    fn get_name(player: &MediaPlayer) -> &str {
        // 4th element of name split by '.' is the one playerctl wants
        player.name().split('.').nth(3).unwrap_or("")
    }
}
