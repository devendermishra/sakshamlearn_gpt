//! Durable learner-state operations. Publish returned state only after success.
use super::ports::StateStore;
use crate::{assessment::Attempt, content::CustomCatalog, state::State};
pub fn commit(next: State, store: &mut impl StateStore) -> Result<State, String> {
    store.save(&next)?;
    Ok(next)
}
pub fn publish_catalog(
    current: &State,
    catalog: CustomCatalog,
    store: &mut impl StateStore,
) -> Result<State, String> {
    let mut next = current.clone();
    next.catalog = catalog;
    commit(next, store)
}
pub fn record_daily(
    current: &State,
    mut attempts: Vec<Attempt>,
    store: &mut impl StateStore,
) -> Result<Option<State>, String> {
    let mut next = current.clone();
    let mut changed = false;
    attempts.sort_by_key(|a| (a.day, a.timestamp, a.submission_id.clone()));
    for mut attempt in attempts {
        attempt.source = "daily-plan".into();
        changed |= next.evidence.record(attempt);
    }
    if changed {
        Ok(Some(commit(next, store)?))
    } else {
        Ok(None)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failed_catalog_publication_does_not_change_current_state() {
        struct Failed;
        impl StateStore for Failed {
            fn save(&mut self, _: &State) -> Result<(), String> {
                Err("disk full".into())
            }
        }
        let current = State::default();
        let mut catalog = current.catalog.clone();
        catalog.create_subject("Test").unwrap();
        assert!(publish_catalog(&current, catalog, &mut Failed).is_err());
        assert!(current.catalog.subjects.is_empty());
    }
}
