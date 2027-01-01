use std::time::{Duration, SystemTime, UNIX_EPOCH};

use amane::Service;
use time::{OffsetDateTime, Weekday};

// the offset is asked for again every 10 minutes, to follow daylight saving changes
const OFFSET_REFRESH: u32 = 600;

const SECONDS_PER_DAY: i64 = 24 * 60 * 60;

pub struct Clock {
    ticks: u32,

    pub timezone: String,

    pub now: OffsetDateTime,
}

impl Service for Clock {
    fn new() -> Self {
        Self {
            ticks: 0,
            timezone: String::new(),
            now: OffsetDateTime::now_local().unwrap(),
        }
    }

    fn interval() -> Duration {
        Duration::from_secs(1)
    }

    fn update(&mut self) -> bool {
        self.ticks += 1;

        if self.ticks >= OFFSET_REFRESH {
            self.ticks = 0;
        }

        let now = OffsetDateTime::now_local().unwrap();

        let timezone = amane::output("date +%Z");

        let changed = now != self.now || timezone != self.timezone;

        self.now = now;
        self.timezone = timezone;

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

        let local = since_epoch + self.now.offset().whole_seconds() as i64;

        let today = local.rem_euclid(SECONDS_PER_DAY);

        let hours = today / 3600;
        let minutes = today % 3600 / 60;

        format!("{hours:02}:{minutes:02}")
    }

    pub fn format_jp_fulldate(&self) -> String {
        let day = match self.now.weekday() {
            Weekday::Monday => "月曜日",
            Weekday::Tuesday => "火曜日",
            Weekday::Wednesday => "水曜日",
            Weekday::Thursday => "木曜日",
            Weekday::Friday => "金曜日",
            Weekday::Saturday => "土曜日",
            Weekday::Sunday => "日曜日",
        };

        format!(
            "{}年 {}月 {}日 {day} {:02}:{:02}:{:02} {}",
            self.now.year(),
            self.now.month() as u8,
            self.now.day(),
            self.now.time().hour(),
            self.now.time().minute(),
            self.now.time().second(),
            self.timezone
        )
    }

    pub fn format_jp_date(&self) -> String {
        format!(
            "{}年 {}月 {}日",
            self.now.year(),
            self.now.month() as u8,
            self.now.day(),
        )
    }

    pub fn format_jp_short_weekday(weekday: Weekday) -> String {
        let d = match weekday {
            Weekday::Monday => "月",
            Weekday::Tuesday => "火",
            Weekday::Wednesday => "水",
            Weekday::Thursday => "木",
            Weekday::Friday => "金",
            Weekday::Saturday => "土",
            Weekday::Sunday => "日",
        };
        String::from(d)
    }
}
