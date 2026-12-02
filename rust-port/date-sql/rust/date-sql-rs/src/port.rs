//! SQL date predicates from `date-sql.js`.

#![forbid(unsafe_code)]

use serde_json::Value;

use crate::js;

/// Port of `isSQLDate`.
pub fn is_sql_date(str: Value, allow_zeroes: Value) -> Result<Value, String> {
    Ok(Value::Bool(is_date(&text(&str), truthy(&allow_zeroes), 0)))
}

/// Port of `isSQLDateTime`.
pub fn is_sql_date_time(str: Value) -> Result<Value, String> {
    Ok(Value::Bool(is_date(&text(&str), false, 2)))
}

/// Port of `isSQLDateTimeWithoutSeconds`.
pub fn is_sql_date_time_without_seconds(str: Value) -> Result<Value, String> {
    Ok(Value::Bool(is_date(&text(&str), false, 1)))
}

/// Port of `sqlHasYear`.
pub fn sql_has_year(sqldate: Value) -> Result<Value, String> {
    piece(&sqldate, 0, "0000")
}

/// Port of `sqlHasMonth`.
pub fn sql_has_month(sqldate: Value) -> Result<Value, String> {
    piece(&sqldate, 5, "00")
}

/// Port of `sqlHasDay`.
pub fn sql_has_day(sqldate: Value) -> Result<Value, String> {
    piece(&sqldate, 8, "00")
}

fn piece(value: &Value, at: usize, zeroes: &str) -> Result<Value, String> {
    if !is_date(&text(value), true, 0) {
        return Ok(Value::Bool(false));
    }
    let units = js::string_units(value)
        .ok_or_else(|| "TypeError: sqldate.substr is not a function".to_string())?;
    let end = (at + zeroes.len()).min(units.len());
    let part = units.get(at.min(units.len())..end).unwrap_or(&[]);
    let same = part.len() == zeroes.len()
        && part
            .iter()
            .zip(zeroes.bytes())
            .all(|(u, b)| *u == u16::from(b));
    Ok(Value::Bool(!same))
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

fn text(value: &Value) -> String {
    if js::is_undefined(value) {
        return "undefined".to_string();
    }
    if let Some(number) = js::as_number(value) {
        return js::number_to_string(number);
    }
    if let Some(units) = js::string_units(value) {
        return String::from_utf16_lossy(&units);
    }
    match value {
        Value::Null => "null".to_string(),
        Value::Bool(true) => "true".to_string(),
        Value::Bool(false) => "false".to_string(),
        Value::Array(items) => items
            .iter()
            .map(|item| match item.is_null() || js::is_undefined(item) {
                true => String::new(),
                false => text(item),
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Number(_) | Value::String(_) | Value::Object(_) => "[object Object]".into(),
    }
}

/// `kind` 0 is a date, 1 is `HH:MM`, 2 is `HH:MM:SS`.
fn is_date(text: &str, zeroes: bool, kind: u8) -> bool {
    let z = usize::from(zeroes);
    let month = ["0[1-9]|10|11|12", "0[0-9]|10|11|12"][z];
    let day = ["0[1-9]|[1-2][0-9]|30|31", "0[0-9]|[1-2][0-9]|30|31"][z];
    let time = [
        "",
        " ([0-1][0-9]|2[0-3]):[0-5][0-9]",
        " ([0-1][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9]",
    ];
    let pattern = format!(
        "^-?[0-9]{{4}}-({month})-({day}){}$",
        time[usize::from(kind)]
    );
    regex::Regex::new(&pattern).is_ok_and(|re| re.is_match(text))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn eq(got: Result<Value, String>, expect: bool) {
        assert_eq!(got.unwrap(), json!(expect));
    }

    #[test]
    fn matches_javascript() {
        eq(is_sql_date(json!("2020-00-01"), json!(false)), false);
        eq(is_sql_date(json!("2020-00-01"), json!("false")), true);
        eq(is_sql_date(json!("2020-02-31"), json!(0)), true);
        eq(is_sql_date(json!(["2020-01-01"]), json!(true)), true);
        eq(is_sql_date_time(json!("2020-01-31 00:00:00")), true);
        eq(is_sql_date_time(json!("2020-01-31 24:00:00")), false);
        eq(
            is_sql_date_time_without_seconds(json!("2020-01-31 23:59")),
            true,
        );
        eq(sql_has_year(json!("0000-01-01")), false);
        eq(sql_has_year(json!("-0012-01-01")), true);
        eq(sql_has_month(json!("2020-00-01")), false);
        eq(sql_has_day(json!("2020-01-00")), false);
        assert!(
            sql_has_year(json!(["2020-01-01"]))
                .unwrap_err()
                .starts_with("TypeError")
        );
    }
}
