use std::time::{Duration, SystemTime, UNIX_EPOCH};

use amane::Service;

// the offset is asked for again every 10 minutes, to follow daylight saving changes
const OFFSET_REFRESH: u32 = 600;

const SECONDS_PER_DAY: i64 = 24 * 60 * 60;

#[derive(Default)]
pub struct Clock {
    // seconds east of utc, like +7 hours for Asia/Jakarta
    offset: i64,

    ticks: u32,

    pub time: String,
    pub hour: u8,
    pub date: String,
}

impl Service for Clock {
    fn new() -> Self {
        let mut clock = Self {
            offset: read_offset(),
            ..Self::default()
        };

        clock.update();

        clock
    }

    fn interval() -> Duration {
        Duration::from_secs(1)
    }

    fn update(&mut self) -> bool {
        self.ticks += 1;

        if self.ticks >= OFFSET_REFRESH {
            self.ticks = 0;
            self.offset = read_offset();
        }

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

impl Clock {
    // 24 hour time of some other moment, like "21:05" for when a notification came
    pub fn hours_minutes(&self, moment: SystemTime) -> String {
        let since_epoch = moment
            .duration_since(UNIX_EPOCH)
            .unwrap_or(Duration::ZERO)
            .as_secs() as i64;

        let local = since_epoch + self.offset;

        let today = local.rem_euclid(SECONDS_PER_DAY);

        let hours = today / 3600;
        let minutes = today % 3600 / 60;

        format!("{hours:02}:{minutes:02}")
    }
}

// `date +%z` prints the offset like "+0700" or "-0330"
fn read_offset() -> i64 {
    let text = amane::output("date +%z");

    let text = text.trim();

    let Some(sign) = text.chars().next() else {
        return 0;
    };

    let digits = &text[1..];

    if digits.len() != 4 {
        return 0;
    }

    let hours: i64 = digits[..2].parse().unwrap_or(0);
    let minutes: i64 = digits[2..].parse().unwrap_or(0);

    let offset = hours * 3600 + minutes * 60;

    if sign == '-' { -offset } else { offset }
}
