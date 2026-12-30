use std::time::{SystemTime, UNIX_EPOCH};

use jiff::Timestamp;

pub fn now() -> f64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.unwrap_or_default().as_secs_f64() * 1000.0
}

pub fn iso(millis: f64) -> String {
    let moment = Timestamp::from_millisecond(millis as i64).unwrap_or(Timestamp::UNIX_EPOCH);
    moment.strftime("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
}

pub fn parse(text: &str) -> Option<f64> {
    let moment: Timestamp = text.parse().ok()?;
    Some(moment.as_millisecond() as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iso_goes_and_comes_back() {
        let text = "2026-12-30T16:52:09.242Z";
        assert_eq!(iso(parse(text).unwrap()), text);
        assert_eq!(iso(0.9), "1970-01-01T00:00:00.000Z");
        assert_eq!(parse("ontem"), None);
    }
}
