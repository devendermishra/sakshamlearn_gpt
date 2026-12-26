//! Planner presentation; recommendations and transitions belong to core.
use crate::{
    content::{self, Kind},
    state::State,
};
use dioxus::prelude::*;
use saksham_core::planner::*;
#[component]
pub fn Today(
    data: Signal<State>,
    commit: Callback<State>,
    durable: Callback<State, Result<(), String>>,
    grade: u8,
) -> Element {
    let mut error = use_signal(String::new);
    let snapshot = data.read();
    let session = snapshot.adaptive.clone();
    let complete = session.as_ref().is_none_or(Session::complete);
    let display_grade = session
        .as_ref()
        .filter(|s| !s.complete())
        .map_or(grade, |s| s.grade);
    let preview = if complete {
        saksham_core::application::planning::build(
            &snapshot,
            grade,
            &crate::infrastructure::clock::SystemClock,
            &mut crate::infrastructure::clock::LocalIds,
        )
    } else {
        Session::default()
    };
    rsx! { section { class: "adaptive-pane",
        h1 { "Today's learning · आज की पढ़ाई" }
        p { "Class {display_grade} · Estimated budget: {snapshot.daily_minutes} minutes" }
        if complete {
            if session.is_some() { p { role: "status", "Session complete. Your work is saved." } }
            p { "Next session: about {preview.minutes()} minutes. You can also choose any lesson yourself." }
            for t in &preview.tasks { p { "{t.label} · {t.reason.label()} · about {t.minutes} min" } }
            button { class: "primary", disabled: preview.tasks.is_empty() || crate::exercise_lock::locked(),
                onclick: crate::exercise_lock::guard(move |_| {
                    let mut next = data.peek().clone(); next.adaptive = Some(saksham_core::application::planning::build(&next, grade, &crate::infrastructure::clock::SystemClock, &mut crate::infrastructure::clock::LocalIds));
                    match durable.call(next) { Ok(()) => error.set(String::new()), Err(e) => error.set(e) }
                }), "Start today's session" }
        } else if let Some(session) = session {
            if let Some(task) = session.tasks.get(session.position) {
                p { "Activity {session.position + 1} / {session.tasks.len()} · {task.reason.label()} · about {task.minutes} min" }
                {rsx! { section { key: "{session.id}-{session.position}-{session.part}",
                    AdaptiveActivity { data, commit, durable, session: AdaptiveInput(session), on_error: move |e| error.set(e) }
                } }}
            }
        }
        p { role: "alert", "{error}" }
    } }
}
#[derive(Clone)]
struct AdaptiveInput(Session);
impl PartialEq for AdaptiveInput {
    fn eq(&self, _: &Self) -> bool {
        false
    }
}
#[component]
fn AdaptiveActivity(
    data: Signal<State>,
    commit: Callback<State>,
    durable: Callback<State, Result<(), String>>,
    session: AdaptiveInput,
    on_error: EventHandler<String>,
) -> Element {
    let session = session.0;
    let key = session.key();
    let task = session.tasks[session.position].clone();
    let index = task.indices[session.part];
    let snapshot = data.read();
    let language = if task.subject == "en" {
        crate::language::Language::English
    } else if task.subject == "math" {
        snapshot.math_language
    } else {
        crate::language::Language::Hindi
    };
    let topic = topic(&task, language);
    let kind = if task.recall {
        Kind::Choice(topic.recall[index].clone())
    } else {
        topic.exercises[index].kind.clone()
    };
    let initial = session.ink.get(&key).cloned().unwrap_or_default();
    let helper_draft = session.helpers.get(&key).cloned().unwrap_or_default();
    let memory = use_signal(|| session.drafts.get(&key).cloned().unwrap_or_default());
    use_context_provider(|| crate::activity::ActivityMemory(memory));
    let memory_key = key.clone();
    use_effect(move || {
        let draft = memory();
        let mut next = data.peek().clone();
        if let Some(s) = next.adaptive.as_mut() {
            if s.key() == memory_key && s.drafts.get(&memory_key) != Some(&draft) {
                s.drafts.insert(memory_key.clone(), draft);
                commit.call(next);
            }
        }
    });
    let revision_source = session
        .part
        .checked_sub(1)
        .and_then(|part| session.ink.get(&format!("{}/{part}", session.position)))
        .map(|ink| {
            (
                ink.clone(),
                topic.exercises[index.saturating_sub(1)]
                    .kind
                    .writing(content::Paper::for_subject(&task.subject))
                    .map_or(1, |w| w.lines),
            )
        });
    let scale =
        saksham_core::handwriting::PaperScale::from_saved(snapshot.scale, snapshot.vertical_scale);
    rsx! { crate::activity::Activity { rough_key: (task.subject=="math").then(||format!("adaptive-{key}")), kind, initial, helper_draft, scale, language, recall: task.recall,
        handwriting: task.subject=="en", ruled_paper: content::Paper::for_subject(&task.subject), revision_source,
        on_input: move |input: crate::progress::Input| {
            if !input.is_draft() && crate::exercise_lock::locked() { return; }
            let mut next = data.peek().clone();
            let (raw,context) = input.unpack();
            let Some(s) = next.adaptive.as_mut() else { return; };
            if s.key()!=key || s.id!=session.id { return; }
            match &raw {
                crate::progress::Input::Draft(ink) => { s.ink.insert(key.clone(),ink.clone()); commit.call(next); return; }
                crate::progress::Input::Helper(helper) => { s.helpers.insert(key.clone(),helper.clone()); commit.call(next); return; }
                crate::progress::Input::Submit(ink) | crate::progress::Input::SubmitSolution{ink,..} => {
                    if !ink.iter().any(|cell| !cell.is_empty()) { return; }
                    if let Some(writing) = kind_for(topic,index,task.recall).and_then(|k|k.writing(content::Paper::for_subject(&task.subject))) {
                        if writing.paper==content::Paper::English && writing.lines>1 && (ink.len()!=writing.lines || ink.iter().any(Vec::is_empty)) { return; }
                    }
                    s.ink.insert(key.clone(),ink.clone());
                }
                _ => {}
            }
            let ctx = context.unwrap_or_default();
            if record_submission(&mut next, &task, index, &raw, ctx, saksham_core::planner::SubmissionTime { day: crate::infrastructure::clock::day(), date: &crate::infrastructure::clock::sample_date(), timestamp: crate::infrastructure::clock::timestamp() }) {
                next.adaptive.as_mut().unwrap().advance();
                match durable.call(next) { Ok(()) => on_error.call(String::new()), Err(e) => on_error.call(format!("Work could not be saved. Try Next again. {e}")) }
            }
        }
    } }
}
fn kind_for(topic: &content::Topic, index: usize, recall: bool) -> Option<&Kind> {
    if recall {
        None
    } else {
        topic.exercises.get(index).map(|e| &e.kind)
    }
}
