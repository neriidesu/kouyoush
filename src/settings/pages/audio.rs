use amane::Service;

use crate::{services::audio::AudioSwitcher, settings::choice};

use super::super::page::Page;

pub fn build(page: &mut Page) {
    let sinks = &AudioSwitcher::read().sinks;
    let sinks: Vec<(&str, &str)> = sinks
        .iter()
        .map(|mon| (mon.as_str(), mon.as_str()))
        .collect();

    choice::add(
        page,
        "speaker_sink",
        "Speaker Sink",
        "Sink to use for speaker button",
        sinks.clone(),
    );

    choice::add(
        page,
        "headphone_sink",
        "Headphones Sink",
        "Sink to use for headphones button",
        sinks.clone(),
    );

    drop(sinks);
}
