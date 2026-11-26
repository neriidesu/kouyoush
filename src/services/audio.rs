use amane::Service;

use crate::settings::state::{Page, Settings};

pub struct AudioSwitcher {
    pub is_speaker: bool,
    pub sinks: Vec<String>,
}

impl Service for AudioSwitcher {
    fn new() -> Self {
        let o = amane::output("pactl get-default-sink");
        let settings = Settings::read();
        let speaker_sink = settings.get(&Page::Audio, "speaker_sink");

        let sinks = amane::output("pactl list sinks short")
            .split('\n')
            .map(|l| l.split_whitespace().nth(1).unwrap().to_string())
            .collect();

        Self {
            is_speaker: &o == speaker_sink,
            sinks: sinks,
        }
    }

    fn listen() {}
}

impl AudioSwitcher {
    pub fn toggle() {
        if Self::read().is_speaker {
            Self::to(SINKTYPE::Headphones);
        } else {
            Self::to(SINKTYPE::Speaker);
        }
    }

    pub fn to(sink: SINKTYPE) {
        let settings = Settings::read();
        let speaker_sink = settings.get(&Page::Audio, "speaker_sink");
        let headphone_sink = settings.get(&Page::Audio, "headphone_sink");

        match sink {
            SINKTYPE::Speaker => {
                amane::spawn(&format!("pactl set-default-sink {speaker_sink}"));
                amane::spawn(&format!("pactl set-sink-mute {headphone_sink} 1"));
                amane::spawn(&format!("pactl set-sink-mute {speaker_sink} 0"));

                Self::write().is_speaker = true;
            }
            SINKTYPE::Headphones => {
                amane::spawn(&format!("pactl set-default-sink {headphone_sink}"));
                amane::spawn(&format!("pactl set-sink-mute {speaker_sink} 1"));
                amane::spawn(&format!("pactl set-sink-mute {headphone_sink} 0"));

                Self::write().is_speaker = false;
            }
        }
    }
}

pub enum SINKTYPE {
    Speaker,
    Headphones,
}
