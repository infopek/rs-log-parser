use std::fs;

use chrono::{NaiveDate, NaiveDateTime};
use date_range::DateRange;
use regex::Regex;

use serde::{Serialize, Serializer};

#[derive(Debug, PartialEq, Serialize)]
pub enum Severity {
    Notice,
    Error,
}

#[derive(Debug, Serialize)]
pub struct Log {
    #[serde(serialize_with = "serialize_naive_datetime")]
    pub date: chrono::NaiveDateTime,
    pub severity: Severity,
    pub message: String,
}

fn serialize_naive_datetime<S>(date: &NaiveDateTime, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    let formatted = date.format("%Y-%m-%dT%H:%M:%S").to_string();
    serializer.serialize_str(&formatted)
}

pub fn aggregate_logs(logs: &[Log], severity: Severity, time_range: DateRange) -> usize {
    logs.iter()
        .filter(|&log| {
            time_range.since() <= log.date.date()
                && log.date.date() <= time_range.until()
                && log.severity == severity
        })
        .count()
}

pub fn export_json(logs: &[Log]) -> Result<(), serde_json::Error> {
    let json = serde_json::to_string_pretty(&logs)?;
    fs::write("out/logs.json", json).unwrap();

    Ok(())
}

pub fn parse_log<P: AsRef<std::path::Path>>(
    path: P,
) -> Result<Vec<Log>, Box<dyn std::error::Error>> {
    let re = Regex::new(
        r"^(\[[a-zA-Z]{3}\s[a-zA-Z]{3}\s[0-9]{2}\s[0-9]{2}:[0-9]{2}:[0-9]{2}\s[0-9]{4}\])\s(\[error\]|\[notice\])\s(.+)",
    )?;
    let date_format = "[%a %b %d %H:%M:%S %Y]";

    let file = std::fs::read_to_string(path)?;

    let logs: Vec<Log> = file
        .lines()
        .filter_map(|line| {
            re.captures(line).map(|caps| {
                let date_str = caps.get(1)?.as_str();
                let severity_str = caps.get(2)?.as_str();
                let message = caps.get(3)?.as_str().to_string();

                let date = NaiveDateTime::parse_from_str(date_str, date_format).ok()?;

                let severity = match severity_str {
                    "[error]" => Severity::Error,
                    "[notice]" => Severity::Notice,
                    _ => return None,
                };

                Some(Log {
                    date,
                    severity,
                    message,
                })
            })?
        })
        .collect();

    Ok(logs)
}
