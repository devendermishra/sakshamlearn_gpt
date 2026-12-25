use crate::content::{
    generate_practice, CustomCatalog, GeneratedPractice, Paper, PracticeSkill, Question, Topic,
};
use crate::language::Language;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const INTERVALS: [u64; 3] = [1, 3, 7];
fn default_daily_minutes() -> u16 {
    15
}
pub type Stroke = Vec<[f32; 2]>;
pub type Ink = Vec<Vec<Stroke>>;

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    pub evidence: crate::assessment::Evidence,
    #[serde(default = "default_daily_minutes")]
    pub daily_minutes: u16,
    pub adaptive: Option<crate::planner::Session>,
    pub activity_drafts: BTreeMap<String, crate::activity::ActivityDraft>,
    pub catalog: CustomCatalog,
    pub appearance: crate::appearance::Appearance,
    pub math_language: Language,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aba_language: Option<Language>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub aba_practice: BTreeMap<String, BTreeSet<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session: Option<Session>,
    pub sessions: BTreeMap<String, Session>,
    pub finished: BTreeSet<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub daily_recall: BTreeMap<String, DailyRecall>,
    pub reviews: BTreeMap<String, Review>,
    pub samples: BTreeMap<String, Sample>,
    pub history: BTreeMap<String, Vec<Sample>>,
    pub history_initialized: bool,
    pub scale: Option<f64>,
    pub vertical_scale: Option<f64>,
    pub pin: Option<Pin>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            evidence: Default::default(),
            daily_minutes: 15,
            adaptive: None,
            activity_drafts: Default::default(),
            catalog: Default::default(),
            appearance: Default::default(),
            math_language: Default::default(),
            aba_language: None,
            aba_practice: Default::default(),
            session: None,
            sessions: Default::default(),
            finished: Default::default(),
            daily_recall: Default::default(),
            reviews: Default::default(),
            samples: Default::default(),
            history: Default::default(),
            history_initialized: false,
            scale: None,
            vertical_scale: None,
            pin: None,
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct DailyRecall {
    pub date: String,
    pub questions: Vec<DailyQuestion>,
    pub position: usize,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct DailyQuestion {
    #[serde(default)]
    pub provenance: Option<(String, String, usize)>,
    pub title: String,
    pub question: Question,
    pub english: Option<(String, Question)>,
}

impl DailyRecall {
    pub fn new(state: &State, subject: &str, topics: &[&Topic], date: time::Date) -> Self {
        let mut questions = Vec::new();
        for topic in topics {
            if !state
                .finished
                .contains(&format!("{subject}/{}", topic.progress_id()))
            {
                continue;
            }
            let len = topic.recall.len();
            if len == 0 {
                continue;
            }
            let start = date.to_julian_day().rem_euclid(len as i32) as usize;
            let mut indices = Vec::new();
            for offset in 0..len {
                let index = (start + offset) % len;
                if !indices
                    .iter()
                    .any(|&previous| topic.recall[previous] == topic.recall[index])
                {
                    indices.push(index);
                    if indices.len() == 3 {
                        break;
                    }
                }
            }
            indices.sort_unstable();
            let english = (subject == "math").then(|| crate::content::english_math_topic(topic));
            for index in indices {
                questions.push(DailyQuestion {
                    provenance: crate::assessment::bundled(subject, topic)
                        .then(|| (subject.into(), topic.progress_id(), index)),
                    title: topic.title.clone(),
                    question: topic.recall[index].clone(),
                    english: english.and_then(|item| {
                        item.recall
                            .get(index)
                            .map(|question| (item.title.clone(), question.clone()))
                    }),
                });
            }
        }
        Self {
            date: date.to_string(),
            questions,
            position: 0,
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Session {
    pub subject: String,
    pub topic: String,
    pub step: usize,
    pub review: bool,
    pub missed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generated: Option<GeneratedPractice>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub helper: Option<HelperDraft>,
}

impl Session {
    pub fn new(subject: String, topic: String, review: bool) -> Self {
        Self {
            subject,
            topic,
            step: 0,
            review,
            missed: false,
            generated: None,
            helper: None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HelperDraft {
    pub first: Option<Ink>,
    pub second: Option<Ink>,
    pub borrowed_tens: bool,
    pub borrowed_ones: bool,
    pub carried: bool,
    pub ones_checked: bool,
    pub tens_checked: bool,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Sample {
    #[serde(default)]
    pub paper: Paper,
    pub label: String,
    pub model: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub solution: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub correct: Option<bool>,
    pub ink: Ink,
    #[serde(default)]
    pub saved_on: Option<String>,
    #[serde(default = "one_line")]
    pub lines: usize,
}

fn one_line() -> usize {
    1
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Review {
    pub started: u64,
    pub due: u64,
    pub interval: usize,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Pin {
    salt: [u8; 16],
    digest: [u8; 32],
}

impl Pin {
    pub fn new(input: &str) -> Self {
        let salt = rand::random();
        Self {
            salt,
            digest: hash(input, salt),
        }
    }

    pub fn matches(&self, input: &str) -> bool {
        hash(input, self.salt)
            .iter()
            .zip(self.digest)
            .fold(0, |diff, (a, b)| diff | (*a ^ b))
            == 0
    }
}

fn hash(input: &str, salt: [u8; 16]) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    let mut digest: [u8; 32] = Sha256::new()
        .chain_update(salt)
        .chain_update(input)
        .finalize()
        .into();
    for _ in 0..30_000 {
        digest = Sha256::new()
            .chain_update(salt)
            .chain_update(digest)
            .finalize()
            .into();
    }
    digest
}

impl State {
    pub fn mark_aba_practice(&mut self, date: time::Date, activity: &str, practiced: bool) {
        let date = date.to_string();
        if practiced {
            self.aba_practice
                .entry(date)
                .or_default()
                .insert(activity.to_owned());
        } else if let std::collections::btree_map::Entry::Occupied(mut entry) =
            self.aba_practice.entry(date)
        {
            entry.get_mut().remove(activity);
            if entry.get().is_empty() {
                entry.remove();
            }
        }
    }

    pub fn start_generated(
        &mut self,
        grade: u8,
        skill: PracticeSkill,
        seed: u64,
    ) -> Option<String> {
        let id = skill.id(grade);
        let key = session_key("math", &id, false);
        if let std::collections::btree_map::Entry::Vacant(entry) = self.sessions.entry(key) {
            let mut session = Session::new("math".into(), id.clone(), false);
            session.generated = Some(generate_practice(grade, skill, seed)?);
            entry.insert(session);
        }
        Some(id)
    }

    pub fn due_review_count(&self, today: u64) -> usize {
        self.catalog
            .subjects()
            .flat_map(|subject| {
                self.catalog
                    .topics(subject)
                    .map(move |topic| format!("{}/{}", subject.id, topic.progress_id()))
            })
            .filter(|key| {
                self.reviews
                    .get(key)
                    .is_some_and(|review| review.due <= today)
            })
            .count()
    }

    pub fn finish(&mut self, id: &str, today: u64) {
        if self.finished.insert(id.to_owned()) {
            self.reviews.insert(
                id.to_owned(),
                Review {
                    started: today,
                    due: today.saturating_add(INTERVALS[0]),
                    interval: 0,
                },
            );
            crate::assessment::migrate(self, today);
        }
    }

    pub fn review(&mut self, id: &str, today: u64, missed: bool) {
        let Some(review) = self.reviews.get_mut(id) else {
            return;
        };
        if missed {
            review.due = today.saturating_add(1);
        } else {
            review.interval = review.interval.saturating_add(1);
            let delay = 1u64
                .checked_shl(review.interval.min(6) as u32)
                .unwrap_or(60)
                .min(60);
            review.due = today.saturating_add(delay);
        }
    }
}

pub fn session_key(subject: &str, topic: &str, review: bool) -> String {
    let mode = if review { "review" } else { "practice" };
    format!("{subject}/{topic}/{mode}")
}

impl State {
    pub fn migrate_loaded(mut state: State, today: u64) -> Result<State, String> {
        if let Some(session) = state.session.take() {
            let id = session_key(&session.subject, &session.topic, session.review);
            state.sessions.entry(id).or_insert(session);
        }
        if !state.history_initialized {
            for (id, sample) in &state.samples {
                state
                    .history
                    .entry(id.clone())
                    .or_insert_with(|| vec![sample.clone()]);
            }
            state.history_initialized = true;
        }
        if state.evidence.version > 1
            || state
                .adaptive
                .as_ref()
                .is_some_and(|s| !crate::planner::valid_session(s))
        {
            return Err(
                "Incompatible assessment state or saved adaptive session; progress was preserved."
                    .into(),
            );
        }
        if let Some(s) = state.adaptive.as_mut() {
            if s.id.is_empty() {
                s.id = crate::content::new_id();
            }
        }
        state.daily_minutes = if state.daily_minutes == 0 {
            15
        } else {
            state.daily_minutes.clamp(5, 30)
        };
        crate::assessment::migrate(&mut state, today);
        Ok(state)
    }
}
