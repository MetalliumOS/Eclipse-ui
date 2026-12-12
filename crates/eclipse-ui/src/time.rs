//! Time as people read it: the clock ("14:05", "2:05 PM"), the date ("Wednesday 9 December 2026") and time zones ("UTC+01:00"). The wall clock comes in as
//! milliseconds since 1970 (UTC); a zone is minutes east of UTC (`eclipse_proto::setting::TIME_ZONE`).
use alloc::string::String;

const DAY_MIN: i64 = 24 * 60;

/// Minutes since 1970 in the zone.
fn local_minutes(unix_ms: u64, zone_minutes: i32) -> i64 {
    (unix_ms / 60_000) as i64 + zone_minutes as i64
}

/// The time of day: `unix_ms` (UTC) moved by `zone_minutes`, as "14:05" or "2:05 PM".
pub fn clock_text(unix_ms: u64, zone_minutes: i32, h24: bool) -> String {
    let minutes = local_minutes(unix_ms, zone_minutes).rem_euclid(DAY_MIN) as u32;
    let (h, m) = (minutes / 60, minutes % 60);
    if h24 {
        alloc::format!("{h:02}:{m:02}")
    } else {
        let h12 = if h % 12 == 0 { 12 } else { h % 12 };
        alloc::format!("{h12}:{m:02} {}", if h < 12 { "AM" } else { "PM" })
    }
}

/// The date in the zone, as "Wednesday 9 December 2026".
pub fn date_text(unix_ms: u64, zone_minutes: i32) -> String {
    const WEEKDAYS: [&str; 7] = ["Thursday", "Friday", "Saturday", "Sunday", "Monday", "Tuesday", "Wednesday"];
    const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    let days = local_minutes(unix_ms, zone_minutes).div_euclid(DAY_MIN);
    let (y, m, d) = civil(days);
    alloc::format!("{} {} {} {}", WEEKDAYS[days.rem_euclid(7) as usize], d, MONTHS[(m - 1) as usize], y)
}

/// Days since 1970-01-01 as (year, month 1..=12, day 1..=31) (Howard Hinnant's `civil_from_days`).
fn civil(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + if m <= 2 { 1 } else { 0 }, m, d)
}

/// The date in the zone as "2026-12-09" (what `parse_local` reads back).
pub fn date_iso(unix_ms: u64, zone_minutes: i32) -> String {
    let (y, m, d) = civil(local_minutes(unix_ms, zone_minutes).div_euclid(DAY_MIN));
    alloc::format!("{y:04}-{m:02}-{d:02}")
}

/// Days since 1970-01-01 of a civil date (Howard Hinnant's `days_from_civil`).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// What the user typed as a date ("2026-12-09") and a time ("14:05"), read in the zone, as milliseconds since 1970 (UTC). `None` if either is not a real date or time.
pub fn parse_local(date: &str, time: &str, zone_minutes: i32) -> Option<u64> {
    let num = |s: &str, digits: core::ops::RangeInclusive<usize>| -> Option<i64> {
        (digits.contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse().ok()).flatten()
    };
    let mut d = date.trim().split('-');
    let (y, m, day) = (num(d.next()?, 4..=4)?, num(d.next()?, 1..=2)?, num(d.next()?, 1..=2)?);
    if d.next().is_some() {
        return None;
    }
    let mut t = time.trim().split(':');
    let (h, min) = (num(t.next()?, 1..=2)?, num(t.next()?, 1..=2)?);
    if t.next().is_some() || !(1..=12).contains(&m) || h > 23 || min > 59 || day < 1 {
        return None;
    }
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let len = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][(m - 1) as usize];
    if day > len {
        return None;
    }
    let minutes = days_from_civil(y, m, day) * DAY_MIN + h * 60 + min - zone_minutes as i64;
    u64::try_from(minutes).ok().map(|m| m * 60_000)
}

/// A zone as "UTC", "UTC+01:00", "UTC-03:30".
pub fn zone_text(minutes: i32) -> String {
    if minutes == 0 {
        return String::from("UTC");
    }
    let sign = if minutes < 0 { '-' } else { '+' };
    let m = minutes.unsigned_abs();
    alloc::format!("UTC{sign}{:02}:{:02}", m / 60, m % 60)
}

/// The next zone from `minutes`, a `step` (minutes) in direction `dir` (-1 or +1), kept within `lo..=hi`. A zone between steps (such as +05:45) goes to the
/// nearest step that way.
pub fn zone_step(minutes: i32, dir: i32, step: i32, lo: i32, hi: i32) -> i32 {
    let next = if dir > 0 { (minutes.div_euclid(step) + 1) * step } else { (minutes - 1).div_euclid(step) * step };
    next.clamp(lo, hi)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_dates_are_read_in_the_zone_and_checked() {
        // 2026-12-09 14:05 UTC is 1_796_825_100 s (checked against date_text below)
        let t = parse_local("2026-12-09", "14:05", 0).unwrap();
        assert_eq!(clock_text(t, 0, true), "14:05");
        assert_eq!(date_text(t, 0), "Wednesday 9 December 2026");
        // the same typed text one hour east of UTC is an hour earlier in UTC
        assert_eq!(date_iso(t, 0), "2026-12-09");
        assert_eq!(parse_local("2026-12-09", "14:05", 60).unwrap(), t - 3_600_000);
        assert_eq!(parse_local(" 2026-2-9 ", "9:05", 0).map(|t| clock_text(t, 0, true)), Some("09:05".into()));
        assert!(parse_local("2028-02-29", "00:00", 0).is_some(), "a leap day");
        for (d, h) in [("2027-02-29", "1:00"), ("2026-13-01", "1:00"), ("2026-12-32", "1:00"), ("2026-12-00", "1:00"), ("2026-12-09", "24:00"), ("2026-12-09", "12:60"), ("2026-12", "1:00"), ("2026-12-09-1", "1:00"), ("20261209", "1:00"), ("2026-12-09", "1200"), ("2026-12-09", "a:00"), ("", ""), ("1969-12-31", "0:00"), ("2026-12-09", "1:2:3")] {
            assert_eq!(parse_local(d, h, 0), None, "{d} {h}");
        }
    }

    // 2026-12-09 13:05:30 UTC, a Wednesday
    const T: u64 = 1_796_821_530_000;

    #[test]
    fn the_clock_reads_the_time_in_the_zone_and_format() {
        assert_eq!(clock_text(T, 0, true), "13:05");
        assert_eq!(clock_text(T, 0, false), "1:05 PM");
        assert_eq!(clock_text(T, 60, true), "14:05");
        assert_eq!(clock_text(T, -14 * 60, true), "23:05", "back across midnight");
        assert_eq!(clock_text(T, 11 * 60, false), "12:05 AM", "forward across midnight");
        assert_eq!(clock_text(T, 330, true), "18:35", "half-hour zones");
        assert_eq!(clock_text(T - 60 * 60_000, -60, false), "11:05 AM");
    }

    #[test]
    fn dates() {
        assert_eq!(date_text(0, 0), "Thursday 1 January 1970");
        assert_eq!(date_text(T, 0), "Wednesday 9 December 2026");
        assert_eq!(date_text(T, 11 * 60), "Thursday 10 December 2026", "the zone moves the date too");
        assert_eq!(date_text(T, -14 * 60), "Tuesday 8 December 2026");
        assert_eq!(date_text(951_782_400_000, 0), "Tuesday 29 February 2000", "a leap day");
        assert_eq!(date_text(4_107_542_400_000, 0), "Monday 1 March 2100", "2100 is not a leap year");
    }

    #[test]
    fn zones() {
        assert_eq!(zone_text(0), "UTC");
        assert_eq!(zone_text(60), "UTC+01:00");
        assert_eq!(zone_text(-210), "UTC-03:30");
        assert_eq!(zone_text(345), "UTC+05:45");
        let step = |m, d| zone_step(m, d, 30, -720, 840);
        assert_eq!(step(0, 1), 30);
        assert_eq!(step(0, -1), -30);
        assert_eq!(step(345, 1), 360, "off the grid, up to the next step");
        assert_eq!(step(345, -1), 330, "and down to the one below");
        assert_eq!(step(-210, -1), -240);
        assert_eq!(step(840, 1), 840, "the last zone");
        assert_eq!(step(-720, -1), -720, "the first");
    }
}
