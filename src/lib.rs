use chrono::{DateTime, NaiveDateTime, TimeZone, Utc};
use chrono_tz::Tz;

#[cfg(feature = "wasm")]
pub mod wasm;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversionResult {
    pub zone: String,
    pub formatted: String,
    pub offset: String,
}

/// Parses an IANA timezone name (e.g. "Asia/Kolkata", "America/New_York", "UTC").
pub fn parse_tz(name: &str) -> Result<Tz, String> {
    name.trim()
        .parse::<Tz>()
        .map_err(|_| format!("unknown IANA timezone: '{name}'"))
}

/// Parses either RFC 3339 timestamp or local `YYYY-MM-DD HH:MM[:SS]` in the given source zone.
pub fn parse_datetime(input: &str, from_tz: Tz) -> Result<DateTime<Tz>, String> {
    let trimmed = input.trim();
    if let Ok(dt) = DateTime::parse_from_rfc3339(trimmed) {
        return Ok(dt.with_timezone(&from_tz));
    }

    for fmt in [
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%d %H:%M",
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%dT%H:%M",
    ] {
        if let Ok(naive) = NaiveDateTime::parse_from_str(trimmed, fmt) {
            return from_tz
                .from_local_datetime(&naive)
                .earliest()
                .ok_or_else(|| {
                    format!("ambiguous or nonexistent local time in {from_tz}: '{trimmed}'")
                });
        }
    }

    Err(format!(
        "invalid datetime '{trimmed}' (expected RFC3339 or 'YYYY-MM-DD HH:MM')"
    ))
}

pub fn convert_to_zones(dt: DateTime<Tz>, targets: &[Tz]) -> Vec<ConversionResult> {
    targets
        .iter()
        .map(|&tz| {
            let converted = dt.with_timezone(&tz);
            ConversionResult {
                zone: tz.name().to_string(),
                formatted: converted.format("%Y-%m-%d %H:%M:%S %Z").to_string(),
                offset: converted.format("%:z").to_string(),
            }
        })
        .collect()
}

pub fn now_in_tz(tz: Tz) -> DateTime<Tz> {
    Utc::now().with_timezone(&tz)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_between_iana_zones_accurately() {
        let ist = parse_tz("Asia/Kolkata").unwrap();
        let utc = parse_tz("UTC").unwrap();
        let nyc = parse_tz("America/New_York").unwrap();

        let dt = parse_datetime("2026-12-14 17:30", ist).unwrap();
        let results = convert_to_zones(dt, &[utc, nyc]);

        assert_eq!(results[0].formatted, "2026-12-14 12:00:00 UTC");
        assert_eq!(results[1].formatted, "2026-12-14 07:00:00 EST");
        assert_eq!(results[1].offset, "-05:00");
    }
}
