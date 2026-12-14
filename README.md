# cli-timezone-converter

A zero-network IANA time zone conversion CLI written in Rust. Embeds the full IANA tzdata ruleset (`chrono-tz`) to handle historical offsets and Daylight Saving Time (DST) transitions accurately across multiple target zones in one call.

---

## Architecture

```text
  --from IANA + --datetime (or now) --> [ parse_datetime() ] -> DateTime<Tz>
                                                |
                                                v
  --to Zone1 -t Zone2 ... -----------> [ convert_to_zones() ]
                                         dt.with_timezone(&target_tz)
                                         (auto DST + UTC offset lookup)
                                                |
                                                v
                                       Aligned Table -> stdout
```

---

## Module Responsibilities

| File | Responsibility |
| --- | --- |
| `src/lib.rs` | IANA zone parser, flexible RFC 3339 / `YYYY-MM-DD HH:MM` parser, DST-aware converter, and unit tests. |
| `src/main.rs` | `clap` CLI (`-f`, repeatable `-t`, `-d`) and aligned tabular output. |
| `tests/cli.rs` | Integration test verifying `Asia/Kolkata` -> `UTC` / `Europe/London` conversion. |

---

## Design Decisions & Trade-Offs

- **Embedded IANA Database (`chrono-tz`):** Compiles tzdata directly into the binary so conversions work offline and identically across Linux, macOS, and Windows without relying on host `/usr/share/zoneinfo`.
- **DST Ambiguity Handling:** Uses `LocalResult::earliest()` for fall-back transitions and surfaces a clear error for nonexistent spring-forward wall times.
- **Repeatable `-t` Flags:** Allows comparing a meeting time across multiple client regions (`-t UTC -t America/New_York -t Europe/Berlin`) in one invocation.

---

## Complexity & Performance Profile

| Metric | Complexity / Value | Notes |
| --- | --- | --- |
| Time Complexity | `O(Z)` | `Z` target zones converted in nanoseconds via compiled transition tables. |
| Network Dependency | Zero | 100% offline. |

---

## Usage & Testing

```bash
cargo build --release
./target/release/cli-timezone-converter -f Asia/Kolkata -t UTC -t America/New_York -d "2026-12-14 17:30"
./target/release/cli-timezone-converter -t Asia/Tokyo -t Europe/Berlin

make test && make lint
```

---

## Key Engineering Learnings

- **Never Hardcode UTC Offsets:** Fixed offsets break twice a year across DST regions; anchoring conversions to IANA zone identifiers (`America/New_York` instead of `EST`) guarantees calendar accuracy.
- **Supporting Both RFC 3339 and Human Wall Time:** Accepting ISO timestamps alongside `YYYY-MM-DD HH:MM` makes the tool ergonomic both for log inspection and meeting scheduling.
