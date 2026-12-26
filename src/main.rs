use std::process::ExitCode;

use clap::Parser;
use cli_timezone_converter::{convert_to_zones, now_in_tz, parse_datetime, parse_tz};

#[derive(Parser, Debug)]
#[command(
    name = "cli-timezone-converter",
    version,
    about = "Convert timestamps across IANA time zones"
)]
struct Cli {
    /// Source IANA timezone (e.g. Asia/Kolkata, UTC, America/New_York)
    #[arg(short = 'f', long = "from", default_value = "UTC")]
    from: String,

    /// Target IANA timezone(s) (repeatable: -t UTC -t America/New_York)
    #[arg(short = 't', long = "to", required = true)]
    to: Vec<String>,

    /// Datetime string (RFC3339 or 'YYYY-MM-DD HH:MM'; defaults to current time)
    #[arg(short = 'd', long = "datetime")]
    datetime: Option<String>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let from_tz = match parse_tz(&cli.from) {
        Ok(tz) => tz,
        Err(msg) => {
            eprintln!("cli-timezone-converter: {msg}");
            return ExitCode::FAILURE;
        }
    };

    let mut targets = Vec::with_capacity(cli.to.len());
    for name in &cli.to {
        match parse_tz(name) {
            Ok(tz) => targets.push(tz),
            Err(msg) => {
                eprintln!("cli-timezone-converter: {msg}");
                return ExitCode::FAILURE;
            }
        }
    }

    let source_dt = match &cli.datetime {
        Some(raw) => match parse_datetime(raw, from_tz) {
            Ok(dt) => dt,
            Err(msg) => {
                eprintln!("cli-timezone-converter: {msg}");
                return ExitCode::FAILURE;
            }
        },
        None => now_in_tz(from_tz),
    };

    println!(
        "{:<24} {} ({})",
        from_tz.name(),
        source_dt.format("%Y-%m-%d %H:%M:%S %Z"),
        source_dt.format("%:z")
    );
    println!("{}", "-".repeat(60));

    for res in convert_to_zones(source_dt, &targets) {
        println!("{:<24} {} ({})", res.zone, res.formatted, res.offset);
    }

    ExitCode::SUCCESS
}
