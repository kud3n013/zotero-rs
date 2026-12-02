//! JS bindings for `date-sql.js`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown panic".into())
}

#[allow(dead_code)]
fn run<T>(f: impl FnOnce() -> Result<T, String>) -> napi::Result<T> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(result) => result.map_err(napi::Error::from_reason),
        Err(payload) => Err(napi::Error::from_reason(format!(
            "Rust panic: {}",
            panic_message(&*payload)
        ))),
    }
}

/// `isSQLDate`.
#[napi(js_name = "isSQLDate")]
pub fn is_sql_date(str: String, allow_zeroes: String) -> napi::Result<String> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let allow_zeroes = crate::js::from_json(&allow_zeroes)?;
        let out = port::is_sql_date(str, allow_zeroes)?;
        crate::js::to_json(&out)
    })
}

/// `isSQLDateTime`.
#[napi(js_name = "isSQLDateTime")]
pub fn is_sql_date_time(str: String) -> napi::Result<String> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_sql_date_time(str)?;
        crate::js::to_json(&out)
    })
}

/// `isSQLDateTimeWithoutSeconds`.
#[napi(js_name = "isSQLDateTimeWithoutSeconds")]
pub fn is_sql_date_time_without_seconds(str: String) -> napi::Result<String> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_sql_date_time_without_seconds(str)?;
        crate::js::to_json(&out)
    })
}

/// `sqlHasYear`.
#[napi(js_name = "sqlHasYear")]
pub fn sql_has_year(sqldate: String) -> napi::Result<String> {
    run(move || {
        let sqldate = crate::js::from_json(&sqldate)?;
        let out = port::sql_has_year(sqldate)?;
        crate::js::to_json(&out)
    })
}

/// `sqlHasMonth`.
#[napi(js_name = "sqlHasMonth")]
pub fn sql_has_month(sqldate: String) -> napi::Result<String> {
    run(move || {
        let sqldate = crate::js::from_json(&sqldate)?;
        let out = port::sql_has_month(sqldate)?;
        crate::js::to_json(&out)
    })
}

/// `sqlHasDay`.
#[napi(js_name = "sqlHasDay")]
pub fn sql_has_day(sqldate: String) -> napi::Result<String> {
    run(move || {
        let sqldate = crate::js::from_json(&sqldate)?;
        let out = port::sql_has_day(sqldate)?;
        crate::js::to_json(&out)
    })
}

// ---- the binary wire ------------------------------------------------------------------------

type WireBuffers = (
    napi::bindgen_prelude::Uint8Array,
    napi::bindgen_prelude::Uint8Array,
    napi::bindgen_prelude::Uint32Array,
);

thread_local! {
    static WIRE: std::cell::RefCell<Option<WireBuffers>> = const { std::cell::RefCell::new(None) };
    static PENDING: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    static SCRATCH: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Registers the argument, result and argument-length buffers `index.cjs` uses.
#[napi(js_name = "rustAnythingWireInit")]
pub fn rust_anything_wire_init(
    input: napi::bindgen_prelude::Uint8Array,
    output: napi::bindgen_prelude::Uint8Array,
    len: napi::bindgen_prelude::Uint32Array,
) {
    WIRE.with(|w| *w.borrow_mut() = Some((input, output, len)));
}

/// Copies a result that did not fit into the (now larger) result buffer.
#[napi(js_name = "rustAnythingWireFlush")]
pub fn rust_anything_wire_flush() -> f64 {
    let bytes = PENDING.with(|p| std::mem::take(&mut *p.borrow_mut()));
    WIRE.with(|w| {
        let mut w = w.borrow_mut();
        let Some((_, output, _)) = w.as_mut() else {
            return -1.0;
        };
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = bytes.len().min(out.len());
        out[..n].copy_from_slice(&bytes[..n]);
        n as f64
    })
}

/// Reads the argument bytes (`wLen[0]` of them), runs `f`, and writes its result; a negative
/// return is the size of a result that did not fit, kept for `rustAnythingWireFlush`.
fn wire_io(
    f: impl FnOnce(&mut wire::Reader, &mut wire::Writer) -> Result<(), String>,
) -> napi::Result<f64> {
    WIRE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some((input, output, len)) = guard.as_mut() else {
            return Err(napi::Error::from_reason(
                "rust-anything: the wire buffers are not registered",
            ));
        };
        let len = (len.first().copied().unwrap_or(0) as usize).min(input.len());
        let mut w = wire::Writer(SCRATCH.with(|s| std::mem::take(&mut *s.borrow_mut())));
        w.0.clear();
        let result = run(|| f(&mut wire::Reader::new(&input[..len]), &mut w));
        let keep = |w: wire::Writer| SCRATCH.with(|s| *s.borrow_mut() = w.0);
        match result {
            // A result of another shape than the TS type: JS runs the call through JSON.
            Err(e) if e.reason.starts_with(wire::MISMATCH) => {
                keep(w);
                return Ok(f64::NAN);
            }
            Err(e) => {
                keep(w);
                let mut m = wire::Writer::default();
                m.string16(&e.reason);
                // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
                let out = unsafe { output.as_mut() };
                if m.0.len() > out.len() {
                    return Err(e);
                }
                out[..m.0.len()].copy_from_slice(&m.0);
                return Ok(f64::INFINITY);
            }
            Ok(()) => {}
        }
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = w.0.len();
        if n > out.len() {
            PENDING.with(|p| *p.borrow_mut() = w.0);
            return Ok(-(n as f64));
        }
        out[..n].copy_from_slice(&w.0);
        keep(w);
        Ok(n as f64)
    })
}

static S_IS_SQL_DATE_0: wire::Schema = wire::Schema::Dyn;
static S_IS_SQL_DATE_1: wire::Schema = wire::Schema::Dyn;
static S_IS_SQL_DATE_OUT: wire::Schema = wire::Schema::Dyn;

/// `isSQLDate` over the binary wire.
#[napi(js_name = "isSQLDateWire")]
pub fn is_sql_date_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_SQL_DATE_0)?;
        let allow_zeroes: serde_json::Value = wire::read_value(r, &S_IS_SQL_DATE_1)?;
        let out = &port::is_sql_date(str, allow_zeroes)?;
        wire::write_value(w, out, &S_IS_SQL_DATE_OUT)?;
        Ok(())
    })
}

static S_IS_SQL_DATE_TIME_0: wire::Schema = wire::Schema::Dyn;
static S_IS_SQL_DATE_TIME_OUT: wire::Schema = wire::Schema::Dyn;

/// `isSQLDateTime` over the binary wire.
#[napi(js_name = "isSQLDateTimeWire")]
pub fn is_sql_date_time_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_SQL_DATE_TIME_0)?;
        let out = &port::is_sql_date_time(str)?;
        wire::write_value(w, out, &S_IS_SQL_DATE_TIME_OUT)?;
        Ok(())
    })
}

static S_IS_SQL_DATE_TIME_WITHOUT_SECONDS_0: wire::Schema = wire::Schema::Dyn;
static S_IS_SQL_DATE_TIME_WITHOUT_SECONDS_OUT: wire::Schema = wire::Schema::Dyn;

/// `isSQLDateTimeWithoutSeconds` over the binary wire.
#[napi(js_name = "isSQLDateTimeWithoutSecondsWire")]
pub fn is_sql_date_time_without_seconds_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_SQL_DATE_TIME_WITHOUT_SECONDS_0)?;
        let out = &port::is_sql_date_time_without_seconds(str)?;
        wire::write_value(w, out, &S_IS_SQL_DATE_TIME_WITHOUT_SECONDS_OUT)?;
        Ok(())
    })
}

static S_SQL_HAS_YEAR_0: wire::Schema = wire::Schema::Dyn;
static S_SQL_HAS_YEAR_OUT: wire::Schema = wire::Schema::Dyn;

/// `sqlHasYear` over the binary wire.
#[napi(js_name = "sqlHasYearWire")]
pub fn sql_has_year_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let sqldate: serde_json::Value = wire::read_value(r, &S_SQL_HAS_YEAR_0)?;
        let out = &port::sql_has_year(sqldate)?;
        wire::write_value(w, out, &S_SQL_HAS_YEAR_OUT)?;
        Ok(())
    })
}

static S_SQL_HAS_MONTH_0: wire::Schema = wire::Schema::Dyn;
static S_SQL_HAS_MONTH_OUT: wire::Schema = wire::Schema::Dyn;

/// `sqlHasMonth` over the binary wire.
#[napi(js_name = "sqlHasMonthWire")]
pub fn sql_has_month_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let sqldate: serde_json::Value = wire::read_value(r, &S_SQL_HAS_MONTH_0)?;
        let out = &port::sql_has_month(sqldate)?;
        wire::write_value(w, out, &S_SQL_HAS_MONTH_OUT)?;
        Ok(())
    })
}

static S_SQL_HAS_DAY_0: wire::Schema = wire::Schema::Dyn;
static S_SQL_HAS_DAY_OUT: wire::Schema = wire::Schema::Dyn;

/// `sqlHasDay` over the binary wire.
#[napi(js_name = "sqlHasDayWire")]
pub fn sql_has_day_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let sqldate: serde_json::Value = wire::read_value(r, &S_SQL_HAS_DAY_0)?;
        let out = &port::sql_has_day(sqldate)?;
        wire::write_value(w, out, &S_SQL_HAS_DAY_OUT)?;
        Ok(())
    })
}
