//! Preserve the two-file daily save protocol without depending on the UI.
use crate::{assessment::Attempt, daily_exercises::Progress};
pub trait EvidenceStore {
    fn commit(&mut self, attempts: Vec<Attempt>) -> Result<(), String>;
}
impl<F: FnMut(Vec<Attempt>) -> Result<(), String>> EvidenceStore for F {
    fn commit(&mut self, attempts: Vec<Attempt>) -> Result<(), String> {
        self(attempts)
    }
}
pub trait WorkQueue {
    fn enqueue(&mut self, snapshot: Progress);
}
impl<F: FnMut(Progress)> WorkQueue for F {
    fn enqueue(&mut self, snapshot: Progress) {
        self(snapshot)
    }
}
pub struct Pending {
    pub candidate: Box<Progress>,
    pub message: String,
}
/// Work acknowledgement stays asynchronous. Success permits optimistic publication.
pub fn commit(
    mut candidate: Progress,
    writable: bool,
    revision: u64,
    evidence: &mut impl EvidenceStore,
    work: &mut impl WorkQueue,
) -> Result<Option<Progress>, Pending> {
    if !writable {
        return Ok(None);
    }
    if let Err(message) = evidence.commit(
        candidate
            .lessons
            .evidence
            .attempts
            .values()
            .cloned()
            .collect(),
    ) {
        return Err(Pending {
            candidate: Box::new(candidate),
            message,
        });
    }
    candidate.render_revision = revision + 1;
    work.enqueue(candidate.clone());
    Ok(Some(candidate))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn canonical_failure_retains_candidate_without_queueing_or_publication() {
        let candidate = Progress::default();
        let mut queued = false;
        let result = commit(
            candidate,
            true,
            0,
            &mut |_| Err("disk full".into()),
            &mut |_| queued = true,
        );
        let failed = result.err().expect("must fail");
        assert_eq!(failed.message, "disk full");
        assert_eq!(failed.candidate.render_revision, 0);
        assert!(!queued);
    }
    #[test]
    fn unreadable_work_never_writes_even_for_late_events() {
        let result = commit(
            Progress::default(),
            false,
            5,
            &mut |_| panic!("canonical write"),
            &mut |_| panic!("queued write"),
        );
        assert!(matches!(result, Ok(None)));
    }
    #[test]
    fn work_is_queued_only_after_canonical_success_and_can_be_published_optimistically() {
        let events = std::cell::RefCell::new(Vec::new());
        let result = commit(
            Progress::default(),
            true,
            8,
            &mut |_| {
                events.borrow_mut().push("canonical");
                Ok(())
            },
            &mut |p: Progress| {
                assert_eq!(p.render_revision, 9);
                events.borrow_mut().push("queued");
            },
        );
        assert_eq!(*events.borrow(), vec!["canonical", "queued"]);
        assert_eq!(result.ok().flatten().unwrap().render_revision, 9);
    }
}
