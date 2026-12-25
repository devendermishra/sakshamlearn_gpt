use super::storage::*;
use crate::content::Paper;
use crate::state::*;
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reviews_retry_and_advance_without_duplicating_rewards() {
        let mut state = State::default();
        state.finish("hi/neema", 100);
        state.finish("hi/neema", 101);
        assert_eq!(state.finished.len(), 1);
        assert_eq!(state.reviews["hi/neema"].due, 101);
        state.review("hi/neema", 101, false);
        assert_eq!(state.reviews["hi/neema"].due, 103);
        state.review("hi/neema", 103, true);
        assert_eq!(state.reviews["hi/neema"].due, 104);
        state.review("hi/neema", 104, false);
        assert_eq!(state.reviews["hi/neema"].due, 108);
        state.review("hi/neema", 107, false);
        assert_eq!(state.reviews["hi/neema"].due, 115);
    }

    #[test]
    fn progress_and_ink_survive_reopening() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.json");
        let mut state = State::default();
        state.finish("hi/neema", 100);
        save(&path, &state).unwrap();
        state.samples.insert(
            "sample".into(),
            Sample {
                solution: None,
                correct: None,
                label: "स्वर".into(),
                paper: Paper::Hindi,
                model: "अ".into(),
                lines: 1,
                saved_on: None,
                ink: vec![vec![vec![[0.1, 0.2]]]],
            },
        );
        save(&path, &state).unwrap();
        let reopened = load(&path).unwrap();
        assert_eq!(reopened.finished.len(), 1);
        assert_eq!(reopened.samples["sample"].ink, state.samples["sample"].ink);
        assert_eq!(reopened.history["sample"].len(), 1);
        let mut reopened = reopened;
        reopened.samples.remove("sample");
        save(&path, &reopened).unwrap();
        assert_eq!(load(&path).unwrap().history["sample"].len(), 1);
    }
}
