//! Capabilities supplied by the host at application boundaries.
pub trait Clock {
    fn timestamp_ms(&self) -> i64;
}
pub trait IdGenerator {
    fn next_id(&mut self) -> String;
}
pub trait StateStore {
    fn save(&mut self, value: &crate::state::State) -> Result<(), String>;
}
