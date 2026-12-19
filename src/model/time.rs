use super::Timestamp;
use chrono::{DateTime, Datelike, NaiveDateTime, TimeDelta, Utc};

pub const MONTHS: [&str; 12] = [
    "Januari",
    "Februari",
    "Maret",
    "April",
    "Mei",
    "Juni",
    "Juli",
    "Agustus",
    "September",
    "Oktober",
    "November",
    "Desember",
];
pub const SHORT: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des",
];
pub const DAYS: [&str; 7] = [
    "Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu", "Minggu",
];

pub fn local(t: Timestamp, zone: i32) -> NaiveDateTime {
    DateTime::<Utc>::from_timestamp(t, 0)
        .unwrap_or_default()
        .naive_utc()
        + TimeDelta::hours(zone as i64)
}
pub fn date(t: Timestamp, zone: i32) -> String {
    let d = local(t, zone);
    format!("{} {}", d.day(), SHORT[d.month0() as usize])
}
pub fn time(t: Timestamp, zone: i32) -> String {
    local(t, zone).format("%H.%M").to_string()
}
pub fn input_date(t: Timestamp, zone: i32) -> String {
    if t == 0 {
        return String::new();
    }
    local(t, zone).format("%Y-%m-%dT%H:%M").to_string()
}
pub fn timestamp(s: &str, zone: i32) -> Timestamp {
    NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M")
        .map(|d| d.and_utc().timestamp() - zone as i64 * 3600)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_deadline_crosses_midnight_without_changing_the_instant() {
        let deadline = timestamp("2026-12-31T23:59", 7);
        assert_eq!(input_date(deadline, 7), "2026-12-31T23:59");
        assert_eq!(input_date(deadline, 8), "2027-01-01T00:59");
        assert_eq!(input_date(deadline, 9), "2027-01-01T01:59");
        assert_eq!(timestamp("2027-01-01T00:59", 8), deadline);
        assert_eq!(timestamp("2026-02-29T00:00", 8), 0);
    }
}
