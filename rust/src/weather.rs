//! Live weather for the buddy's home city (Open-Meteo, no key). Fetched with Windows' own curl.exe, so no HTTP library
//! is linked into the buddy.
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug, Default)]
pub struct Wx {
    pub time: f64,
    pub code: i64,
    pub temp: f64,
    pub precip: f64,
    pub rain: bool,
    pub wind: f64,
    pub gust: f64,
    pub dir: f64,
}

pub fn desc(code: i64) -> &'static str {
    match code {
        0 => "Sama saafya", 1 => "Sama tamam", 2 => "Shewaya sa7ab", 3 => "Sama ghayma", 45 | 48 => "Shabora",
        51 => "Raza2 5afif", 53 => "Raza2", 55 => "Raza2 2awy", 56 | 57 => "Raza2 talg",
        61 => "Matar 5afif", 63 | 80 | 81 => "Matar", 65 => "Matar 2awy", 66 | 67 => "Matar talg",
        71 => "Talg 5afif", 73 | 77 | 85 | 86 => "Talg", 75 => "Talg 2awy", 82 => "Matar 2awy gedan",
        95 | 96 | 99 => "3asfa ra3deya", _ => "",
    }
}

pub fn fetch(lat: f64, lon: f64) -> Option<Wx> {
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}&current=weather_code,precipitation,rain,wind_speed_10m,wind_gusts_10m,wind_direction_10m,temperature_2m&timezone=auto"
    );
    let out = Command::new("curl.exe").args(["-s", "--max-time", "8", &url]).creation_flags(0x0800_0000).output().ok()?;
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).ok()?;
    let c = &v["current"];
    let f = |k: &str| c[k].as_f64().unwrap_or(0.0);
    let code = c["weather_code"].as_i64().unwrap_or(0);
    let rain_codes = (51..=57).contains(&code) || (61..=67).contains(&code) || (80..=82).contains(&code) || (95..=99).contains(&code);
    Some(Wx {
        time: SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs_f64(),
        code,
        temp: f("temperature_2m"),
        precip: f("precipitation"),
        rain: rain_codes || f("precipitation") >= 0.1 || f("rain") >= 0.1,
        wind: f("wind_speed_10m"),
        gust: f("wind_gusts_10m"),
        dir: if c["wind_direction_10m"].is_null() { 270.0 } else { f("wind_direction_10m") },
    })
}
