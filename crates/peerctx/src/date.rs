//! Calendar dates as `YYYY-MM-DD` strings, without a date library.

use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, ensure};

pub fn today() -> String {
    now()[..10].to_owned()
}

pub fn now() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let (year, month, day) = civil_from_days((seconds / 86_400) as i64);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        seconds / 3600 % 24,
        seconds / 60 % 60,
        seconds % 60
    )
}

/// Whole days from `earlier` to `later`.
pub fn days_between(earlier: &str, later: &str) -> Result<i64> {
    Ok(days(later)? - days(earlier)?)
}

pub fn validate(date: &str) -> Result<()> {
    days(date).map(|_| ())
}

/// Days since 1970-01-01 for a `YYYY-MM-DD` date.
fn days(date: &str) -> Result<i64> {
    let invalid = || format!("invalid date `{date}` (expected YYYY-MM-DD)");
    let mut parts = date.splitn(3, '-');
    let mut next = || -> Result<i64> {
        parts
            .next()
            .with_context(invalid)?
            .parse()
            .with_context(invalid)
    };
    let (year, month, day) = (next()?, next()?, next()?);
    ensure!(
        date.len() == 10 && (1..=12).contains(&month) && (1..=31).contains(&day),
        invalid()
    );
    Ok(days_from_civil(year, month, day))
}

// Howard Hinnant's algorithms for the proleptic Gregorian calendar.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let month_index = (month + 9) % 12;
    let day_of_year = (153 * month_index + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_days_across_years_and_leap_days() {
        assert_eq!(days_between("2024-02-28", "2024-03-01").unwrap(), 2);
        assert_eq!(days_between("2025-12-14", "2026-12-14").unwrap(), 365);
    }

    #[test]
    fn round_trips_through_days() {
        for date in ["1970-01-01", "2000-02-29", "2026-12-14"] {
            let (y, m, d) = civil_from_days(days(date).unwrap());
            assert_eq!(format!("{y:04}-{m:02}-{d:02}"), date);
        }
    }

    #[test]
    fn rejects_malformed_dates() {
        for date in ["2026-13-01", "2026-1-1", "yesterday", "2026-12"] {
            assert!(validate(date).is_err(), "{date}");
        }
    }

    #[test]
    fn today_is_a_valid_date() {
        validate(&today()).unwrap();
    }
}
