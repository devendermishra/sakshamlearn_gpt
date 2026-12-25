//! Start or preview a daily recommendation using host-supplied time and IDs.
use super::ports::{Clock, IdGenerator};
use crate::{
    planner::{self, Session},
    state::State,
};
pub fn build(state: &State, grade: u8, clock: &impl Clock, ids: &mut impl IdGenerator) -> Session {
    let day = (clock.timestamp_ms().max(0) as u64 / 1000).saturating_add(19_800) / 86_400;
    planner::build(state, grade, day, ids.next_id())
}
#[cfg(test)]
mod tests {
    use super::*;
    struct Fixed;
    impl Clock for Fixed {
        fn timestamp_ms(&self) -> i64 {
            66_600_000
        }
    }
    struct Ids;
    impl IdGenerator for Ids {
        fn next_id(&mut self) -> String {
            "fixed-session".into()
        }
    }
    #[test]
    fn planning_uses_supplied_india_day_and_identity() {
        let session = build(&State::default(), 1, &Fixed, &mut Ids);
        assert_eq!(session.day, 1);
        assert_eq!(session.id, "fixed-session");
        assert!(session.minutes() <= 15);
    }
}
