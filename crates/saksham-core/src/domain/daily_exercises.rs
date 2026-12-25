//! Stable source identities and daily learning transitions.
use crate::{
    activity::ActivityDraft,
    basic,
    content::{self, Kind, Topic},
    curriculum,
    language::Language,
    progress::{Input, Outcome, Step},
    state::{self, Ink, Session, State, Stroke},
    worksheets,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::LazyLock,
};
pub const VERSION: u32 = 2;
pub const SUBJECTS: [&str; 4] = ["en", "hi", "math", "basic"];

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Source {
    Lesson {
        topic: String,
        index: usize,
        recall: bool,
    },
    Worksheet {
        sheet: String,
        index: usize,
    },
    Basic {
        index: usize,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Task {
    pub id: String,
    pub subject: String,
    pub grade: u8,
    pub goal: String,
    pub source_label: String,
    pub source: Source,
}

impl Task {
    pub fn number(&self) -> usize {
        match self.source {
            Source::Lesson { index, .. }
            | Source::Worksheet { index, .. }
            | Source::Basic { index } => index + 1,
        }
    }
}

#[derive(Clone, Serialize)]
pub struct Day {
    pub number: usize,
    pub tasks: Vec<Task>,
}

#[derive(Serialize)]
pub struct Manifest {
    pub id: PlanId,
    pub version: u32,
    pub days: Vec<Day>,
}

pub fn topic(subject: &str, id: &str, language: Language) -> &'static Topic {
    let topic = content::BUNDLED
        .iter()
        .find(|s| s.id == subject)
        .unwrap()
        .topics
        .iter()
        .find(|t| t.id == id)
        .unwrap();
    if subject == "math" && language == Language::English {
        content::english_math_topic(topic)
    } else {
        topic
    }
}

pub fn lesson_units(subject: &str, grade: u8) -> Vec<Vec<Task>> {
    let bundled = content::BUNDLED.iter().find(|s| s.id == subject).unwrap();
    let mut topics: Vec<_> = bundled.topics.iter().filter(|t| t.grade == grade).collect();
    topics.sort_by_key(|t| curriculum::order(subject, t));
    let mut units: Vec<Vec<Task>> = Vec::new();
    for t in topics {
        for (index, exercise) in t.exercises.iter().enumerate() {
            let task = Task {
                id: format!("lesson/{subject}/{}/{}/{}", t.id, t.revision, exercise.id),
                subject: subject.into(),
                grade,
                goal: t.title.clone(),
                source_label: format!(
                    "Lesson · {} · {}",
                    curriculum::chapter(subject, t).1,
                    t.title
                ),
                source: Source::Lesson {
                    topic: t.id.clone(),
                    index,
                    recall: false,
                },
            };
            // A revision needs the composition before it. Never split this chain across days.
            if matches!(exercise.kind, Kind::Revise(..)) {
                units
                    .last_mut()
                    .expect("revision follows writing")
                    .push(task);
            } else {
                units.push(vec![task]);
            }
        }
        for index in 0..t.recall.len() {
            units.push(vec![Task {
                id: format!("recall/{subject}/{}/{}/{index}", t.id, t.revision),
                subject: subject.into(),
                grade,
                goal: t.title.clone(),
                source_label: format!("Recall · {}", t.title),
                source: Source::Lesson {
                    topic: t.id.clone(),
                    index,
                    recall: true,
                },
            }]);
        }
    }
    for sheet in worksheets::SHEETS
        .iter()
        .filter(|s| s.subject == subject && s.grade == grade)
    {
        for index in 0..sheet.tasks.len() {
            units.push(vec![Task {
                id: format!("worksheet/{}/{index}", sheet.id),
                subject: subject.into(),
                grade,
                goal: sheet.title.clone(),
                source_label: format!("{} · {}", sheet.pack, sheet.title),
                source: Source::Worksheet {
                    sheet: sheet.id.clone(),
                    index,
                },
            }]);
        }
    }
    units
}

pub fn build_manifest() -> Manifest {
    let mut days: Vec<_> = (1..=60)
        .map(|number| Day {
            number,
            tasks: vec![],
        })
        .collect();
    for grade in [1, 2] {
        for subject in ["en", "hi", "math"] {
            let units = lesson_units(subject, grade);
            assert!(units.len() >= 30, "each class needs 30 practice units");
            let mut remaining: usize = units.iter().map(Vec::len).sum();
            let mut position = 0;
            for day in 0..30 {
                let days_left = 30 - day;
                let target = remaining.div_ceil(days_left);
                let mut count = 0;
                while position < units.len()
                    && (count == 0 || count < target)
                    && units.len() - position >= days_left
                {
                    let unit = &units[position];
                    days[(grade as usize - 1) * 30 + day]
                        .tasks
                        .extend(unit.iter().cloned());
                    count += unit.len();
                    position += 1;
                }
                remaining -= count;
            }
            assert_eq!(position, units.len());
        }
    }
    for (index, sheet) in basic::SHEETS.iter().enumerate() {
        let day = index * 60 / basic::SHEETS.len();
        days[day].tasks.push(Task {
            id: format!("basic/{}/{}", sheet.page, sheet.row),
            subject: "basic".into(),
            grade: if day < 30 { 1 } else { 2 },
            goal: "Pencil control · पेंसिल नियंत्रण".into(),
            source_label: format!("Basic · Page {} · Band {}", sheet.page, sheet.row),
            source: Source::Basic { index },
        });
    }
    Manifest {
        id: PlanId::Combined,
        version: VERSION,
        days,
    }
}

pub static PLAN: LazyLock<Manifest> = LazyLock::new(build_manifest);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanId {
    #[default]
    Combined,
    Class1,
    Class2,
}
impl PlanId {
    pub fn label(self) -> &'static str {
        match self {
            Self::Combined => "Combined · 60 days",
            Self::Class1 => "Class 1 · 30 days",
            Self::Class2 => "Class 2 · 60 days",
        }
    }
    pub fn manifest(self) -> &'static Manifest {
        match self {
            Self::Combined => &PLAN,
            Self::Class1 => &CLASS1,
            Self::Class2 => &CLASS2,
        }
    }
}
pub fn class_manifest(id: PlanId) -> Manifest {
    if id == PlanId::Class1 {
        return Manifest {
            id,
            version: VERSION,
            days: PLAN.days[..30].to_vec(),
        };
    }
    let mut days: Vec<_> = (1..=60)
        .map(|number| Day {
            number,
            tasks: vec![],
        })
        .collect();
    for subject in ["en", "hi", "math"] {
        let units = lesson_units(subject, 2);
        let mut remaining: usize = units.iter().map(Vec::len).sum();
        let mut position = 0;
        if units.len() < 60 {
            for (i, unit) in units.iter().enumerate() {
                days[i * 60 / units.len()]
                    .tasks
                    .extend(unit.iter().cloned());
            }
            continue;
        }
        for (day, slot) in days.iter_mut().enumerate() {
            let days_left = 60 - day;
            let target = remaining.div_ceil(days_left);
            let mut count = 0;
            while position < units.len()
                && (count == 0 || count < target)
                && units.len() - position >= days_left
            {
                count += units[position].len();
                slot.tasks.extend(units[position].iter().cloned());
                position += 1;
            }
            remaining -= count;
        }
        assert_eq!(position, units.len());
    }
    let basic: Vec<_> = PLAN.days[30..]
        .iter()
        .flat_map(|d| &d.tasks)
        .filter(|t| t.subject == "basic")
        .collect();
    for (i, task) in basic.iter().enumerate() {
        days[i * 60 / basic.len()].tasks.push((*task).clone());
    }
    Manifest {
        id,
        version: VERSION,
        days,
    }
}
pub static CLASS1: LazyLock<Manifest> = LazyLock::new(|| class_manifest(PlanId::Class1));
pub static CLASS2: LazyLock<Manifest> = LazyLock::new(|| class_manifest(PlanId::Class2));

#[derive(Clone, Serialize, Deserialize)]
pub struct Location {
    pub day: usize,
    pub active: Option<String>,
    pub paused: bool,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Progress {
    #[serde(skip)]
    pub render_revision: u64,
    pub version: u32,
    #[serde(default)]
    pub selected_plan: PlanId,
    #[serde(default)]
    pub locations: BTreeMap<PlanId, Location>,
    pub day: usize,
    pub active: Option<String>,
    pub paused: bool,
    #[serde(default)]
    pub attempt: u32,
    pub completed: BTreeSet<String>,
    #[serde(default)]
    pub retrying: BTreeSet<String>,
    pub worksheets: BTreeMap<String, worksheets::Draft>,
    pub pencil: BTreeMap<String, Vec<Stroke>>,
    pub lessons: State,
    #[serde(default)]
    pub answers: BTreeMap<String, ActivityDraft>,
    #[serde(default)]
    pub corrections: Vec<String>,
    #[serde(default)]
    pub helpers: BTreeMap<String, state::HelperDraft>,
}

// Every edit increments this transient revision, including edits to nested lesson State.
impl PartialEq for Progress {
    fn eq(&self, other: &Self) -> bool {
        self.render_revision == other.render_revision
    }
}

impl Default for Progress {
    fn default() -> Self {
        Self {
            render_revision: 0,
            version: VERSION,
            selected_plan: PlanId::Combined,
            locations: BTreeMap::new(),
            day: 1,
            active: None,
            paused: false,
            attempt: 0,
            completed: BTreeSet::new(),
            retrying: BTreeSet::new(),
            worksheets: BTreeMap::new(),
            pencil: BTreeMap::new(),
            lessons: State::default(),
            answers: BTreeMap::new(),
            corrections: Vec::new(),
            helpers: BTreeMap::new(),
        }
    }
}

impl Progress {
    pub fn remember_correction(&mut self, id: &str, required: bool) {
        if required {
            self.corrections.retain(|saved| saved != id);
            self.corrections.push(id.to_owned());
            self.completed.remove(id);
        } else {
            self.corrections.retain(|saved| saved != id);
        }
    }

    pub fn correction(&self, day: Option<usize>, subject: Option<&str>) -> Option<(usize, String)> {
        self.corrections.iter().rev().find_map(|id| {
            self.plan()
                .days
                .iter()
                .filter(|d| day.is_none_or(|n| n == d.number))
                .find_map(|d| {
                    d.tasks
                        .iter()
                        .find(|t| &t.id == id && subject.is_none_or(|s| t.subject == s))
                        .map(|t| (d.number, t.id.clone()))
                })
        })
    }

    pub fn resume_correction(&mut self) {
        if let Some((day, id)) = self.correction(None, None) {
            self.day = day;
            self.active = Some(id);
        }
    }

    pub fn plan(&self) -> &'static Manifest {
        self.selected_plan.manifest()
    }
    pub fn switch_plan(&mut self, id: PlanId) {
        if self.selected_plan == id {
            return;
        }
        self.locations.insert(
            self.selected_plan,
            Location {
                day: self.day,
                active: self.active.clone(),
                paused: self.paused,
            },
        );
        let location = self.locations.get(&id).cloned().unwrap_or(Location {
            day: 1,
            active: None,
            paused: false,
        });
        self.selected_plan = id;
        self.day = location.day;
        self.active = location.active;
        self.paused = location.paused;
        self.attempt += 1;
        self.resume_correction();
    }
    pub fn day_complete(&self, day: &Day) -> bool {
        day.tasks.iter().all(|t| self.completed.contains(&t.id))
    }
    pub fn next_day(&self) -> usize {
        self.plan()
            .days
            .iter()
            .find(|d| !self.day_complete(d))
            .map_or(self.plan().days.len(), |d| d.number)
    }
    pub fn advance(&mut self, task: &Task) {
        if self.corrections.contains(&task.id) {
            return;
        }
        self.completed.insert(task.id.clone());
        self.retrying.remove(&task.id);
        let tasks = &self.plan().days[self.day - 1].tasks;
        let start = tasks.iter().position(|t| t.id == task.id).unwrap() + 1;
        // Stay within the selected subject; the day overview is always the return point.
        self.active = tasks[start..]
            .iter()
            .find(|t| t.subject == task.subject && !self.completed.contains(&t.id))
            .map(|t| t.id.clone());
        self.paused = false;
    }

    pub fn retry(&mut self, task: &Task) {
        self.retrying.insert(task.id.clone());
        self.answers.remove(&task.id);
        self.helpers.remove(&task.id);
        self.worksheets.remove(&task.id);
        self.pencil.remove(&task.id);
        if let Source::Lesson {
            topic: id,
            index,
            recall: false,
        } = &task.source
        {
            let topic = topic(&task.subject, id, Language::Hindi);
            let step = Step {
                subject: &task.subject,
                topic,
                index: *index,
                review: false,
            };
            self.lessons.sessions.remove(&step.session_key());
            self.lessons
                .samples
                .remove(&format!("{}/{}", step.key(), topic.exercises[*index].id));
        }
        self.attempt += 1;
        self.paused = false;
    }

    pub fn lesson_ink(&self, task: &Task, step: &Step<'_>) -> Ink {
        let draft = step.ink(&self.lessons);
        if draft.iter().any(|cell| !cell.is_empty())
            || !self.completed.contains(&task.id)
            || self.retrying.contains(&task.id)
        {
            return draft;
        }
        self.lessons
            .history
            .get(&format!(
                "{}/{}",
                step.key(),
                step.topic.exercises[step.index].id
            ))
            .and_then(|samples| samples.last())
            .map_or(draft, |sample| sample.ink.clone())
    }

    pub fn lesson_input(
        &mut self,
        task: &Task,
        input: Input,
        language: Language,
        today: u64,
        date: &str,
        timestamp: i64,
    ) -> bool {
        if matches!(input.raw(), Input::SubmitSolution { correct: false, .. }) {
            self.remember_correction(&task.id, true);
            return true;
        }
        if !input.is_draft() && self.corrections.contains(&task.id) {
            return false;
        }
        let Source::Lesson {
            topic: id,
            index,
            recall: false,
        } = &task.source
        else {
            return false;
        };
        let topic = topic(&task.subject, id, language);
        let step = Step {
            subject: &task.subject,
            topic,
            index: *index,
            review: false,
        };
        let draft = input.is_draft();
        if let Input::Helper(ref helper) = input {
            self.helpers.insert(task.id.clone(), helper.clone());
        }
        let key = step.session_key();
        let session = self
            .lessons
            .sessions
            .entry(key.clone())
            .or_insert_with(|| Session::new(task.subject.clone(), topic.progress_id(), false));
        session.step = *index;
        session.helper = self.helpers.get(&task.id).cloned();
        if let Some(outcome) = step.apply(&mut self.lessons, input, today, date, timestamp) {
            if !draft
                && self
                    .lessons
                    .sessions
                    .get(&key)
                    .is_none_or(|s| s.step > *index)
            {
                self.advance(task);
            }
            if outcome == Outcome::Break && self.active.is_some() {
                self.paused = true;
            }
            true
        } else {
            false
        }
    }
}

pub fn restore(mut progress: Progress) -> Result<Progress, String> {
    // V1 source IDs and work remain unchanged; navigation belonged to Combined.
    if progress.version == 1 {
        progress.version = VERSION;
        progress.selected_plan = PlanId::Combined;
        progress.locations.clear();
    }
    if progress.version != VERSION {
        return Err(
            "This saved plan uses a different version. Its work has been preserved.".into(),
        );
    }
    if !(1..=progress.plan().days.len()).contains(&progress.day) {
        return Err("Saved day is invalid. Its work has been preserved.".into());
    }
    let ids: BTreeSet<_> = PLAN
        .days
        .iter()
        .flat_map(|d| d.tasks.iter().map(|t| t.id.as_str()))
        .collect();
    if progress
        .completed
        .iter()
        .any(|id| !ids.contains(id.as_str()))
        || progress.active.as_ref().is_some_and(|id| {
            !progress.plan().days[progress.day - 1]
                .tasks
                .iter()
                .any(|t| &t.id == id)
        })
    {
        return Err(
            "Saved task references do not match this plan. Its work has been preserved.".into(),
        );
    }
    for (id, location) in &progress.locations {
        if !(1..=id.manifest().days.len()).contains(&location.day)
            || location.active.as_ref().is_some_and(|task| {
                !id.manifest().days[location.day - 1]
                    .tasks
                    .iter()
                    .any(|t| &t.id == task)
            })
        {
            return Err("Saved plan location is invalid. Its work has been preserved.".into());
        }
    }
    // Recover older saves whose wrong choice was allowed to count as complete.
    for task in PLAN.days.iter().flat_map(|d| &d.tasks) {
        let Some(draft) = progress.answers.get(&task.id) else {
            continue;
        };
        let answer = match &task.source {
            Source::Lesson {
                topic: id,
                index,
                recall,
            } => {
                let topic = topic(&task.subject, id, Language::Hindi);
                if *recall {
                    Some(topic.recall[*index].answer)
                } else {
                    match &topic.exercises[*index].kind {
                        Kind::Choice(q)
                        | Kind::Picture(_, q)
                        | Kind::Read(_, q)
                        | Kind::Answer(_, q)
                        | Kind::Listen(_, q)
                        | Kind::Count { question: q, .. } => Some(q.answer),
                        _ => None,
                    }
                }
            }
            _ => None,
        };
        let required = draft.correction_required
            || answer
                .is_some_and(|answer| draft.selected.is_some_and(|selected| selected != answer));
        if required && !progress.corrections.contains(&task.id) {
            progress.remember_correction(&task.id, true);
        }
    }
    progress.resume_correction();
    Ok(progress)
}
