//! SQL and ISO conversions from `date-convert.js`.
//!
//! Local fields use the process timezone. `rust-anything` records and checks with `TZ=UTC`.

#![forbid(unsafe_code)]

use chrono::{
    DateTime, Datelike, Duration, Local, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Timelike,
    Utc,
};
use serde_json::{Value, json};

use crate::js;

/// Port of `sqlToDate`.
pub fn sql_to_date(sqldate: Value, is_utc: Value) -> Result<Value, String> {
    let Some(text) = js::string_units(&sqldate).map(|units| String::from_utf16_lossy(&units))
    else {
        return Ok(Value::Bool(false));
    };
    if !sql_shape(&text) {
        return Ok(Value::Bool(false));
    }
    let Some(ms) = sql_parts(&text).and_then(|p| civil_ms(p, truthy(&is_utc))) else {
        return Ok(Value::Bool(false));
    };
    Ok(date_value(ms))
}

/// Port of `dateToSQL`.
pub fn date_to_sql(date: Value, to_utc: Value) -> Result<Value, String> {
    Ok(Value::String(
        format_sql(&date, truthy(&to_utc)).unwrap_or_default(),
    ))
}

/// Port of `dateToISO`.
pub fn date_to_iso(date: Value) -> Result<Value, String> {
    match instant(&date) {
        Instant::Missing => Err("TypeError: date.getUTCFullYear is not a function".into()),
        Instant::Invalid => Ok(Value::String(nan_iso())),
        Instant::Millis(ms) => Ok(Value::String(format_iso(ms))),
    }
}

/// Port of `isISODate`.
pub fn is_iso_date(str: Value) -> Result<Value, String> {
    Ok(Value::Bool(iso_parts(&js_string(&str)).is_some()))
}

/// Port of `isoToDate`.
pub fn iso_to_date(iso_date: Value) -> Result<Value, String> {
    let Some(text) = as_text(&iso_date) else {
        return Err("TypeError: isoDate.match is not a function".into());
    };
    let Some(parts) = iso_parts(&text) else {
        return Ok(Value::Bool(false));
    };
    Ok(match iso_ms(&parts) {
        Some(ms) => date_value(ms),
        None => json!({ "$date": "Invalid" }),
    })
}

/// Port of `isoToSQL`.
pub fn iso_to_sql(iso_date: Value) -> Result<Value, String> {
    match iso_to_date(iso_date)? {
        Value::Bool(false) => Ok(Value::String(String::new())),
        date => date_to_sql(date, Value::Bool(true)),
    }
}

/// Port of `sqlToISO8601`.
pub fn sql_to_iso8601(sql_date: Value) -> Result<Value, String> {
    let Some(units) = js::string_units(&sql_date) else {
        return Err("TypeError: sqlDate.substr is not a function".into());
    };
    let head = substr(&units, 0, Some(10));
    let Some(caps) = ymd(&head) else {
        return Ok(Value::Bool(false));
    };
    let mut date = caps[0].clone();
    if caps[1] != "00" {
        date.push('-');
        date.push_str(&caps[1]);
        if caps[2] != "00" {
            date.push('-');
            date.push_str(&caps[2]);
        }
    }
    let time = substr(&units, 11, None);
    if !time.is_empty() {
        date.push('T');
        date.push_str(&time);
        date.push('Z');
    }
    Ok(Value::String(date))
}

enum Instant {
    Missing,
    Invalid,
    Millis(i64),
}

struct Parts {
    y: i32,
    month: i32,
    day: i32,
    h: i32,
    min: i32,
    s: i32,
    ms: i32,
    zoned: Zone,
}

#[derive(Clone, Copy)]
enum Zone {
    Utc,
    Local,
    Offset(i32),
}

fn instant(value: &Value) -> Instant {
    let Some(obj) = value.as_object() else {
        return Instant::Missing;
    };
    if obj.len() != 1 {
        return Instant::Missing;
    }
    match obj.get("$date") {
        Some(Value::String(text)) if text == "Invalid" => Instant::Invalid,
        Some(Value::String(text)) => iso_parts(text)
            .and_then(|parts| iso_ms(&parts))
            .map_or(Instant::Invalid, Instant::Millis),
        Some(Value::Number(n)) => n.as_i64().map_or(Instant::Invalid, Instant::Millis),
        _ => Instant::Missing,
    }
}

fn format_sql(date: &Value, utc: bool) -> Option<String> {
    let (y, month, day, h, min, s) = match instant(date) {
        Instant::Millis(ms) => fields(ms, utc)?,
        Instant::Invalid => return Some(nan_sql()),
        Instant::Missing => return None,
    };
    Some(format!(
        "{}-{}-{} {}:{}:{}",
        lpad(y, 4),
        lpad(month, 2),
        lpad(day, 2),
        lpad(h, 2),
        lpad(min, 2),
        lpad(s, 2)
    ))
}

fn format_iso(ms: i64) -> String {
    let (y, month, day, h, min, s) = fields(ms, true).unwrap_or((0, 0, 0, 0, 0, 0));
    format!(
        "{}-{}-{}T{}:{}:{}Z",
        lpad(y, 4),
        lpad(month, 2),
        lpad(day, 2),
        lpad(h, 2),
        lpad(min, 2),
        lpad(s, 2)
    )
}

fn fields(ms: i64, utc: bool) -> Option<(i32, i32, i32, i32, i32, i32)> {
    if utc {
        let dt = DateTime::<Utc>::from_timestamp_millis(ms)?;
        return Some(parts_of(
            dt.year(),
            dt.month(),
            dt.day(),
            dt.hour(),
            dt.minute(),
            dt.second(),
        ));
    }
    let dt = DateTime::<Utc>::from_timestamp_millis(ms)?.with_timezone(&Local);
    Some(parts_of(
        dt.year(),
        dt.month(),
        dt.day(),
        dt.hour(),
        dt.minute(),
        dt.second(),
    ))
}

fn parts_of(
    y: i32,
    month: u32,
    day: u32,
    h: u32,
    min: u32,
    s: u32,
) -> (i32, i32, i32, i32, i32, i32) {
    (y, month as i32, day as i32, h as i32, min as i32, s as i32)
}

fn date_value(ms: i64) -> Value {
    json!({ "$date": format_iso(ms).trim_end_matches('Z').to_string() + ".000Z" })
}

fn nan_sql() -> String {
    "0NaN-NaN-NaN NaN:NaN:NaN".into()
}

fn nan_iso() -> String {
    "0NaN-NaN-NaNTNaN:NaN:NaNZ".into()
}

fn lpad(value: i32, width: usize) -> String {
    let text = if value == 0 {
        String::new()
    } else {
        value.to_string()
    };
    if text.len() >= width {
        text
    } else {
        format!("{}{text}", "0".repeat(width - text.len()))
    }
}

fn truthy(value: &Value) -> bool {
    if value.is_null() || js::is_undefined(value) {
        return false;
    }
    if let Some(number) = js::as_number(value) {
        return number != 0.0 && !number.is_nan();
    }
    if let Some(units) = js::string_units(value) {
        return !units.is_empty();
    }
    !matches!(value, Value::Bool(false))
}

fn js_string(value: &Value) -> String {
    if js::is_undefined(value) {
        return "undefined".into();
    }
    if let Some(number) = js::as_number(value) {
        return js::number_to_string(number);
    }
    if let Some(units) = js::string_units(value) {
        return String::from_utf16_lossy(&units);
    }
    match value {
        Value::Null => "null".into(),
        Value::Bool(flag) => if *flag { "true" } else { "false" }.into(),
        Value::Array(items) => items
            .iter()
            .map(|item| {
                if item.is_null() || js::is_undefined(item) {
                    String::new()
                } else {
                    js_string(item)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        _ => "[object Object]".into(),
    }
}

fn as_text(value: &Value) -> Option<String> {
    js::string_units(value).map(|units| String::from_utf16_lossy(&units))
}

fn substr(units: &[u16], start: usize, len: Option<usize>) -> String {
    let start = start.min(units.len());
    let end = len.map_or(units.len(), |n| start.saturating_add(n).min(units.len()));
    String::from_utf16_lossy(&units[start..end])
}

fn ymd(text: &str) -> Option<[String; 3]> {
    let b = text.as_bytes();
    if b.len() < 10 || b[4] != b'-' || b[7] != b'-' {
        return None;
    }
    if !b[0..4]
        .iter()
        .chain(&b[5..7])
        .chain(&b[8..10])
        .all(u8::is_ascii_digit)
    {
        return None;
    }
    Some([text[0..4].into(), text[5..7].into(), text[8..10].into()])
}

fn sql_shape(text: &str) -> bool {
    match text.split_once(' ') {
        None => date_field(text),
        Some((date, time)) => date_field(date) && (clock(time, true) || clock(time, false)),
    }
}

fn date_field(text: &str) -> bool {
    let b = text.as_bytes();
    let i = usize::from(b.first() == Some(&b'-'));
    i + 10 == b.len()
        && b[i..i + 4].iter().all(u8::is_ascii_digit)
        && b[i + 4] == b'-'
        && two(&b[i + 5..], false, 12)
        && b[i + 7] == b'-'
        && two(&b[i + 8..], false, 31)
}

fn clock(text: &str, seconds: bool) -> bool {
    let b = text.as_bytes();
    let width = if seconds { 8 } else { 5 };
    b.len() == width
        && two(b, true, 23)
        && b[2] == b':'
        && two(&b[3..], true, 59)
        && (!seconds || (b[5] == b':' && two(&b[6..], true, 59)))
}

fn two(bytes: &[u8], allow_zero: bool, max: u8) -> bool {
    if bytes.len() < 2 || !bytes[0].is_ascii_digit() || !bytes[1].is_ascii_digit() {
        return false;
    }
    let value = (bytes[0] - b'0') * 10 + (bytes[1] - b'0');
    value <= max && (allow_zero || value != 0)
}

struct SqlParts {
    y: i32,
    month0: i32,
    day: i32,
    h: i32,
    min: i32,
    s: i32,
}

fn sql_parts(text: &str) -> Option<SqlParts> {
    let (date, time) = text.split_once(' ').unwrap_or((text, ""));
    let date: Vec<&str> = date.split('-').collect();
    if date.len() < 3 {
        return None;
    }
    let mut clock: Vec<&str> = if time.is_empty() {
        vec!["0", "0", "0"]
    } else {
        time.split(':').collect()
    };
    if clock.len() == 2 {
        clock.push("0");
    }
    Some(SqlParts {
        y: num(date[0])?,
        month0: num(date[1])? - 1,
        day: num(date[2])?,
        h: num(clock.first().copied().unwrap_or("0"))?,
        min: num(clock.get(1).copied().unwrap_or("0"))?,
        s: num(clock.get(2).copied().unwrap_or("0"))?,
    })
}

fn num(text: &str) -> Option<i32> {
    if text.is_empty() {
        Some(0)
    } else {
        text.parse().ok()
    }
}

fn civil_ms(parts: SqlParts, utc: bool) -> Option<i64> {
    let mut year = parts.y;
    if (0..100).contains(&year) {
        year += 1900;
    }
    let year = year + parts.month0.div_euclid(12);
    let month = parts.month0.rem_euclid(12) + 1;
    let date = NaiveDate::from_ymd_opt(year, month as u32, 1)?
        .checked_add_signed(Duration::days(i64::from(parts.day) - 1))?;
    let naive = date.and_time(NaiveTime::from_hms_opt(
        parts.h as u32,
        parts.min as u32,
        parts.s as u32,
    )?);
    stamp(naive, if utc { Zone::Utc } else { Zone::Local })
}

fn iso_re() -> Option<&'static regex::Regex> {
    use std::sync::LazyLock;
    static RE: LazyLock<Option<regex::Regex>> = LazyLock::new(|| {
        regex::Regex::new(concat!(
            r"^([0-9]{4})(-([0-9]{2})(-([0-9]{2})(T([0-9]{2}):([0-9]{2})",
            r"(:([0-9]{2})(\.([0-9]+))?)?(Z|(([-+])([0-9]{2}):([0-9]{2})))?)?)?)?$"
        ))
        .ok()
    });
    RE.as_ref()
}

fn iso_parts(text: &str) -> Option<Parts> {
    let caps = iso_re()?.captures(text)?;
    let group = |n: usize| caps.get(n).map(|m| num(m.as_str()));
    let y = group(1).unwrap_or(None)?;
    let month = group(3).unwrap_or(Some(1))?;
    let day = group(5).unwrap_or(Some(1))?;
    let h = group(7).unwrap_or(Some(0))?;
    let min = group(8).unwrap_or(Some(0))?;
    let s = group(10).unwrap_or(Some(0))?;
    let ms = match caps.get(12) {
        Some(frac) => {
            let mut digits = frac.as_str().to_string();
            digits.truncate(3);
            while digits.len() < 3 {
                digits.push('0');
            }
            num(&digits)?
        }
        None => 0,
    };
    let zoned = if caps.get(7).is_none() || caps.get(13).is_some_and(|m| m.as_str() == "Z") {
        Zone::Utc
    } else if let Some(sign) = caps.get(15) {
        let minutes = group(16).unwrap_or(None)? * 60 + group(17).unwrap_or(None)?;
        Zone::Offset(if sign.as_str() == "+" {
            minutes
        } else {
            -minutes
        })
    } else {
        Zone::Local
    };
    Some(Parts {
        y,
        month,
        day,
        h,
        min,
        s,
        ms,
        zoned,
    })
}

fn iso_ms(parts: &Parts) -> Option<i64> {
    if !(1..=12).contains(&parts.month) || !(1..=31).contains(&parts.day) {
        return None;
    }
    if parts.h == 24 {
        if parts.min != 0 || parts.s != 0 || parts.ms != 0 {
            return None;
        }
    } else if !(0..=23).contains(&parts.h)
        || !(0..=59).contains(&parts.min)
        || !(0..=59).contains(&parts.s)
    {
        return None;
    }
    let date = NaiveDate::from_ymd_opt(parts.y, parts.month as u32, 1)?
        .checked_add_signed(Duration::days(i64::from(parts.day) - 1))?;
    let mut naive = date.and_hms_opt(0, 0, 0)?;
    if parts.h == 24 {
        naive = naive.checked_add_signed(Duration::days(1))?;
    } else {
        naive = naive
            .with_hour(parts.h as u32)?
            .with_minute(parts.min as u32)?
            .with_second(parts.s as u32)?;
    }
    let mut ms = stamp(
        naive,
        match parts.zoned {
            Zone::Offset(minutes) => Zone::Offset(minutes),
            other => other,
        },
    )?;
    ms += i64::from(parts.ms);
    Some(ms)
}

fn stamp(naive: NaiveDateTime, zone: Zone) -> Option<i64> {
    match zone {
        Zone::Utc => Some(naive.and_utc().timestamp_millis()),
        Zone::Offset(minutes) => {
            Some(naive.and_utc().timestamp_millis() - i64::from(minutes) * 60_000)
        }
        Zone::Local => match Local.from_local_datetime(&naive) {
            chrono::LocalResult::Single(dt) => Some(dt.timestamp_millis()),
            chrono::LocalResult::Ambiguous(a, b) => Some(a.min(b).timestamp_millis()),
            chrono::LocalResult::None => {
                let later = naive.checked_add_signed(Duration::hours(1))?;
                Local
                    .from_local_datetime(&later)
                    .earliest()
                    .map(|dt| dt.timestamp_millis())
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utc_sql_and_iso_match_the_recorded_cases() {
        let utc = sql_to_date(json!("2016-02-27 22:00:00"), json!(true)).unwrap();
        assert_eq!(utc, json!({ "$date": "2016-02-27T22:00:00.000Z" }));
        assert_eq!(
            date_to_sql(utc, json!(true)).unwrap(),
            json!("2016-02-27 22:00:00")
        );
        assert_eq!(
            iso_to_sql(json!("2015-04-29T17:28:00Z")).unwrap(),
            json!("2015-04-29 17:28:00")
        );
        assert_eq!(
            sql_to_iso8601(json!("2020-01-00")).unwrap(),
            json!("2020-01")
        );
        assert!(
            date_to_iso(json!(null))
                .unwrap_err()
                .starts_with("TypeError:")
        );
    }
}
