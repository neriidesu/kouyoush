use amane::{Color, Service};
use serde::{Deserialize, de};

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use std::{sync::atomic::AtomicBool, thread};

use crate::{
    services::clock::Clock,
    settings::state::{Page, Settings},
    theme,
};

// how often the loop looks at the settings and the refresh button between polls
const CHECK: Duration = Duration::from_secs(1);

// set by the refresh button, the next check asks at once
static REFRESH: AtomicBool = AtomicBool::new(false);

#[derive(Default, PartialEq)]
pub struct Weather {
    pub data: WeatherData,
}

impl Service for Weather {
    fn new() -> Self {
        Self::default()
    }

    fn listen() {
        loop {
            let asked = request();

            let fresh = fetch(&asked);

            if *Self::read() != fresh {
                *Self::write() = fresh;
            }

            let started = Instant::now();

            loop {
                thread::sleep(CHECK);

                let minutes = Settings::read().number(&Page::Weather, "minutes").max(1.0);

                let due = started.elapsed().as_secs_f32() >= minutes * 60.0;

                if due || request() != asked || REFRESH.swap(false, Ordering::Relaxed) {
                    break;
                }
            }
        }
    }
}

impl Weather {
    pub fn refresh() {
        REFRESH.store(true, Ordering::Relaxed);
    }
}

// where to ask about and in which unit, as the settings say
#[derive(PartialEq)]
struct Request {
    location: Option<Location>,
    fahrenheit: bool,
}

#[derive(PartialEq)]
struct Location {
    latitude: String,
    longitude: String,
}

fn fetch(request: &Request) -> Weather {
    let Some(location) = &request.location else {
        return Weather::default();
    };

    let tz = &Clock::read().timezone;

    let tz = if tz.is_empty() {
        &String::from("auto")
    } else {
        tz
    };

    let api_call = format!(
        "'https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current_weather=true&current=relativehumidity_2m,surface_pressure,is_day&daily=temperature_2m_max,temperature_2m_min,weathercode,sunset,sunrise&timezone={tz}'",
        location.latitude, location.longitude
    );

    let o = amane::output(&format!("curl {api_call}"));

    let data: WeatherData = serde_json::from_str(&o).unwrap();

    Weather { data }
}

fn request() -> Request {
    let settings = Settings::read();

    // the coordinates go into a shell command, so only numbers are let through
    let number = |key: &str| {
        let value = settings.get(&Page::Weather, key).trim();

        value.parse::<f64>().ok()?;

        Some(String::from(value))
    };

    let location = match (number("latitude"), number("longitude")) {
        (Some(latitude), Some(longitude)) => Some(Location {
            latitude,
            longitude,
        }),

        _ => None,
    };

    Request {
        location,
        fahrenheit: settings.get(&Page::Weather, "unit") == "fahrenheit",
    }
}

#[derive(Deserialize, Default, PartialEq)]
pub struct WeatherData {
    pub current_weather: CurrentWeather,
    pub daily: DailyWeather,
}

#[derive(Default, Deserialize, PartialEq)]
pub struct CurrentWeather {
    pub time: String,
    pub interval: u32,
    pub temperature: f32,
    #[serde(rename = "windspeed")]
    pub wind_speed: f32,
    #[serde(rename = "winddirection")]
    pub wind_direction: u16,
    #[serde(deserialize_with = "deserialize_bool")]
    pub is_day: bool,
    pub weathercode: u16,
}

impl CurrentWeather {
    pub fn parse_wmo(&self) -> (String, Color) {
        parse_wmo(self.weathercode, self.is_day)
    }

    pub fn temperature(&self) -> String {
        let settings = Settings::read();

        if settings.get(&Page::Weather, "unit") == "fahrenheit" {
            let temp = self.temperature * 1.8 + 32.0;
            format!("{}°F", temp)
        } else {
            format!("{}°C", self.temperature)
        }
    }

    pub fn hours_minutes(&self) -> String {
        self.time.split_once('T').unwrap_or(("", "")).1.to_string()
    }

    pub fn wind_speed(&self) -> f32 {
        self.wind_speed * 1000.0 / 3600.0
    }

    pub fn wind_direction(&self) -> String {
        let dir = self.wind_direction;
        let threshold = 45 / 2;
        if dir > 45 - threshold && dir < 45 + threshold {
            return format!(" SE ({dir}°)");
        }
        if dir > 90 - threshold && dir < 90 + threshold {
            return format!(" E ({dir}°)");
        }
        if dir > 135 - threshold && dir < 135 + threshold {
            return format!(" NE ({dir}°)");
        }

        if dir > 180 - threshold && dir < 180 + threshold {
            return format!(" N ({dir}°)");
        }

        if dir > 225 - threshold && dir < 225 + threshold {
            return format!(" NW ({dir}°)");
        }

        if dir > 270 - threshold && dir < 270 + threshold {
            return format!(" W ({dir}°)");
        }

        if dir > 315 - threshold && dir < 315 + threshold {
            return format!(" SW ({dir}°)");
        } else {
            return format!(" S ({dir}°)");
        }
    }
}

#[derive(Default, Deserialize, PartialEq)]
pub struct DailyWeather {
    pub time: Vec<String>, // YYYY-MM-DD
    pub temperature_2m_max: Vec<f32>,
    pub temperature_2m_min: Vec<f32>,
    pub weathercode: Vec<u16>,
    pub sunset: Vec<String>,
    pub sunrise: Vec<String>,
}

impl DailyWeather {
    pub fn parse_wmo(&self, day: usize) -> (String, Color) {
        parse_wmo(self.weathercode[day], true)
    }

    pub fn minmax(&self, day: usize) -> (f32, f32) {
        (self.temperature_2m_min[day], self.temperature_2m_max[day])
    }

    pub fn day(&self, day: usize) -> (String, (f32, f32), (String, Color), String, String) {
        (
            self.time[day].clone(),
            self.minmax(day),
            self.parse_wmo(day),
            self.sunrise[day].split_once('T').unwrap().1.to_string(),
            self.sunset[day].split_once('T').unwrap().1.to_string(),
        )
    }
}

fn parse_wmo(wmo: u16, is_day: bool) -> (String, Color) {
    let theme = theme::current();
    if is_day {
        match wmo {
            0 | 1 => (String::from(""), theme.yellow),
            2 => (String::from(""), theme.yellow),
            3 => (String::from(""), theme.grey_1),
            45 | 48 => (String::from(""), theme.grey_1),
            51 | 53 | 55 | 56 | 57 => (String::from(""), theme.grey_1),
            61 | 63 | 65 | 66 | 67 => (String::from(""), theme.blue),
            71 | 73 | 75 | 77 | 85 | 86 => (String::from(""), theme.text),
            80 | 81 | 82 => (String::from(""), theme.blue),
            95 | 96 | 99 => (String::from(""), theme.yellow),
            _ => (String::from(""), theme.yellow),
        }
    } else {
        match wmo {
            0 | 1 => (String::from(""), theme::mix(theme.blue, theme.purple, 0.5)),
            2 => (String::from(""), theme::mix(theme.blue, theme.purple, 0.5)),
            3 => (String::from(""), theme.grey_1),
            45 | 48 => (String::from(""), theme.grey_1),
            51 | 53 | 55 | 56 | 57 => (String::from(""), theme.grey_1),
            61 | 63 | 65 | 66 | 67 => (String::from(""), theme.blue),
            71 | 73 | 75 | 77 | 85 | 86 => (String::from(""), theme.text),
            80 | 81 | 82 => (String::from(""), theme.blue),
            95 | 96 | 99 => (String::from(""), theme.yellow),
            _ => (String::from(""), theme::mix(theme.blue, theme.purple, 0.5)),
        }
    }
}

fn deserialize_bool<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: de::Deserializer<'de>,
{
    let i: i32 = de::Deserialize::deserialize(deserializer)?;

    match i {
        0 => Ok(false),
        _ => Ok(true),
    }
}
