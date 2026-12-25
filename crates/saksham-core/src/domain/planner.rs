//! Deterministic, budgeted recommendations. Nothing here locks the curriculum.
use crate::{
    assessment::{self, Mapping},
    content::{self, Kind},
    mastery::{self, Level},
    state::{self, Ink, State},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reason {
    Review,
    Remediation,
    New,
}
impl Reason {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Review => "Overdue review",
            Self::Remediation => "Prerequisite practice",
            Self::New => "New learning",
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub subject: String,
    pub topic: String,
    #[serde(default)]
    pub revision: u32,
    pub indices: Vec<usize>,
    pub recall: bool,
    pub competency: String,
    pub label: String,
    pub minutes: u16,
    pub reason: Reason,
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    pub id: String,
    pub day: u64,
    pub grade: u8,
    pub tasks: Vec<Task>,
    pub position: usize,
    pub part: usize,
    pub drafts: BTreeMap<String, crate::activity::ActivityDraft>,
    pub ink: BTreeMap<String, Ink>,
    pub helpers: BTreeMap<String, state::HelperDraft>,
}
impl Session {
    pub fn complete(&self) -> bool {
        self.position >= self.tasks.len()
    }
    pub fn key(&self) -> String {
        format!("{}/{}", self.position, self.part)
    }
    pub fn advance(&mut self) {
        if let Some(task) = self.tasks.get(self.position) {
            self.part += 1;
            if self.part >= task.indices.len() {
                self.part = 0;
                self.position += 1;
            }
        }
    }
    pub fn minutes(&self) -> u16 {
        self.tasks.iter().map(|t| t.minutes).sum()
    }
}
pub fn topic(task: &Task, language: crate::language::Language) -> &'static content::Topic {
    let t = content::BUNDLED
        .iter()
        .find(|s| s.id == task.subject)
        .unwrap()
        .topics
        .iter()
        .find(|t| t.id == task.topic)
        .unwrap();
    if task.subject == "math" && language == crate::language::Language::English {
        content::english_math_topic(t)
    } else {
        t
    }
}
fn task(m: &Mapping, reason: Reason) -> Option<Task> {
    let t = content::BUNDLED
        .iter()
        .find(|s| s.id == m.subject)?
        .topics
        .iter()
        .find(|t| t.id == m.topic)?;
    if !m.recall && matches!(t.exercises[m.index].kind, Kind::Revise(..)) {
        return None;
    }
    let mut indices = vec![m.index];
    let mut minutes = m.minutes;
    if !m.recall && matches!(t.exercises[m.index].kind, Kind::Compose(..)) {
        for i in m.index + 1..t.exercises.len() {
            if !matches!(t.exercises[i].kind, Kind::Revise(..)) {
                break;
            }
            indices.push(i);
            minutes += 3;
        }
    }
    Some(Task {
        id: format!("{}/{}/{}/{}", m.subject, m.topic, m.recall, m.index),
        subject: m.subject.clone(),
        topic: m.topic.clone(),
        revision: t.revision,
        indices,
        recall: m.recall,
        competency: m.competency.clone(),
        label: m.label.clone(),
        minutes,
        reason,
    })
}
pub fn build(state: &State, grade: u8, day: u64, id: String) -> Session {
    let budget = if state.daily_minutes == 0 {
        15
    } else {
        state.daily_minutes.clamp(5, 30)
    };
    let catalog: Vec<_> = assessment::catalog()
        .into_iter()
        .filter(|m| m.grade == grade)
        .collect();
    let mut reviews = Vec::new();
    let mut remediation = Vec::new();
    let mut fresh = Vec::new();
    let mut grouped: BTreeMap<&str, Vec<&Mapping>> = BTreeMap::new();
    for m in &catalog {
        grouped.entry(&m.competency).or_default().push(m);
    }
    for (id, maps) in &grouped {
        if let Some(check) = state.evidence.reviews.get(*id).filter(|c| c.due <= day) {
            let candidates: Vec<_> = maps
                .iter()
                .filter_map(|m| task(m, Reason::Review))
                .collect();
            if !candidates.is_empty() {
                reviews.push((
                    check.due,
                    candidates[check.rotation % candidates.len()].clone(),
                ));
            }
        }
    }
    for m in &catalog {
        let active_skill = state.evidence.reviews.contains_key(&m.competency)
            || state
                .evidence
                .attempts
                .values()
                .any(|a| a.competency_id == m.competency);
        for prereq in m.prerequisites.iter().filter(|_| active_skill) {
            if !matches!(
                mastery::estimate(&state.evidence, prereq).level,
                Level::IndependentSuccess | Level::Retained
            ) {
                if let Some(targets) = grouped.get(prereq.as_str()) {
                    if let Some(t) = targets.iter().find_map(|p| task(p, Reason::Remediation)) {
                        remediation.push(t);
                    }
                }
            }
        }
        let exposed = state.evidence.attempts.values().any(|a| {
            a.exercise_id
                == format!(
                    "{}/{}/{}",
                    m.subject,
                    m.topic,
                    if m.recall {
                        format!("recall/{}", m.index)
                    } else {
                        let t = content::BUNDLED
                            .iter()
                            .find(|s| s.id == m.subject)
                            .unwrap()
                            .topics
                            .iter()
                            .find(|t| t.id == m.topic)
                            .unwrap();
                        t.exercises[m.index].id.clone()
                    }
                )
        });
        if !exposed
            && !state
                .finished
                .contains(&format!("{}/{}", m.subject, m.topic))
        {
            if let Some(t) = task(m, Reason::New) {
                fresh.push(t);
            }
        }
    }
    reviews.sort_by_key(|(due, t)| (*due, t.id.clone()));
    remediation.sort_by_key(|t| t.id.clone());
    // Curriculum order supplies prerequisite-friendly ordering; IDs break ties.
    fresh.sort_by_key(|t| {
        let subject = content::BUNDLED.iter().find(|s| s.id == t.subject).unwrap();
        let topic = subject.topics.iter().find(|p| p.id == t.topic).unwrap();
        let gaps = catalog
            .iter()
            .find(|m| m.competency == t.competency)
            .map_or(0, |m| {
                m.prerequisites
                    .iter()
                    .filter(|p| {
                        !matches!(
                            mastery::estimate(&state.evidence, p).level,
                            Level::IndependentSuccess | Level::Retained
                        )
                    })
                    .count()
            });
        (
            gaps,
            (["en", "hi", "math"]
                .iter()
                .position(|s| *s == t.subject)
                .unwrap()
                + 3
                - (day % 3) as usize)
                % 3,
            crate::curriculum::order(&t.subject, topic),
            t.subject.clone(),
            subject.topics.iter().position(|p| p.id == t.topic).unwrap(),
            t.indices[0],
            t.recall,
            t.id.clone(),
        )
    });
    let due_ids: BTreeSet<_> = reviews.iter().map(|(_, t)| t.id.clone()).collect();
    fresh.retain(|t| !due_ids.contains(&t.id));
    let mut tasks = Vec::new();
    let mut used = BTreeSet::new();
    let mut total = 0;
    let mut new_tasks = Vec::new();
    let mut reserved = 0;
    for t in &fresh {
        if new_tasks.len() < 2 && reserved + t.minutes <= budget / 5 && used.insert(t.id.clone()) {
            reserved += t.minutes;
            new_tasks.push(t.clone());
        }
    }
    for t in reviews.into_iter().map(|(_, t)| t).chain(remediation) {
        if total + reserved + t.minutes <= budget && used.insert(t.id.clone()) {
            total += t.minutes;
            tasks.push(t);
        }
    }
    for t in fresh {
        if new_tasks.len() < 2
            && total + reserved + t.minutes <= budget
            && used.insert(t.id.clone())
        {
            reserved += t.minutes;
            new_tasks.push(t);
        }
    }
    tasks.extend(new_tasks);
    Session {
        id,
        day,
        grade,
        tasks,
        ..Session::default()
    }
}

fn kind_for(topic: &content::Topic, index: usize, recall: bool) -> Option<&Kind> {
    if recall {
        None
    } else {
        topic.exercises.get(index).map(|e| &e.kind)
    }
}

pub fn valid_session(session: &Session) -> bool {
    if !matches!(session.grade, 1 | 2) || session.position > session.tasks.len() {
        return false;
    }
    for task in &session.tasks {
        let Some(topic) = content::BUNDLED
            .iter()
            .find(|s| s.id == task.subject)
            .and_then(|s| s.topics.iter().find(|t| t.id == task.topic))
        else {
            return false;
        };
        if task.revision != topic.revision
            || task.indices.is_empty()
            || task.indices.iter().any(|i| {
                *i >= if task.recall {
                    topic.recall.len()
                } else {
                    topic.exercises.len()
                }
            })
        {
            return false;
        }
    }
    session
        .tasks
        .get(session.position)
        .map_or(session.part == 0, |task| session.part < task.indices.len())
}

pub struct SubmissionTime<'a> {
    pub day: u64,
    pub date: &'a str,
    pub timestamp: i64,
}
pub fn record_submission(
    state: &mut State,
    task: &Task,
    index: usize,
    raw: &crate::progress::Input,
    context: assessment::Context,
    at: SubmissionTime<'_>,
) -> bool {
    let SubmissionTime {
        day,
        date,
        timestamp,
    } = at;
    let language = if task.subject == "math" {
        state.math_language
    } else {
        crate::language::Language::Hindi
    };
    let topic = topic(task, language);
    if let crate::progress::Input::Submit(ink)
    | crate::progress::Input::SubmitSolution { ink, .. } = raw
    {
        if !ink.iter().any(|cell| !cell.is_empty()) {
            return false;
        }
        if let Some(w) = kind_for(topic, index, task.recall)
            .and_then(|k| k.writing(content::Paper::for_subject(&task.subject)))
        {
            if w.paper == content::Paper::English
                && w.lines > 1
                && (ink.len() != w.lines || ink.iter().any(Vec::is_empty))
            {
                return false;
            }
        }
    }
    let Some(a) = assessment::attempt(
        crate::assessment::AttemptTarget {
            subject: &task.subject,
            topic,
            index,
            recall: task.recall,
        },
        raw,
        context,
        "adaptive",
        task.reason == Reason::Review,
        crate::assessment::AttemptTime { day, timestamp },
    ) else {
        return false;
    };
    if !state.evidence.record(a) {
        return false;
    }
    if !task.recall {
        if let (
            Some(w),
            crate::progress::Input::Submit(ink)
            | crate::progress::Input::SubmitSolution { ink, .. },
        ) = (
            topic.exercises[index]
                .kind
                .writing(content::Paper::for_subject(&task.subject)),
            raw,
        ) {
            let sample = state::Sample {
                paper: w.paper,
                label: format!("{} · {}", topic.title, w.label),
                model: w.model.into(),
                solution: w.solution.map(str::to_owned),
                correct: match raw {
                    crate::progress::Input::SubmitSolution { correct, .. } => Some(*correct),
                    _ => None,
                },
                ink: ink.clone(),
                saved_on: Some(date.to_owned()),
                lines: w.lines,
            };
            state
                .history
                .entry(format!(
                    "{}/{}/{}",
                    task.subject,
                    topic.progress_id(),
                    topic.exercises[index].id
                ))
                .or_default()
                .push(sample);
        }
    }
    true
}
