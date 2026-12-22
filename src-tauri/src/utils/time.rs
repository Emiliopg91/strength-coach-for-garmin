use chrono::{DateTime, Local, NaiveDate, TimeZone};

/// Rounds a UTC timestamp in seconds down to the start of its day in local time.
pub fn local_midnight(ts: i64) -> Option<u32> {
    DateTime::from_timestamp(ts, 0)
        .and_then(|dt| date_midnight(dt.with_timezone(&Local).date_naive()))
}

/// Returns the UTC timestamp in seconds of the start of `date` in local time.
pub fn date_midnight(date: NaiveDate) -> Option<u32> {
    date.and_hms_opt(0, 0, 0)
        .and_then(|midnight| Local.from_local_datetime(&midnight).earliest())
        .and_then(|dt| u32::try_from(dt.timestamp()).ok())
}

/// Returns the UTC timestamp in seconds of today's midnight in local time.
pub fn today_local_midnight() -> Option<u32> {
    local_midnight(Local::now().timestamp())
}

/// Returns the current UTC timestamp in seconds.
pub fn now() -> u32 {
    u32::try_from(Local::now().timestamp()).unwrap_or(u32::MAX)
}
