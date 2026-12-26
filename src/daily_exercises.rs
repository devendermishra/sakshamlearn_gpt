//! Offline, subject-only curriculum. Source IDs, rather than catalog positions, identify work.
use crate::{
    activity::{Activity, ActivityDraft, ActivityMemory},
    basic,
    content::{Kind, Paper},
    language::Language,
    progress::{Input, Step},
    state::Ink,
    worksheets,
};
use dioxus::prelude::*;
use saksham_core::handwriting::PaperScale;
use std::path::{Path, PathBuf};

#[cfg(test)]
use saksham_core::daily_exercises::Location;
use saksham_core::daily_exercises::*;

fn load(path: &Path) -> Result<Progress, String> {
    saksham_core::daily_exercises::restore(
        crate::infrastructure::storage::load_local(path).map_err(|e| e.to_string())?,
    )
}

fn subject_name(subject: &str) -> &'static str {
    match subject {
        "en" => "English",
        "hi" => "हिंदी",
        "math" => "Mathematics · गणित",
        _ => "Basic · बुनियादी अभ्यास",
    }
}

#[component]
pub fn DailyExercises(
    directory: PathBuf,
    math_language: Language,
    scale: PaperScale,
    evidence_save: Callback<Vec<crate::assessment::Attempt>, Result<(), String>>,
) -> Element {
    let path = directory.join("daily-exercises.json");
    let (mut progress, loaded) = crate::persistence::use_loaded(|| load(&path));
    let error = loaded.as_ref().err().cloned();
    let writable = loaded.is_ok();
    let mut failed = use_signal(|| false);
    let mut pending_evidence = use_signal(|| None::<Progress>);
    let save_progress = crate::persistence::use_saver(path.clone(), failed);
    let persist = use_callback(move |next: Progress| {
        let revision = progress.peek().render_revision;
        let result = saksham_core::application::daily::commit(
            next,
            writable,
            revision,
            &mut |attempts| evidence_save.call(attempts),
            &mut |snapshot| save_progress.call(snapshot),
        );
        match result {
            Ok(Some(next)) => {
                pending_evidence.set(None);
                progress.set(next);
            }
            Ok(None) => {}
            Err(pending) => {
                pending_evidence.set(Some(*pending.candidate));
                failed.set(true);
            }
        }
    });
    use_effect(move || {
        if writable
            && evidence_save
                .call(
                    progress
                        .peek()
                        .lessons
                        .evidence
                        .attempts
                        .values()
                        .cloned()
                        .collect(),
                )
                .is_err()
        {
            failed.set(true);
        }
    });
    if let Some(error) = error {
        return rsx! { section { h1 { "Daily exercise plans · रोज़ के अभ्यास" }
        p { role: "alert", "Saved practice could not be opened. सहेजा अभ्यास नहीं खुला। {error}" } } };
    }
    let current = progress.read();
    let plan = current.plan();
    let day = &plan.days[current.day - 1];
    let grade = match current.selected_plan {
        PlanId::Combined => {
            if day.number <= 30 {
                1
            } else {
                2
            }
        }
        PlanId::Class1 => 1,
        PlanId::Class2 => 2,
    };
    let active = current
        .active
        .as_ref()
        .and_then(|id| day.tasks.iter().find(|t| &t.id == id))
        .cloned();
    let finished_days = plan.days.iter().filter(|d| current.day_complete(d)).count();
    rsx! {
        section { class: "daily-pane", "data-plan-version": "{VERSION}",
            h1 { "Daily exercise plans · रोज़ के अभ्यास" }
            nav { class: "actions", aria_label: "Choose a lesson plan",
                for id in [PlanId::Combined, PlanId::Class1, PlanId::Class2] {
                    button { disabled: crate::exercise_lock::locked(), aria_pressed: current.selected_plan == id,
                        onclick: crate::exercise_lock::guard(move |_| { let mut n=progress(); n.switch_plan(id); persist.call(n); }),
                        "{id.label()}"
                    }
                }
            }
            h2 { "{current.selected_plan.label()}" }
            p { "{finished_days} / {plan.days.len()} days complete · दिन पूरे" }
            if failed() {
                p { role: "alert", "Work could not be saved. काम सहेजा नहीं गया।" }
                button { onclick: move |_| persist.call(pending_evidence().unwrap_or_else(&*progress)), "Retry save · फिर सहेजें" }
            }
            if let Some(task) = active {
                nav { class: "actions",
                    button { disabled: crate::exercise_lock::locked(), onclick: crate::exercise_lock::guard(move |_| { let mut n=progress(); n.active=None; n.paused=false; persist.call(n); }), "Back to day · दिन पर लौटें" }
                    button { onclick: move |_| { let mut n=progress(); n.paused=true; persist.call(n); }, "Take a break · थोड़ा आराम" }
                }
                p { "Day {day.number} · दिन {day.number} · {subject_name(&task.subject)}" }
                h2 { "{task.goal}" }
                p { class: "daily-task-source", "{task.source_label}" }
                p { "Exercise {task.number()} · अभ्यास {task.number()}" }
                if current.completed.contains(&task.id) {
                    p { "✓ Previously completed · पहले पूरा किया" }
                    { let retry_task=task.clone(); rsx! {
                        button { disabled: crate::exercise_lock::locked(), onclick: crate::exercise_lock::guard(move |_| { let mut n=progress(); n.retry(&retry_task); persist.call(n); }), "Try again · फिर अभ्यास करें" }
                    } }
                }
                if current.paused {
                    h2 { "Take a short break · थोड़ा आराम करें" }
                    button { class: "primary", onclick: move |_| { let mut n=progress(); n.paused=false; persist.call(n); }, "Continue · जारी रखें" }
                } else {
                    TaskRunner { key: "{task.id}-{current.attempt}", task: task.clone(), progress: progress(), persist, math_language, scale }
                }
            } else {
                button { disabled: crate::exercise_lock::locked(), class: "primary", onclick: crate::exercise_lock::guard(move |_| {
                    let mut n=progress(); n.day=n.next_day(); n.active=None; n.resume_correction(); persist.call(n);
                }), "Continue next unfinished day · अगला अधूरा दिन" }
                details {
                    summary { "Choose a day · दिन चुनें" }
                    nav { class: "daily-days", aria_label: "Choose a day",
                        for d in &plan.days {
                            button { disabled: crate::exercise_lock::locked(), "data-day": "{d.number}", aria_pressed: current.day==d.number,
                                onclick: crate::exercise_lock::guard(move |_| { let mut n=progress(); n.day=d.number; n.active=None; n.paused=false; persist.call(n); }),
                                "{d.number}" if current.day_complete(d) { " ✓" }
                            }
                        }
                    }
                }
                h2 { "Day {day.number} · दिन {day.number} · Class {grade}" }
                p { "{day.tasks.iter().filter(|t| current.completed.contains(&t.id)).count()} / {day.tasks.len()} tasks complete · अभ्यास पूरे" }
                if current.day_complete(day) { p { role: "status", "✓ Day complete · दिन पूरा" } }
                div { class: "daily-sections",
                    for subject in SUBJECTS {
                        section { class: "daily-subject", "data-daily-subject": subject,
                            h2 { "{subject_name(subject)}" }
                            p { "{day.tasks.iter().filter(|t| t.subject==subject && current.completed.contains(&t.id)).count()} / {day.tasks.iter().filter(|t| t.subject==subject).count()} tasks · अभ्यास" }
                            button { disabled: crate::exercise_lock::locked() || !day.tasks.iter().any(|t| t.subject==subject), class: "primary", onclick: crate::exercise_lock::guard(move |_| {
                                let mut n=progress();
                                let tasks=&n.plan().days[n.day-1].tasks;
                                n.active=n.correction(Some(n.day), Some(subject)).map(|(_, id)| id).or_else(|| tasks.iter().find(|t| t.subject==subject && !n.completed.contains(&t.id))
                                    .or_else(|| tasks.iter().find(|t| t.subject==subject)).map(|t| t.id.clone()));
                                persist.call(n);
                            }), "Start / Resume · शुरू / जारी" }
                            details { summary { "Goals and exercises · लक्ष्य और अभ्यास" }
                                div { class: "daily-goals",
                                    for task in day.tasks.iter().filter(|t| t.subject==subject) {
                                        { let id=task.id.clone(); rsx! {
                                            button { disabled: crate::exercise_lock::locked(), "data-task-id": "{task.id}", onclick: crate::exercise_lock::guard(move |_| { let mut n=progress(); n.active=Some(n.correction(Some(n.day), Some(&task.subject)).map_or_else(|| id.clone(), |(_, id)| id)); persist.call(n); }),
                                                if current.completed.contains(&task.id) { "✓ " }
                                                "{task.goal} · {task.source_label} · #{task.number()}"
                                            }
                                        } }
                                    }
                                }
                            }
                        }
                    }
                }
                details { class: "daily-coverage",
                    summary { "Coverage inventory · लक्ष्य सूची" }
                    p { "English, हिंदी, Mathematics and Basic · All learning goals and activities · सभी लक्ष्य और अभ्यास" }
                    for d in &plan.days {
                        details {
                            summary { "Day {d.number} · {d.tasks.len()} tasks" }
                            for subject in SUBJECTS {
                                h3 { "{subject_name(subject)}" }
                                for (label, count) in inventory(d, subject) { p { "{label} · {count} tasks" } }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn inventory(day: &Day, subject: &str) -> Vec<(String, usize)> {
    let mut groups: Vec<(String, usize)> = vec![];
    for task in day.tasks.iter().filter(|t| t.subject == subject) {
        if let Some((label, count)) = groups
            .last_mut()
            .filter(|(label, _)| label == &task.source_label)
        {
            let _ = label;
            *count += 1;
        } else {
            groups.push((task.source_label.clone(), 1));
        }
    }
    groups
}

#[component]
fn TaskRunner(
    task: Task,
    progress: Progress,
    persist: Callback<Progress>,
    math_language: Language,
    scale: PaperScale,
) -> Element {
    let rough_key = (task.subject == "math").then(|| format!("daily-{}", task.id));
    use_context_provider(|| crate::writing::AvailableWidth(true));
    let memory = use_signal(|| progress.answers.get(&task.id).cloned().unwrap_or_default());
    use_context_provider(|| ActivityMemory(memory));
    use_context_provider(|| crate::activity::RequireCorrect);
    let answer_id = task.id.clone();
    let answer_progress = progress.clone();
    let save_answer = use_callback(move |draft: ActivityDraft| {
        if answer_progress.answers.get(&answer_id) != Some(&draft)
            && draft != ActivityDraft::default()
        {
            let mut next = answer_progress.clone();
            next.remember_correction(&answer_id, draft.correction_required);
            next.answers.insert(answer_id.clone(), draft);
            persist.call(next);
        }
    });
    use_effect(move || save_answer.call(memory()));
    let pending_answer = use_signal(|| None::<String>);
    let language = match task.subject.as_str() {
        "hi" => Language::Hindi,
        "math" => math_language,
        _ => Language::English,
    };
    let next = progress.clone();
    let done_task = task.clone();
    let done = use_callback(crate::exercise_lock::guard(move |_| {
        let mut n = next.clone();
        n.advance(&done_task);
        persist.call(n);
    }));
    match &task.source {
        Source::Basic { index } => {
            let sheet = &basic::SHEETS[*index];
            let initial = progress.pencil.get(&task.id).cloned().unwrap_or_default();
            let id = task.id.clone();
            rsx! { div { class: "daily-task",
                crate::exercise_lock::LockControl { language }
                p { "Start at the marker and follow the path with your pen. निशान से पथ पर पेन चलाएँ।" }
                basic::PencilCanvas { src: basic::artwork(&sheet.file), fit_page: sheet.row==0,
                    crop: basic::pattern_crop(sheet.page), initial, language,
                    on_edit: move |strokes| { let mut n=progress.clone(); n.pencil.insert(id.clone(),strokes); persist.call(n); } }
                button { disabled: crate::exercise_lock::locked(), class: "primary", onclick: crate::exercise_lock::guard(move |_| done.call(())), "Mark complete · पूरा चिह्नित करें" }
            } }
        }
        Source::Worksheet { sheet, index } => {
            let sheet = worksheets::SHEETS
                .iter()
                .position(|s| &s.id == sheet)
                .unwrap();
            let source = &worksheets::SHEETS[sheet];
            let index = *index;
            let id = task.id.clone();
            rsx! { div { class: "daily-task",
                worksheets::Exercise { rough_key, sheet, position: index, language, scale,
                    draft: progress.worksheets.get(&task.id).cloned().unwrap_or_default(), pending_answer,
                    on_edit: move |draft| {
                        let mut n=progress.clone();
                        if let Some(required) = worksheets::needs_correction(&source.tasks[index].action, &draft) {
                            n.remember_correction(&id, required);
                        }
                        n.worksheets.insert(id.clone(),draft); persist.call(n);
                    },
                    on_next: move |_| done.call(()) }
                if !source.adult.is_empty() || !source.tasks[index].key.is_empty() {
                    details { summary { "For grown-ups · बड़ों के लिए" }
                        p { "{source.adult}" } p { "{source.tasks[index].key}" }
                    }
                }
            } }
        }
        Source::Lesson {
            topic: id,
            index,
            recall,
        } => {
            let topic = topic(&task.subject, id, language);
            let index = *index;
            if *recall {
                return rsx! { Activity { rough_key, kind: Kind::Choice(topic.recall[index].clone()), initial: Ink::new(), scale, language, recall: true,
                on_input: move |input: Input| {
                    if crate::exercise_lock::locked() { return; }
                    let (input,context) = input.unpack();
                    if matches!(input,Input::Answer(_)) {
                        let mut n = progress.clone();
                        if let Some(a) = crate::assessment::attempt(crate::assessment::AttemptTarget { subject: &task.subject, topic, index, recall: true }, &input, context.unwrap_or_default(), "daily-plan", false, crate::assessment::AttemptTime { day: crate::infrastructure::clock::day(), timestamp: crate::infrastructure::clock::timestamp() }) { n.lessons.evidence.record(a); }
                        n.advance(&task); persist.call(n);
                    }
                } } };
            }
            let step = Step {
                subject: &task.subject,
                topic,
                index,
                review: false,
            };
            let initial = progress.lesson_ink(&task, &step);
            let revision_source = step
                .revision_source(&progress.lessons)
                .map(|(ink, lines)| (ink.clone(), lines));
            let helper_draft = progress.helpers.get(&task.id).cloned().unwrap_or_default();
            let exercise = &topic.exercises[index];
            rsx! { Activity { rough_key, kind: exercise.kind.clone(), picture: exercise.picture.clone().or_else(||crate::pictures::for_kind(&exercise.kind).map(str::to_owned)),
                initial, scale, language, helper_draft, revision_source,
                handwriting: task.subject=="en", ruled_paper: Paper::for_subject(&task.subject),
                on_input: move |input: Input| {
                    if !input.is_draft() && crate::exercise_lock::locked() { return; }
                    let mut n=progress.clone();
                    if n.lesson_input(&task,input,language, crate::infrastructure::clock::day(), &crate::infrastructure::clock::sample_date(), crate::infrastructure::clock::timestamp()) { persist.call(n); }
                }
            } }
        }
    }
}

#[cfg(test)]
use crate::{
    content, curriculum,
    state::{self, State},
};
#[cfg(test)]
use std::collections::{BTreeMap, BTreeSet};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn class_plan_coverage_order_and_dependencies() {
        for (id, grade, length) in [(PlanId::Class1, 1, 30), (PlanId::Class2, 2, 60)] {
            let plan = id.manifest();
            assert_eq!(plan.days.len(), length);
            let expected: BTreeSet<_> = PLAN
                .days
                .iter()
                .flat_map(|d| &d.tasks)
                .filter(|t| t.grade == grade)
                .map(|t| t.id.clone())
                .collect();
            let tasks: Vec<_> = plan.days.iter().flat_map(|d| &d.tasks).collect();
            let actual: BTreeSet<_> = tasks.iter().map(|t| t.id.clone()).collect();
            assert_eq!(actual, expected);
            assert_eq!(tasks.len(), actual.len());
            for subject in SUBJECTS {
                let source: Vec<_> = PLAN
                    .days
                    .iter()
                    .flat_map(|d| &d.tasks)
                    .filter(|t| t.grade == grade && t.subject == subject)
                    .map(|t| &t.id)
                    .collect();
                let scheduled: Vec<_> = tasks
                    .iter()
                    .filter(|t| t.subject == subject)
                    .map(|t| &t.id)
                    .collect();
                assert_eq!(source, scheduled);
            }
            for (i, day) in plan.days.iter().enumerate() {
                assert_eq!(day.number, i + 1);
                assert!(!day.tasks.is_empty());
                for task in &day.tasks {
                    assert_eq!(task.grade, grade);
                    if let Source::Lesson {
                        topic: id,
                        index,
                        recall: false,
                    } = &task.source
                    {
                        if matches!(
                            topic(&task.subject, id, Language::English).exercises[*index].kind,
                            Kind::Revise(..)
                        ) {
                            assert!(day.tasks.iter().any(|t| matches!(&t.source,
                                Source::Lesson { topic: before, index: i, recall: false } if before == id && i+1 == *index)));
                        }
                    }
                }
            }
            assert_eq!(
                serde_json::to_string(plan).unwrap(),
                serde_json::to_string(&class_manifest(id)).unwrap()
            );
        }
        assert_eq!(
            serde_json::to_string(&CLASS1.days).unwrap(),
            serde_json::to_string(&PLAN.days[..30]).unwrap()
        );
        assert!(CLASS2
            .days
            .iter()
            .any(|d| !d.tasks.iter().any(|t| t.subject == "basic")));
    }

    #[test]
    fn shared_completion_locations_and_drafts_survive_restart() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("daily-exercises.json");
        for (id, combined_day) in [(PlanId::Class1, 1), (PlanId::Class2, 31)] {
            let mut p = Progress {
                day: combined_day,
                ..Progress::default()
            };
            let task = PLAN.days[combined_day - 1].tasks[0].clone();
            p.active = Some(task.id.clone());
            let strokes = vec![vec![[0.2, 0.3], [0.4, 0.5]]];
            p.pencil.insert(task.id.clone(), strokes.clone());
            p.advance(&task);
            let combined_active = p.active.clone();
            p.switch_plan(id);
            assert!(p.completed.contains(&task.id));
            assert_eq!(p.pencil[&task.id], strokes);
            let other = p.plan().days[0]
                .tasks
                .iter()
                .find(|t| t.id != task.id)
                .unwrap()
                .clone();
            p.active = Some(other.id.clone());
            p.paused = true;
            crate::infrastructure::storage::save_local(&path, &p).unwrap();
            p = load(&path).unwrap();
            assert_eq!(p.selected_plan, id);
            assert_eq!(p.active.as_ref(), Some(&other.id));
            assert!(p.paused);
            p.advance(&other);
            p.switch_plan(PlanId::Combined);
            assert_eq!(p.day, combined_day);
            assert_eq!(p.active, combined_active);
            assert!(p.completed.contains(&other.id));
            assert_eq!(p.completed.len(), 2);
            p.retry(&task);
            p.advance(&task);
            assert_eq!(p.completed.len(), 2);
            p.switch_plan(PlanId::Class2);
            let day = CLASS2
                .days
                .iter()
                .find(|d| !d.tasks.iter().any(|t| t.subject == "basic"))
                .unwrap();
            p.day = day.number;
            for t in &day.tasks {
                p.advance(t);
            }
            assert!(p.day_complete(day));
        }
    }

    #[test]
    fn legacy_migration_and_invalid_bookmark_preservation() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("daily-exercises.json");
        let task = &PLAN.days[35].tasks[0];
        let mut p = Progress {
            day: 36,
            active: Some(task.id.clone()),
            paused: true,
            ..Progress::default()
        };
        p.completed.insert(task.id.clone());
        p.worksheets
            .insert(task.id.clone(), worksheets::Draft::default());
        let mut legacy = serde_json::to_value(&p).unwrap();
        legacy["version"] = 1.into();
        legacy.as_object_mut().unwrap().remove("selected_plan");
        legacy.as_object_mut().unwrap().remove("locations");
        let bytes = serde_json::to_vec(&legacy).unwrap();
        std::fs::write(&path, &bytes).unwrap();
        let mut loaded = load(&path).unwrap();
        assert_eq!(loaded.version, VERSION);
        assert_eq!(loaded.selected_plan, PlanId::Combined);
        assert_eq!(loaded.day, 36);
        assert!(loaded.paused);
        assert_eq!(loaded.active, p.active);
        assert_eq!(loaded.completed, p.completed);
        assert!(loaded.worksheets.contains_key(&task.id));
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        loaded.locations.insert(
            PlanId::Class1,
            Location {
                day: 31,
                active: None,
                paused: false,
            },
        );
        crate::infrastructure::storage::save_local(&path, &loaded).unwrap();
        let invalid = std::fs::read(&path).unwrap();
        assert!(load(&path).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), invalid);
    }

    #[test]
    fn complete_subject_only_coverage_and_stable_ids() {
        assert_eq!(PLAN.version, VERSION);
        assert_eq!(PLAN.days.len(), 60);
        let mut ids = BTreeSet::new();
        let mut lessons = BTreeSet::new();
        let mut sheets = BTreeSet::new();
        let mut pencil = Vec::new();
        let mut last_lesson: BTreeMap<(String, u8), (usize, usize)> = BTreeMap::new();
        for day in &PLAN.days {
            for subject in SUBJECTS {
                assert!(
                    day.tasks.iter().any(|t| t.subject == subject),
                    "day {} missing {subject}",
                    day.number
                );
            }
            let basic_count = day.tasks.iter().filter(|t| t.subject == "basic").count();
            assert!((1..=2).contains(&basic_count));
            for task in &day.tasks {
                assert!(ids.insert(task.id.clone()), "duplicate {}", task.id);
                assert!(SUBJECTS.contains(&task.subject.as_str()));
                assert_eq!(task.grade, if day.number <= 30 { 1 } else { 2 });
                match &task.source {
                    Source::Lesson {
                        topic: id,
                        index,
                        recall,
                    } => {
                        let topic = topic(&task.subject, id, Language::Hindi);
                        let list = content::BUNDLED
                            .iter()
                            .find(|s| s.id == task.subject)
                            .unwrap();
                        let mut topics: Vec<_> = list
                            .topics
                            .iter()
                            .filter(|t| t.grade == task.grade)
                            .collect();
                        topics.sort_by_key(|t| curriculum::order(&task.subject, t));
                        let order = topics.iter().position(|t| t.id == *id).unwrap();
                        let step = if *recall {
                            topic.exercises.len() + index
                        } else {
                            *index
                        };
                        let previous =
                            last_lesson.insert((task.subject.clone(), task.grade), (order, step));
                        if let Some(previous) = previous {
                            assert!(previous < (order, step));
                        }
                        if *recall {
                            assert!(topic.recall[*index].valid());
                        } else if matches!(topic.exercises[*index].kind, Kind::Revise(..)) {
                            assert!(day.tasks.iter().any(|t|matches!(&t.source,Source::Lesson{topic:other,index:before,recall:false} if other==id && *before+1==*index)));
                        }
                        assert!(lessons.insert((
                            task.subject.clone(),
                            id.clone(),
                            *recall,
                            *index
                        )));
                    }
                    Source::Worksheet { sheet, index } => {
                        let s = worksheets::SHEETS.iter().find(|s| &s.id == sheet).unwrap();
                        assert!(*index < s.tasks.len());
                        assert_eq!(s.subject, task.subject);
                        assert!(sheets.insert((sheet.clone(), *index)));
                    }
                    Source::Basic { index } => pencil.push(*index),
                }
            }
        }
        for s in content::BUNDLED.iter() {
            for t in &s.topics {
                for index in 0..t.exercises.len() {
                    assert!(lessons.remove(&(s.id.clone(), t.id.clone(), false, index)));
                }
                for index in 0..t.recall.len() {
                    assert!(lessons.remove(&(s.id.clone(), t.id.clone(), true, index)));
                }
            }
        }
        assert!(lessons.is_empty());
        for s in worksheets::SHEETS.iter() {
            for index in 0..s.tasks.len() {
                assert!(sheets.remove(&(s.id.clone(), index)));
            }
        }
        assert!(sheets.is_empty());
        assert_eq!(basic::SHEETS.len(), 68);
        assert_eq!(pencil, (0..68).collect::<Vec<_>>());
        assert_eq!(
            serde_json::to_string(&*PLAN).unwrap(),
            serde_json::to_string(&build_manifest()).unwrap()
        );
    }

    #[test]
    fn wrong_answers_block_completion_and_resume_last_correction() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("daily-exercises.json");
        let tasks: Vec<_> = PLAN
            .days
            .iter()
            .flat_map(|day| day.tasks.iter().map(move |t| (day, t)))
            .filter(|(_, t)| matches!(t.source, Source::Lesson { recall: true, .. }))
            .take(2)
            .collect();
        let mut p = Progress::default();
        for (day, task) in &tasks {
            p.day = day.number;
            p.active = Some(task.id.clone());
            p.answers.insert(
                task.id.clone(),
                ActivityDraft {
                    correction_required: true,
                    ..ActivityDraft::default()
                },
            );
            p.remember_correction(&task.id, true);
            p.advance(task);
            assert!(!p.completed.contains(&task.id));
            assert_eq!(p.active.as_ref(), Some(&task.id));
        }
        p.active = None; // Leaving for the overview must not lose the correction.
        crate::infrastructure::storage::save_local(&path, &p).unwrap();
        let mut p = load(&path).unwrap();
        let (day, task) = tasks[1];
        assert_eq!(p.day, day.number);
        assert_eq!(p.active.as_ref(), Some(&task.id));
        p.answers.get_mut(&task.id).unwrap().correction_required = false;
        p.remember_correction(&task.id, false);
        p.advance(task);
        assert!(p.completed.contains(&task.id));
        p.switch_plan(PlanId::Class1);
        assert_eq!(p.active.as_ref(), Some(&tasks[0].1.id));
    }

    #[test]
    fn legacy_wrong_choice_is_reopened_but_corrected_misses_stay_complete() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("daily-exercises.json");
        let (day, task) = PLAN
            .days
            .iter()
            .find_map(|d| {
                d.tasks
                    .iter()
                    .find(|t| matches!(t.source, Source::Lesson { recall: true, .. }))
                    .map(|t| (d, t))
            })
            .unwrap();
        let Source::Lesson {
            topic: id, index, ..
        } = &task.source
        else {
            unreachable!()
        };
        let answer = topic(&task.subject, id, Language::Hindi).recall[*index].answer;
        let mut p = Progress {
            day: day.number,
            ..Progress::default()
        };
        p.completed.insert(task.id.clone());
        p.answers.insert(
            task.id.clone(),
            ActivityDraft {
                selected: Some((answer + 1) % 2),
                missed: true,
                ..ActivityDraft::default()
            },
        );
        crate::infrastructure::storage::save_local(&path, &p).unwrap();
        let restored = load(&path).unwrap();
        assert!(!restored.completed.contains(&task.id));
        assert_eq!(restored.active.as_ref(), Some(&task.id));
        p.answers.get_mut(&task.id).unwrap().selected = Some(answer);
        crate::infrastructure::storage::save_local(&path, &p).unwrap();
        assert!(load(&path).unwrap().completed.contains(&task.id));
    }

    #[test]
    fn failed_math_submission_cannot_advance() {
        let (day, task) = PLAN
            .days
            .iter()
            .find_map(|d| d.tasks.iter().find(|t| t.subject == "math").map(|t| (d, t)))
            .unwrap();
        let mut p = Progress {
            day: day.number,
            active: Some(task.id.clone()),
            ..Progress::default()
        };
        assert!(p.lesson_input(
            task,
            Input::SubmitSolution {
                ink: vec![],
                correct: false
            },
            Language::English,
            crate::infrastructure::clock::day(),
            &crate::infrastructure::clock::sample_date(),
            crate::infrastructure::clock::timestamp()
        ));
        assert!(!p.completed.contains(&task.id));
        assert_eq!(p.active.as_ref(), Some(&task.id));
        assert!(p.corrections.contains(&task.id));
    }

    #[test]
    fn resume_completion_review_and_storage_errors() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("daily-exercises.json");
        let mut p = load(&path).unwrap();
        assert_eq!(p.next_day(), 1);
        let task = &PLAN.days[0].tasks[0];
        p.active = Some(task.id.clone());
        p.paused = true;
        p.worksheets
            .insert(task.id.clone(), worksheets::Draft::default());
        crate::infrastructure::storage::save_local(&path, &p).unwrap();
        let mut p = load(&path).unwrap();
        assert!(p.paused);
        assert_eq!(p.active.as_ref(), Some(&task.id));
        p.advance(task);
        p.advance(task);
        assert_eq!(p.completed.len(), 1);
        for t in &PLAN.days[0].tasks {
            p.advance(t);
        }
        assert!(p.day_complete(&PLAN.days[0]));
        assert_eq!(p.next_day(), 2);
        assert!(State::default().finished.is_empty());
        p.version = VERSION + 1;
        crate::infrastructure::storage::save_local(&path, &p).unwrap();
        assert!(load(&path).is_err());
        std::fs::write(&path, "{broken").unwrap();
        assert!(load(&path).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{broken");
        assert!(
            crate::infrastructure::storage::save_local(&path.join("not-a-folder"), &p).is_err()
        );
    }

    #[test]
    fn daily_handwriting_and_revision_resume_without_touching_standalone_work() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("daily-exercises.json");
        let (day, task) = PLAN
            .days
            .iter()
            .find_map(|day| {
                day.tasks
                    .iter()
                    .find(|task| {
                        let Source::Lesson {
                            topic: id,
                            index,
                            recall: false,
                        } = &task.source
                        else {
                            return false;
                        };
                        if task.subject != "en" {
                            return false;
                        }
                        let topic = topic("en", id, Language::English);
                        matches!(topic.exercises[*index].kind, Kind::Compose(..))
                            && topic
                                .exercises
                                .get(index + 1)
                                .is_some_and(|e| matches!(e.kind, Kind::Revise(..)))
                    })
                    .map(|task| (day, task))
            })
            .unwrap();
        let Source::Lesson {
            topic: id, index, ..
        } = &task.source
        else {
            unreachable!()
        };
        let t = topic("en", id, Language::English);
        let lines = t.exercises[*index]
            .kind
            .writing(Paper::English)
            .unwrap()
            .lines;
        let ink = vec![vec![vec![[0.2, 0.3], [0.4, 0.5]]]; lines];
        let mut p = Progress {
            day: day.number,
            active: Some(task.id.clone()),
            ..Progress::default()
        };
        assert!(p.lesson_input(
            task,
            Input::Draft(ink.clone()),
            Language::English,
            crate::infrastructure::clock::day(),
            &crate::infrastructure::clock::sample_date(),
            crate::infrastructure::clock::timestamp()
        ));
        assert!(!p.completed.contains(&task.id));
        crate::infrastructure::storage::save_local(&path, &p).unwrap();
        let mut p = load(&path).unwrap();
        let step = Step {
            subject: "en",
            topic: t,
            index: *index,
            review: false,
        };
        assert_eq!(step.ink(&p.lessons), ink);
        assert!(p.lesson_input(
            task,
            Input::Submit(ink.clone()),
            Language::English,
            crate::infrastructure::clock::day(),
            &crate::infrastructure::clock::sample_date(),
            crate::infrastructure::clock::timestamp()
        ));
        assert!(p.completed.contains(&task.id));
        assert_eq!(p.lesson_ink(task, &step), ink);
        let revision = Step {
            index: index + 1,
            ..step
        };
        assert_eq!(revision.revision_source(&p.lessons), Some((&ink, lines)));
        let count = p.completed.len();
        p.retry(task);
        assert_eq!(p.completed.len(), count);
        assert!(step.ink(&p.lessons).is_empty());
        assert!(p.lesson_ink(task, &step).is_empty());
        assert!(!dir.path().join("progress.json").exists());
        assert!(!dir.path().join("basic-pencil.json").exists());
    }

    #[test]
    fn arithmetic_helper_drafts_stay_with_their_daily_exercise() {
        let tasks:Vec<_>=PLAN.days.iter().flat_map(|d|d.tasks.iter().map(move|t|(d,t)))
            .filter(|(_,t)|matches!(&t.source,Source::Lesson{topic:id,index,recall:false}
                if t.subject=="math" && matches!(topic("math",id,Language::Hindi).exercises[*index].kind,Kind::Solve{helper:Some(_),..})))
            .take(2).collect();
        assert_eq!(tasks.len(), 2);
        let mut p = Progress {
            day: tasks[0].0.number,
            ..Progress::default()
        };
        let helper = state::HelperDraft {
            ones_checked: true,
            ..state::HelperDraft::default()
        };
        assert!(p.lesson_input(
            tasks[0].1,
            Input::Helper(helper.clone()),
            Language::Hindi,
            crate::infrastructure::clock::day(),
            &crate::infrastructure::clock::sample_date(),
            crate::infrastructure::clock::timestamp()
        ));
        assert!(!p.helpers.contains_key(&tasks[1].1.id));
        p.day = tasks[1].0.number;
        assert!(p.lesson_input(
            tasks[1].1,
            Input::Helper(state::HelperDraft::default()),
            Language::Hindi,
            crate::infrastructure::clock::day(),
            &crate::infrastructure::clock::sample_date(),
            crate::infrastructure::clock::timestamp()
        ));
        assert_eq!(p.helpers[&tasks[0].1.id], helper);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("daily-exercises.json");
        crate::infrastructure::storage::save_local(&path, &p).unwrap();
        assert_eq!(load(&path).unwrap().helpers[&tasks[0].1.id], helper);
    }
}
