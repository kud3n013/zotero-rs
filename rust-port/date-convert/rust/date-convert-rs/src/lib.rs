//! JS bindings for `date-convert.js`: generated from the signatures in `port.rs` by rust-anything.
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

/// `sqlToDate`.
#[napi(js_name = "sqlToDate")]
pub fn sql_to_date(sqldate: String, is_utc: String) -> napi::Result<String> {
    run(move || {
        let sqldate = crate::js::from_json(&sqldate)?;
        let is_utc = crate::js::from_json(&is_utc)?;
        let out = port::sql_to_date(sqldate, is_utc)?;
        crate::js::to_json(&out)
    })
}

/// `dateToSQL`.
#[napi(js_name = "dateToSQL")]
pub fn date_to_sql(date: String, to_utc: String) -> napi::Result<String> {
    run(move || {
        let date = crate::js::from_json(&date)?;
        let to_utc = crate::js::from_json(&to_utc)?;
        let out = port::date_to_sql(date, to_utc)?;
        crate::js::to_json(&out)
    })
}

/// `dateToISO`.
#[napi(js_name = "dateToISO")]
pub fn date_to_iso(date: String) -> napi::Result<String> {
    run(move || {
        let date = crate::js::from_json(&date)?;
        let out = port::date_to_iso(date)?;
        crate::js::to_json(&out)
    })
}

/// `isISODate`.
#[napi(js_name = "isISODate")]
pub fn is_iso_date(str: String) -> napi::Result<String> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_iso_date(str)?;
        crate::js::to_json(&out)
    })
}

/// `isoToDate`.
#[napi(js_name = "isoToDate")]
pub fn iso_to_date(iso_date: String) -> napi::Result<String> {
    run(move || {
        let iso_date = crate::js::from_json(&iso_date)?;
        let out = port::iso_to_date(iso_date)?;
        crate::js::to_json(&out)
    })
}

/// `isoToSQL`.
#[napi(js_name = "isoToSQL")]
pub fn iso_to_sql(iso_date: String) -> napi::Result<String> {
    run(move || {
        let iso_date = crate::js::from_json(&iso_date)?;
        let out = port::iso_to_sql(iso_date)?;
        crate::js::to_json(&out)
    })
}

/// `sqlToISO8601`.
#[napi(js_name = "sqlToISO8601")]
pub fn sql_to_iso8601(sql_date: String) -> napi::Result<String> {
    run(move || {
        let sql_date = crate::js::from_json(&sql_date)?;
        let out = port::sql_to_iso8601(sql_date)?;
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
    mut len: napi::bindgen_prelude::Uint32Array,
) {
    WIRE.with(|w| {
        let mut w = w.borrow_mut();
        if let Some((_, _, old)) = w.as_mut() {
            // SAFETY: the call is synchronous; JS does not touch `wLen` until it returns.
            let old = unsafe { old.as_mut() };
            if let Some(owner) = old.get_mut(1) {
                *owner = 0;
            }
        }
        // SAFETY: the call is synchronous; JS does not touch `wLen` until it returns.
        if let Some(owner) = unsafe { len.as_mut() }.get_mut(1) {
            *owner = 1;
        }
        *w = Some((input, output, len));
    });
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

static S_SQL_TO_DATE_0: wire::Schema = wire::Schema::Dyn;
static S_SQL_TO_DATE_1: wire::Schema = wire::Schema::Dyn;
static S_SQL_TO_DATE_OUT: wire::Schema = wire::Schema::Dyn;

/// `sqlToDate` over the binary wire.
#[napi(js_name = "sqlToDateWire")]
pub fn sql_to_date_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let sqldate: serde_json::Value = wire::read_value(r, &S_SQL_TO_DATE_0)?;
        let is_utc: serde_json::Value = wire::read_value(r, &S_SQL_TO_DATE_1)?;
        let out = &port::sql_to_date(sqldate, is_utc)?;
        wire::write_value(w, out, &S_SQL_TO_DATE_OUT)?;
        Ok(())
    })
}

static S_DATE_TO_SQL_0: wire::Schema = wire::Schema::Dyn;
static S_DATE_TO_SQL_1: wire::Schema = wire::Schema::Dyn;
static S_DATE_TO_SQL_OUT: wire::Schema = wire::Schema::Dyn;

/// `dateToSQL` over the binary wire.
#[napi(js_name = "dateToSQLWire")]
pub fn date_to_sql_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let date: serde_json::Value = wire::read_value(r, &S_DATE_TO_SQL_0)?;
        let to_utc: serde_json::Value = wire::read_value(r, &S_DATE_TO_SQL_1)?;
        let out = &port::date_to_sql(date, to_utc)?;
        wire::write_value(w, out, &S_DATE_TO_SQL_OUT)?;
        Ok(())
    })
}

static S_DATE_TO_ISO_0: wire::Schema = wire::Schema::Dyn;
static S_DATE_TO_ISO_OUT: wire::Schema = wire::Schema::Dyn;

/// `dateToISO` over the binary wire.
#[napi(js_name = "dateToISOWire")]
pub fn date_to_iso_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let date: serde_json::Value = wire::read_value(r, &S_DATE_TO_ISO_0)?;
        let out = &port::date_to_iso(date)?;
        wire::write_value(w, out, &S_DATE_TO_ISO_OUT)?;
        Ok(())
    })
}

static S_IS_ISO_DATE_0: wire::Schema = wire::Schema::Dyn;
static S_IS_ISO_DATE_OUT: wire::Schema = wire::Schema::Dyn;

/// `isISODate` over the binary wire.
#[napi(js_name = "isISODateWire")]
pub fn is_iso_date_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_ISO_DATE_0)?;
        let out = &port::is_iso_date(str)?;
        wire::write_value(w, out, &S_IS_ISO_DATE_OUT)?;
        Ok(())
    })
}

static S_ISO_TO_DATE_0: wire::Schema = wire::Schema::Dyn;
static S_ISO_TO_DATE_OUT: wire::Schema = wire::Schema::Dyn;

/// `isoToDate` over the binary wire.
#[napi(js_name = "isoToDateWire")]
pub fn iso_to_date_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let iso_date: serde_json::Value = wire::read_value(r, &S_ISO_TO_DATE_0)?;
        let out = &port::iso_to_date(iso_date)?;
        wire::write_value(w, out, &S_ISO_TO_DATE_OUT)?;
        Ok(())
    })
}

static S_ISO_TO_SQL_0: wire::Schema = wire::Schema::Dyn;
static S_ISO_TO_SQL_OUT: wire::Schema = wire::Schema::Dyn;

/// `isoToSQL` over the binary wire.
#[napi(js_name = "isoToSQLWire")]
pub fn iso_to_sql_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let iso_date: serde_json::Value = wire::read_value(r, &S_ISO_TO_SQL_0)?;
        let out = &port::iso_to_sql(iso_date)?;
        wire::write_value(w, out, &S_ISO_TO_SQL_OUT)?;
        Ok(())
    })
}

static S_SQL_TO_ISO8601_0: wire::Schema = wire::Schema::Dyn;
static S_SQL_TO_ISO8601_OUT: wire::Schema = wire::Schema::Dyn;

/// `sqlToISO8601` over the binary wire.
#[napi(js_name = "sqlToISO8601Wire")]
pub fn sql_to_iso8601_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let sql_date: serde_json::Value = wire::read_value(r, &S_SQL_TO_ISO8601_0)?;
        let out = &port::sql_to_iso8601(sql_date)?;
        wire::write_value(w, out, &S_SQL_TO_ISO8601_OUT)?;
        Ok(())
    })
}
