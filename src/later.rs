//! Sending later: reading a time as a person types it ("9am", "tomorrow
//! 8:30", "fri 2pm", "in 2 hours"), and the messages waiting on the server
//! to go out. The server does the sending, so Fizz need not be running
//! when the time comes; the Mac does.

use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Timelike, Weekday};
use serde::Deserialize;
use serde_json::Value;

/// A message waiting on the server to be sent, or one it could not send.
#[derive(Clone, Debug, PartialEq)]
pub struct Scheduled {
    pub id: i64,
    pub chat: String,
    pub text: String,
    /// When it goes, in milliseconds.
    pub at: i64,
    pub status: Status,
    /// Why it did not go, when it did not.
    pub error: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Waiting,
    Sending,
    Sent,
    Failed,
}

/// A time as the server gives it: milliseconds, or a date written out.
fn millis(value: &Value) -> Option<i64> {
    match value {
        Value::Number(n) => n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)),
        Value::String(s) => s
            .parse::<i64>()
            .ok()
            .or_else(|| DateTime::parse_from_rfc3339(s).ok().map(|d| d.timestamp_millis())),
        _ => None,
    }
}

impl<'de> Deserialize<'de> for Scheduled {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        // The payload is an object, or on some servers the same as text.
        let payload = match value.get("payload") {
            Some(Value::String(text)) => serde_json::from_str(text).unwrap_or(Value::Null),
            Some(other) => other.clone(),
            None => Value::Null,
        };
        let text = |key: &str| payload.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
        let status = match value.get("status").and_then(Value::as_str).unwrap_or("pending") {
            "pending" => Status::Waiting,
            "in-progress" => Status::Sending,
            "complete" => Status::Sent,
            _ => Status::Failed,
        };
        Ok(Scheduled {
            id: value.get("id").and_then(Value::as_i64).unwrap_or_default(),
            chat: text("chatGuid"),
            text: text("message"),
            at: value.get("scheduledFor").and_then(millis).unwrap_or_default(),
            status,
            error: value
                .get("error")
                .and_then(Value::as_str)
                .filter(|e| !e.is_empty())
                .map(str::to_string),
        })
    }
}

impl Scheduled {
    /// Whether it still has a place in the list: waiting, or failed and
    /// not yet looked at. One that went is in the conversation instead.
    pub fn outstanding(&self) -> bool {
        self.status != Status::Sent
    }
}

/// `9`, `9am`, `9:30`, `9.30pm`, `21:15`, `noon`, `midnight`.
fn time_of_day(word: &str) -> Option<NaiveTime> {
    match word {
        "noon" | "midday" => return NaiveTime::from_hms_opt(12, 0, 0),
        "midnight" => return NaiveTime::from_hms_opt(0, 0, 0),
        _ => {}
    }
    let (digits, half) = match word {
        w if w.ends_with("am") => (&w[..w.len() - 2], Some(false)),
        w if w.ends_with("pm") => (&w[..w.len() - 2], Some(true)),
        w if w.ends_with('a') => (&w[..w.len() - 1], Some(false)),
        w if w.ends_with('p') => (&w[..w.len() - 1], Some(true)),
        w => (w, None),
    };
    let (hour, minute) = match digits.split_once([':', '.']) {
        Some((h, m)) if m.len() == 2 => (h.parse::<u32>().ok()?, m.parse::<u32>().ok()?),
        Some(_) => return None,
        None => (digits.parse::<u32>().ok()?, 0),
    };
    let hour = match half {
        Some(_) if hour == 0 || hour > 12 => return None,
        Some(true) => hour % 12 + 12,
        Some(false) => hour % 12,
        None => hour,
    };
    NaiveTime::from_hms_opt(hour, minute, 0)
}

fn weekday(word: &str) -> Option<Weekday> {
    const DAYS: [(&str, Weekday); 7] = [
        ("monday", Weekday::Mon),
        ("tuesday", Weekday::Tue),
        ("wednesday", Weekday::Wed),
        ("thursday", Weekday::Thu),
        ("friday", Weekday::Fri),
        ("saturday", Weekday::Sat),
        ("sunday", Weekday::Sun),
    ];
    (word.len() >= 3)
        .then(|| DAYS.iter().find(|(name, _)| name.starts_with(word)).map(|(_, day)| *day))
        .flatten()
}

fn month(word: &str) -> Option<u32> {
    const MONTHS: [&str; 12] = [
        "january", "february", "march", "april", "may", "june", "july", "august", "september",
        "october", "november", "december",
    ];
    (word.len() >= 3)
        .then(|| MONTHS.iter().position(|name| name.starts_with(word)).map(|i| i as u32 + 1))
        .flatten()
}

/// A day of a month with no year given: this year's, or next year's once
/// this year's has gone by.
fn coming(month: u32, day: u32, today: NaiveDate) -> Option<NaiveDate> {
    let this = NaiveDate::from_ymd_opt(today.year(), month, day);
    match this {
        Some(date) if date >= today => Some(date),
        _ => NaiveDate::from_ymd_opt(today.year() + 1, month, day).or(this),
    }
}

/// `2026-12-25`, `12/25`, `12/25/2026`.
fn date(word: &str, today: NaiveDate) -> Option<NaiveDate> {
    if let Ok(date) = NaiveDate::parse_from_str(word, "%Y-%m-%d") {
        return Some(date);
    }
    let parts: Vec<u32> = word.split('/').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    match parts.as_slice() {
        [month, day] => coming(*month, *day, today),
        [month, day, year] => {
            let year = if *year < 100 { 2000 + *year } else { *year };
            NaiveDate::from_ymd_opt(year as i32, *month, *day)
        }
        _ => None,
    }
}

/// `20m`, `2h`, `3d`, `1w`, or the number and the unit apart: `2 hours`.
fn span(words: &[&str]) -> Option<Duration> {
    let (count, unit): (String, String) = match words {
        [one] => {
            let split = one.find(|c: char| !c.is_ascii_digit() && c != '.')?;
            (one[..split].to_string(), one[split..].to_string())
        }
        [count, unit] => (count.to_string(), unit.to_string()),
        _ => return None,
    };
    let count: f64 = match count.as_str() {
        "a" | "an" | "one" => 1.0,
        "half" => 0.5,
        other => other.parse().ok()?,
    };
    let minutes = match unit.trim_end_matches('s') {
        "m" | "min" | "minute" => 1.0,
        "h" | "hr" | "hour" => 60.0,
        "d" | "day" => 24.0 * 60.0,
        "w" | "wk" | "week" => 7.0 * 24.0 * 60.0,
        _ => return None,
    };
    let total = (count * minutes).round() as i64;
    (total > 0 && total < 366 * 24 * 60).then(|| Duration::minutes(total))
}

/// `25`, `25th`, `1st`.
fn ordinal(word: &str) -> Option<u32> {
    let digits = word.trim_end_matches(|c: char| c.is_ascii_alphabetic());
    let ending = &word[digits.len()..];
    matches!(ending, "" | "st" | "nd" | "rd" | "th").then(|| digits.parse().ok()).flatten()
}

/// The hour a day gets when none is given.
fn morning() -> NaiveTime {
    NaiveTime::from_hms_opt(9, 0, 0).unwrap()
}

/// Read a time someone typed, as the moment it means counting from `now`.
/// `None` when it cannot be read, or when it would be in the past.
pub fn parse(typed: &str, now: DateTime<Local>) -> Option<DateTime<Local>> {
    let lowered = typed.trim().to_lowercase().replace(',', " ");
    let mut owned: Vec<String> = lowered
        .split_whitespace()
        .filter(|w| !matches!(*w, "at" | "on" | "@" | "next" | "this"))
        .map(str::to_string)
        .collect();
    // "9 am" is one time, written apart.
    for i in (1..owned.len()).rev() {
        let number = owned[i - 1].chars().all(|c| c.is_ascii_digit() || c == ':' || c == '.');
        if matches!(owned[i].as_str(), "am" | "pm") && number {
            let half = owned.remove(i);
            owned[i - 1].push_str(&half);
        }
    }
    let words: Vec<&str> = owned.iter().map(String::as_str).collect();
    if words.is_empty() {
        return None;
    }
    let today = now.date_naive();

    // How long from now.
    if words[0] == "in" || (words.len() <= 2 && span(&words).is_some() && time_of_day(words[0]).is_none()) {
        let rest = if words[0] == "in" { &words[1..] } else { &words[..] };
        return span(rest).map(|d| now + d);
    }

    // A day, then perhaps a time; or a time alone.
    let (day, used): (Option<NaiveDate>, usize) = match words[0] {
        "today" => (Some(today), 1),
        "tonight" => (Some(today), 0),
        "tomorrow" | "tom" | "tmrw" => (Some(today + Duration::days(1)), 1),
        word => {
            if let Some(wanted) = weekday(word) {
                let ahead = (wanted.num_days_from_monday() + 7 - today.weekday().num_days_from_monday()) % 7;
                // The day's own name means the next one, not today.
                let ahead = if ahead == 0 { 7 } else { ahead };
                (Some(today + Duration::days(i64::from(ahead))), 1)
            } else if let Some(found) = date(word, today) {
                (Some(found), 1)
            } else if let (Some(m), Some(d)) = (month(word), words.get(1).and_then(|d| ordinal(d))) {
                (coming(m, d, today), 2)
            } else if let (Some(d), Some(m)) = (ordinal(word), words.get(1).and_then(|m| month(m))) {
                (coming(m, d, today), 2)
            } else {
                (None, 0)
            }
        }
    };
    let rest = &words[used..];
    let time = match rest {
        [] => day.map(|_| morning()),
        ["tonight"] => NaiveTime::from_hms_opt(20, 0, 0),
        ["morning"] => Some(morning()),
        ["afternoon"] => NaiveTime::from_hms_opt(14, 0, 0),
        ["evening"] => NaiveTime::from_hms_opt(18, 0, 0),
        ["night"] => NaiveTime::from_hms_opt(20, 0, 0),
        [one] => time_of_day(one),
        _ => None,
    }?;
    let at = |date: NaiveDate| Local.from_local_datetime(&NaiveDateTime::new(date, time)).earliest();
    let chosen = match day {
        Some(date) => at(date)?,
        // A time alone is the next time the clock says that.
        None => {
            let first = at(today)?;
            // "7" with no am or pm, in the afternoon, means this evening.
            let bare = rest.len() == 1 && rest[0].chars().all(|c| c.is_ascii_digit() || c == ':' || c == '.');
            let evening = first + Duration::hours(12);
            if first > now {
                first
            } else if bare && time.hour() < 12 && evening > now {
                evening
            } else {
                at(today + Duration::days(1))?
            }
        }
    };
    (chosen > now).then_some(chosen)
}

/// A moment as the list and the prompt show it: `Today 5:00 PM`,
/// `Tomorrow 9:00 AM`, `Fri 25 Dec 9:00 AM`.
pub fn describe(at: DateTime<Local>, now: DateTime<Local>, clock24: bool) -> String {
    let time = at.format(if clock24 { "%H:%M" } else { "%-I:%M %p" });
    let days = (at.date_naive() - now.date_naive()).num_days();
    match days {
        0 => format!("Today {time}"),
        1 => format!("Tomorrow {time}"),
        2..=6 => format!("{} {time}", at.format("%A")),
        _ if at.year() == now.year() => format!("{} {time}", at.format("%a %-d %b")),
        _ => format!("{} {time}", at.format("%-d %b %Y")),
    }
}

/// The same, to go in the middle of a sentence: `tomorrow 9:00 AM`.
pub fn inline(at: DateTime<Local>, now: DateTime<Local>, clock24: bool) -> String {
    let said = describe(at, now, clock24);
    match said.strip_prefix("Today").map(|rest| format!("today{rest}")) {
        Some(today) => today,
        None => match said.strip_prefix("Tomorrow") {
            Some(rest) => format!("tomorrow{rest}"),
            None => said,
        },
    }
}

/// How long until then, in a few words: `in 20 minutes`, `in 2 days`.
pub fn until(at: DateTime<Local>, now: DateTime<Local>) -> String {
    let minutes = (at - now).num_minutes().max(0);
    let plural = |n: i64, unit: &str| match n {
        1 => format!("in 1 {unit}"),
        n => format!("in {n} {unit}s"),
    };
    match minutes {
        0 => "in under a minute".into(),
        1..=89 => plural(minutes, "minute"),
        90..=2879 => plural((minutes + 30) / 60, "hour"),
        _ => plural((minutes + 720) / 1440, "day"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Friday 18 December 2026, 2:30 in the afternoon.
    fn now() -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, 12, 18, 14, 30, 0).unwrap()
    }

    fn read(typed: &str) -> Option<String> {
        parse(typed, now()).map(|at| at.format("%Y-%m-%d %H:%M").to_string())
    }

    #[test]
    fn reads_a_time_alone_as_the_next_time_it_comes_round() {
        assert_eq!(read("5pm").as_deref(), Some("2026-12-18 17:00"));
        assert_eq!(read("9am").as_deref(), Some("2026-12-19 09:00"));
        assert_eq!(read("9:15 PM").as_deref(), Some("2026-12-18 21:15"));
        assert_eq!(read("21:15").as_deref(), Some("2026-12-18 21:15"));
        assert_eq!(read("at 7").as_deref(), Some("2026-12-18 19:00"), "this evening, not tomorrow morning");
        assert_eq!(read("noon").as_deref(), Some("2026-12-19 12:00"));
        assert_eq!(read("tonight").as_deref(), Some("2026-12-18 20:00"));
    }

    #[test]
    fn reads_a_day_with_or_without_a_time() {
        assert_eq!(read("tomorrow").as_deref(), Some("2026-12-19 09:00"));
        assert_eq!(read("tomorrow 8:30").as_deref(), Some("2026-12-19 08:30"));
        assert_eq!(read("today 6pm").as_deref(), Some("2026-12-18 18:00"));
        assert_eq!(read("mon").as_deref(), Some("2026-12-21 09:00"));
        assert_eq!(read("friday at 2pm").as_deref(), Some("2026-12-25 14:00"), "next Friday, not today");
        assert_eq!(read("tue evening").as_deref(), Some("2026-12-22 18:00"));
    }

    #[test]
    fn reads_dates() {
        assert_eq!(read("12/25 8am").as_deref(), Some("2026-12-25 08:00"));
        assert_eq!(read("2027-01-02 10:00").as_deref(), Some("2027-01-02 10:00"));
        assert_eq!(read("dec 25").as_deref(), Some("2026-12-25 09:00"));
        assert_eq!(read("25th december, 7pm").as_deref(), Some("2026-12-25 19:00"));
        assert_eq!(read("jan 3 noon").as_deref(), Some("2027-01-03 12:00"), "this year's has gone");
    }

    #[test]
    fn reads_how_long_from_now() {
        assert_eq!(read("in 20m").as_deref(), Some("2026-12-18 14:50"));
        assert_eq!(read("in 2 hours").as_deref(), Some("2026-12-18 16:30"));
        assert_eq!(read("90 min").as_deref(), Some("2026-12-18 16:00"));
        assert_eq!(read("3d").as_deref(), Some("2026-12-21 14:30"));
        assert_eq!(read("in an hour").as_deref(), Some("2026-12-18 15:30"));
    }

    #[test]
    fn refuses_what_it_cannot_read_and_what_has_passed() {
        for typed in ["", "soon", "25pm", "tomorrow maybe", "today 9am", "2020-01-01", "13/45"] {
            assert_eq!(read(typed), None, "{typed}");
        }
    }

    #[test]
    fn says_when_in_words() {
        let at = |typed: &str| parse(typed, now()).unwrap();
        assert_eq!(describe(at("5pm"), now(), false), "Today 5:00 PM");
        assert_eq!(describe(at("tomorrow"), now(), true), "Tomorrow 09:00");
        assert_eq!(describe(at("mon 8am"), now(), false), "Monday 8:00 AM");
        assert_eq!(describe(at("dec 28"), now(), false), "Mon 28 Dec 9:00 AM");
        assert_eq!(until(at("in 20m"), now()), "in 20 minutes");
        assert_eq!(until(at("5pm"), now()), "in 3 hours");
        assert_eq!(until(at("mon"), now()), "in 3 days");
    }

    #[test]
    fn reads_what_the_server_says_is_waiting() {
        let waiting: Scheduled = serde_json::from_value(serde_json::json!({
            "id": 4, "type": "send-message", "status": "pending", "scheduledFor": 1798000000000i64,
            "payload": { "chatGuid": "iMessage;-;+15550100001", "message": "Happy birthday!", "method": "apple-script" },
            "schedule": { "type": "once" }, "error": null,
        }))
        .unwrap();
        assert_eq!(waiting.at, 1798000000000);
        assert_eq!((waiting.chat.as_str(), waiting.text.as_str()), ("iMessage;-;+15550100001", "Happy birthday!"));
        assert!(waiting.outstanding() && waiting.error.is_none());
        let failed: Scheduled = serde_json::from_value(serde_json::json!({
            "id": 5, "status": "error", "scheduledFor": "2026-12-25T09:00:00.000Z",
            "payload": "{\"chatGuid\":\"c\",\"message\":\"m\"}", "error": "Message expired",
        }))
        .unwrap();
        assert_eq!(failed.status, Status::Failed);
        assert_eq!(failed.text, "m");
        assert!(failed.at > 0 && failed.error.as_deref() == Some("Message expired"));
    }
}
