use super::results;
use crate::services::wallpaper::Entry;
use amane::{Animation, Service};

pub struct Picker {
    // all wallpapers
    pub wallpapers: Vec<Entry>,

    //  what card is in the middle
    pub position: Animation,
    pub target: i64,
}

impl Service for Picker {
    fn new() -> Self {
        Self {
            wallpapers: Vec::new(),
            position: Animation::new(0.0),
            target: 0,
        }
    }

    // it only changes through input
    fn listen() {}
}

impl Picker {
    pub fn refresh(&mut self, current: &Entry) {
        self.wallpapers = results::wallpapers();

        let index = self
            .wallpapers
            .iter()
            .position(|entry| entry == current)
            .unwrap_or(0);

        self.target = index as i64;
        self.position = Animation::new(index as f32);
    }

    // by any number of cards, left when negative
    pub fn slide(&mut self, cards: i64) {
        if self.wallpapers.len() < 2 {
            return;
        }

        self.target += cards;
        self.position.to(self.target as f32);
    }

    pub fn selected(&self) -> Option<&Entry> {
        let count = self.wallpapers.len() as i64;

        if count == 0 {
            return None;
        }

        let index = self.target.rem_euclid(count);

        self.wallpapers.get(index as usize)
    }
}
