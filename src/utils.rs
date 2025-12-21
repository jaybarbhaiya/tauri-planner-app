use crate::models::TaskFrequency;
use chrono::{DateTime, Utc, Duration, NaiveDate};

/// Calculate the next occurrence date for a given frequency
pub fn calculate_next_occurrence(frequency: &TaskFrequency, from_date: DateTime<Utc>) -> DateTime<Utc> {
    match frequency {
        TaskFrequency::Daily => from_date + Duration::days(1),
        TaskFrequency::Weekly => from_date + Duration::weeks(1),
        TaskFrequency::Monthly => from_date + Duration::days(30), // Approximate month
        TaskFrequency::Fortnightly => from_date + Duration::weeks(2),
    }
}

/// Convert NaiveDate to DateTime at midnight UTC
pub fn naive_date_to_datetime(date: NaiveDate, fallback: DateTime<Utc>) -> DateTime<Utc> {
    match date.and_hms_opt(0, 0, 0) {
        Some(naive) => naive.and_utc(),
        None => fallback,
    }
}