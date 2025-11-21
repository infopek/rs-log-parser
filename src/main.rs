use chrono::NaiveDate;
use date_range::DateRange;
use log_parser::{aggregate_logs, export_json, parse_log, Severity};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = "res/Apache_2k.log";
    let logs = parse_log(path)?;

    let num_errors = aggregate_logs(
        &logs,
        Severity::Error,
        DateRange::new(
            NaiveDate::from_ymd_opt(2005, 12, 3).unwrap(),
            NaiveDate::from_ymd_opt(2005, 12, 4).unwrap(),
        )?,
    );
    let num_notices = aggregate_logs(
        &logs,
        Severity::Notice,
        DateRange::new(
            NaiveDate::from_ymd_opt(2005, 12, 3).unwrap(),
            NaiveDate::from_ymd_opt(2005, 12, 4).unwrap(),
        )?,
    );

    println!("Number of logs: {}", logs.len());
    println!("Number of errors: {num_errors}");
    println!("Number of notices: {num_notices}");

    export_json(&logs)?;
    Ok(())
}
