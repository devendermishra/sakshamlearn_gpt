//! Original Class 1 practice; legacy topics stay intact for saved-work compatibility.
use super::Topic;
#[cfg(test)]
use super::Kind;
use crate::language::Language;

pub fn topics(subject: &str, language: Language) -> Vec<Topic> {
    let source = match subject {
        "en" => include_str!("class1-en.json"),
        "hi" => include_str!("class1-hi.json"),
        "math" if language == Language::English => include_str!("class1-math-en.json"),
        "math" => include_str!("class1-math.json"),
        _ => return vec![],
    };
    serde_json::from_str(source).expect("validated Class 1 content")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn new_arithmetic_answers_match_the_displayed_problem() {
        for t in topics("math",Language::English) {
            let chapter: usize = t.id.rsplit('-').next().unwrap().parse().unwrap();
            if ![3,4,5,6,8,11,12].contains(&chapter) { continue; }
            for e in &t.exercises {
                let Kind::Choice(q) = &e.kind else { continue; };
                let n: Vec<u16> = q.prompt.split(|c: char| !c.is_ascii_digit()).filter(|v| !v.is_empty()).map(|v| v.parse().unwrap()).collect();
                let expected = match chapter {
                    3 => q.prompt.chars().filter(|c| *c == '●').count() as u16,
                    4 => 10 - n[0],
                    5 | 6 if q.prompt.contains('−') => n[0] - n[1],
                    5 | 6 | 12 => n[0] + n[1],
                    8 => n[0] + 1,
                    11 => n[0] * n[1],
                    _ => unreachable!(),
                };
                assert_eq!(q.options[q.answer].parse::<u16>().unwrap(),expected,"{}",q.prompt);
            }
        }
    }

    #[test]
    fn reading_completion_is_explicit_unscored_and_rewards_only_once() {
        use crate::{progress::{Input, Step, Outcome}, state::{State, Session}, assessment::{self, Context, Assistance}, mastery};
        let t = topics("en", Language::English).into_iter().find(|t| t.id == "en1-read-only-01").unwrap();
        let step = Step { subject: "en", topic: &t, index: 0, review: false };
        let mut state = State::default();
        for day in 1..=10 {
            state.sessions.insert(step.session_key(), Session::new("en".into(),t.id.clone(),false));
            assert_eq!(step.apply(&mut state, Input::Answer(false), day, ""), None);
            let context = Context { assistance: Assistance::Independent, ..Context::default() };
            assert_eq!(step.apply(&mut state, Input::Assessed(Box::new(Input::ReadDone),context), day, ""), Some(Outcome::Done(day == 1)));
        }
        assert_eq!(state.finished.len(),1); assert!(state.reviews.is_empty());
        assert!(state.history.is_empty()); assert_eq!(state.evidence.attempts.len(),10);
        for a in state.evidence.attempts.values() { assert_eq!(a.correct,None); assert_eq!(a.accuracy,None); }
        let mapping=assessment::mapping("en",&t,0,false).unwrap();
        assert_eq!(mastery::estimate(&state.evidence,&mapping.competency).level,mastery::Level::Practising);
        assert!(super::super::review_questions(&t, None).is_empty());
    }

    #[test]
    fn doubled_content_preserves_every_baseline_exercise_and_answer() {
        let baseline: serde_json::Value = serde_json::from_str(include_str!("../../review/class1-baseline.json")).unwrap();
        for subject in baseline.as_array().unwrap() {
            let id = subject["subject"].as_str().unwrap();
            let current = super::super::BUNDLED.iter().find(|s| s.id == id).unwrap();
            let mut before = 0;
            for original in subject["topics"].as_array().unwrap() {
                let old: Topic = serde_json::from_value(original.clone()).unwrap();
                before += old.exercises.len();
                assert_eq!(&old, current.topics.iter().find(|t| t.id == old.id).unwrap());
            }
            let count: usize = current.topics.iter().filter(|t| t.grade == 1).map(|t| t.exercises.len()).sum();
            assert!(count >= 2 * before, "{id}: {count} < {}", 2 * before);
            let mut ids = BTreeSet::new();
            for t in current.topics.iter().filter(|t| t.grade == 1) {
                assert!(ids.insert(t.id.clone())); t.validate().unwrap_or_else(|e| panic!("{}: {e}", t.id));
                let mut exercises = BTreeSet::new();
                for e in &t.exercises { assert!(exercises.insert(&e.id)); }
            }
        }
    }

    #[test]
    fn all_chapters_and_sixty_distinct_readings_per_language() {
        let coverage: serde_json::Value = serde_json::from_str(include_str!("../../review/class1-coverage.json")).unwrap();
        for (subject, chapters) in [("en", 9), ("hi", 19), ("math", 13)] {
            let expanded = topics(subject, Language::Hindi);
            assert_eq!(coverage.as_array().unwrap().iter().filter(|c| c["subject"] == subject).count(), chapters);
            for i in 1..=chapters { assert!(expanded.iter().any(|t| t.id == format!("{subject}1-book-{i:02}"))); }
            if subject != "math" {
                let readings: Vec<_> = expanded.iter().flat_map(|t| &t.exercises).filter_map(|e| match &e.kind { Kind::ReadOnly(text) => Some(text), _ => None }).collect();
                assert_eq!(readings.len(), 60); assert_eq!(readings.into_iter().collect::<BTreeSet<_>>().len(), 60);
            }
        }
        let hi = topics("math", Language::Hindi); let en = topics("math", Language::English);
        for (h,e) in hi.iter().zip(en.iter()) {
            assert_eq!(h.id,e.id); assert_eq!(h.exercises.len(),e.exercises.len());
            for (h,e) in h.exercises.iter().zip(&e.exercises) {
                assert_eq!(h.id,e.id);
                if let (Kind::Choice(h), Kind::Choice(e)) = (&h.kind, &e.kind) { assert_eq!(h.answer,e.answer); }
            }
        }
    }
}
