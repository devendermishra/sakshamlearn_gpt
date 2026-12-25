//! Wall-clock and identity adapters. Domain rules receive supplied values.
use saksham_core::application::ports::{Clock, IdGenerator};
pub struct SystemClock;
impl Clock for SystemClock {
    fn timestamp_ms(&self) -> i64 {
        (time::OffsetDateTime::now_utc().unix_timestamp_nanos() / 1_000_000) as i64
    }
}
pub struct LocalIds;
impl IdGenerator for LocalIds {
    fn next_id(&mut self) -> String {
        saksham_core::content::new_id()
    }
}
pub fn timestamp() -> i64 {
    SystemClock.timestamp_ms()
}
pub fn india_date() -> time::Date {
    time::OffsetDateTime::now_utc()
        .to_offset(time::UtcOffset::from_hms(5, 30, 0).expect("valid India offset"))
        .date()
}
pub fn sample_date() -> String {
    india_date().to_string()
}
pub fn day() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        .saturating_add(19_800)
        / 86_400
}
