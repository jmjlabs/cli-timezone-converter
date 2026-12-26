use chrono::{DateTime, Utc};
use wasm_bindgen::prelude::*;

use crate::{convert_to_zones, parse_datetime, parse_tz};

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

/// Converts a timestamp from `from_tz` (or `now_ms` when `datetime` is blank) into comma-separated target zones.
#[wasm_bindgen]
pub fn convert_time(datetime: &str, from_tz_name: &str, targets_csv: &str, now_ms: f64) -> String {
    let from_tz = match parse_tz(from_tz_name) {
        Ok(tz) => tz,
        Err(e) => {
            return format!("{{\"ok\":false,\"error\":\"{}\"}}", escape_json(&e));
        }
    };

    let dt = if datetime.trim().is_empty() {
        DateTime::<Utc>::from_timestamp_millis(now_ms as i64)
            .unwrap_or_default()
            .with_timezone(&from_tz)
    } else {
        match parse_datetime(datetime, from_tz) {
            Ok(d) => d,
            Err(e) => {
                return format!("{{\"ok\":false,\"error\":\"{}\"}}", escape_json(&e));
            }
        }
    };

    let mut targets = Vec::new();
    for raw in targets_csv.split(',') {
        let name = raw.trim();
        if name.is_empty() {
            continue;
        }
        match parse_tz(name) {
            Ok(tz) => targets.push(tz),
            Err(e) => {
                return format!("{{\"ok\":false,\"error\":\"{}\"}}", escape_json(&e));
            }
        }
    }

    let results = convert_to_zones(dt, &targets);
    let mut lines = String::new();
    lines.push_str(&format!(
        "Source: {} ({})\n\n",
        dt.format("%Y-%m-%d %H:%M:%S %Z"),
        from_tz.name()
    ));
    for r in &results {
        lines.push_str(&format!("{:<22} {} ({})\n", r.zone, r.formatted, r.offset));
    }

    format!(
        "{{\"ok\":true,\"count\":{},\"output\":\"{}\"}}",
        results.len(),
        escape_json(&lines)
    )
}
