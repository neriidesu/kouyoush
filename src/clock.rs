use std::time::Duration;

use amane::Service;

pub struct Clock {
    pub time: String,
    pub hour: u8,
    pub date: String,
}

impl Service for Clock {
    fn new() -> Self {
        Self {
            time: amane::output("date +'󰅐 %H:%M'"),
            hour: amane::output("date +%H").parse().unwrap_or(0),
            date: amane::output("date"),
        }
    }

    fn interval() -> Duration {
        Duration::from_secs(1)
    }

    fn update(&mut self) -> bool {
        let time = amane::output("date +'󰅐 %H:%M'");
        let hour: u8 = amane::output("date +%H").parse().unwrap_or(0);
        let date = amane::output("date");

        let changed = time != self.time || hour != self.hour || date != self.date;

        self.time = time;
        self.hour = hour;
        self.date = date;

        changed
    }
}
