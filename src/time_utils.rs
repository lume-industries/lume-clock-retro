#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

#[cfg(not(target_arch = "wasm32"))]
use std::time::{SystemTime, UNIX_EPOCH};

const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

const MELBOURNE_STD_OFFSET_SECS: i32 = 10 * 60 * 60;
const MELBOURNE_DST_OFFSET_SECS: i32 = 11 * 60 * 60;

#[cfg(target_arch = "wasm32")]
const CLOCKID_REALTIME: u32 = 0;
#[cfg(target_arch = "wasm32")]
const WASI_SUCCESS: i32 = 0;

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "wasi_snapshot_preview1")]
unsafe extern "C" {
    fn clock_time_get(clock_id: u32, precision: u64, time_ptr: *mut u64) -> i32;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetroClockDisplay {
    pub time: String,
    pub date: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalDateTime {
    pub year: i32,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

pub fn now_unix_secs() -> u64 {
    #[cfg(target_arch = "wasm32")]
    {
        let mut now_nanos = 0u64;
        let status = unsafe { clock_time_get(CLOCKID_REALTIME, 0, &mut now_nanos as *mut u64) };
        if status == WASI_SUCCESS {
            return now_nanos / 1_000_000_000;
        }
        return 0;
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .unwrap_or(0)
    }
}

pub fn display_for_epoch(epoch_secs: u64) -> RetroClockDisplay {
    let local = melbourne_local_datetime(epoch_secs);
    RetroClockDisplay {
        time: format!("{:02}:{:02}", local.hour, local.minute),
        date: format!(
            "{} {:02} {}",
            weekday_abbrev(local.year, local.month, local.day),
            local.day,
            MONTHS[local.month.saturating_sub(1) as usize]
        ),
    }
}

pub fn melbourne_local_datetime(epoch_secs: u64) -> LocalDateTime {
    let mut offset = MELBOURNE_STD_OFFSET_SECS;
    for _ in 0..2 {
        let shifted = (epoch_secs as i64 + i64::from(offset)) as u64;
        let local = utc_ymdhms_from_unix(shifted);
        let next_offset = melbourne_offset_seconds(local.year, local.month, local.day, local.hour);
        if next_offset == offset {
            return local;
        }
        offset = next_offset;
    }
    utc_ymdhms_from_unix((epoch_secs as i64 + i64::from(offset)) as u64)
}

fn melbourne_offset_seconds(year: i32, month: u8, day: u8, hour: u8) -> i32 {
    let first_sunday_october = first_sunday(year, 10);
    let first_sunday_april = first_sunday(year, 4);
    let is_dst = if !(4..10).contains(&month) {
        true
    } else if (5..=9).contains(&month) {
        false
    } else if month == 10 {
        day > first_sunday_october || (day == first_sunday_october && hour >= 2)
    } else {
        day < first_sunday_april || (day == first_sunday_april && hour < 3)
    };

    if is_dst {
        MELBOURNE_DST_OFFSET_SECS
    } else {
        MELBOURNE_STD_OFFSET_SECS
    }
}

fn first_sunday(year: i32, month: u8) -> u8 {
    (1..=7)
        .find(|day| weekday_abbrev(year, month, *day) == "Sun")
        .unwrap_or(1)
}

fn utc_ymdhms_from_unix(epoch_secs: u64) -> LocalDateTime {
    let days = (epoch_secs / 86_400) as i64;
    let (year, month, day) = civil_from_days(days);
    let seconds_today = epoch_secs % 86_400;
    LocalDateTime {
        year,
        month,
        day,
        hour: (seconds_today / 3_600) as u8,
        minute: ((seconds_today / 60) % 60) as u8,
        second: (seconds_today % 60) as u8,
    }
}

fn weekday_abbrev(year: i32, month: u8, day: u8) -> &'static str {
    let offsets = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let mut year = year;
    if month < 3 {
        year -= 1;
    }
    let weekday = (year + year / 4 - year / 100
        + year / 400
        + offsets[month.saturating_sub(1) as usize]
        + i32::from(day))
        % 7;
    WEEKDAYS[weekday as usize]
}

fn civil_from_days(days: i64) -> (i32, u8, u8) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    let year = year + if month <= 2 { 1 } else { 0 };
    (year as i32, month as u8, day as u8)
}

#[cfg(test)]
pub fn epoch_from_utc(year: i32, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> u64 {
    (days_from_civil(year, month, day) * 86_400
        + i64::from(hour) * 3_600
        + i64::from(minute) * 60
        + i64::from(second)) as u64
}

#[cfg(test)]
fn days_from_civil(year: i32, month: u8, day: u8) -> i64 {
    let year = i64::from(year) - i64::from(month <= 2);
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let yoe = year - era * 400;
    let month = i64::from(month);
    let day = i64::from(day);
    let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_melbourne_daylight_saving_time() {
        let display = display_for_epoch(epoch_from_utc(2026, 1, 15, 1, 5, 0));
        assert_eq!(display.time, "12:05");
        assert_eq!(display.date, "Thu 15 Jan");
    }

    #[test]
    fn formats_melbourne_standard_time() {
        let display = display_for_epoch(epoch_from_utc(2026, 6, 15, 2, 30, 0));
        assert_eq!(display.time, "12:30");
        assert_eq!(display.date, "Mon 15 Jun");
    }

    #[test]
    fn rolls_date_forward_after_local_midnight() {
        let display = display_for_epoch(epoch_from_utc(2026, 6, 14, 14, 30, 0));
        assert_eq!(display.time, "00:30");
        assert_eq!(display.date, "Mon 15 Jun");
    }
}
