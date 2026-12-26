use saksham_core::handwriting::PaperScale;
use saksham_core::literacy_content as content;

use crate::{language::Language, state::Ink, writing::InkPad};
use content::{Card, PARAGRAPHS, READING};
use dioxus::prelude::*;
#[cfg(test)]
use std::collections::BTreeSet;
use std::path::PathBuf;

fn column(subject: &str) -> usize {
    usize::from(subject == "en")
}

use saksham_core::literacy::ReadingProgress;

#[component]
pub fn ReadingOnly(subject: String, language: Language, directory: PathBuf) -> Element {
    let path = directory.join(format!("reading-only-{subject}.json"));
    let (mut progress, loaded) = crate::persistence::use_loaded(|| {
        crate::infrastructure::storage::load_local::<ReadingProgress>(&path)
            .map_err(|e| e.to_string())
    });
    let mut current = use_signal(|| {
        progress
            .peek()
            .last
            .as_ref()
            .and_then(|id| READING.iter().position(|c| c.id == id))
            .unwrap_or(6)
    });
    let mut error = use_signal(String::new);
    let save = use_callback(move |(index, done): (usize, bool)| {
        let mut next = progress.peek().clone();
        next.last = Some(READING[index].id.into());
        if done {
            next.completed.insert(READING[index].id.into());
        }
        match crate::infrastructure::storage::save_local(&path, &next) {
            Ok(()) => {
                progress.set(next);
                current.set(index);
                error.set(String::new());
            }
            Err(_) => error.set(
                language
                    .text(
                        "पढ़ने की प्रगति नहीं सहेजी गई। फिर कोशिश करें।",
                        "Reading progress could not be saved. Please try again.",
                    )
                    .into(),
            ),
        }
    });
    let index = current();
    let card = &READING[index];
    let col = column(&subject);
    let cards: Vec<_> = READING
        .iter()
        .enumerate()
        .filter(|(_, c)| c.grade == card.grade)
        .collect();
    let position = cards.iter().position(|(i, _)| *i == index).unwrap_or(0);
    rsx! {
        section { class: "literacy-library", "data-reading-only": "true",
            h1 { {language.text("केवल पढ़ना", "Reading only")} }
            if loaded.is_err() {
                p { role: "alert", {language.text("पढ़ने की प्रगति नहीं खुली। दोबारा खोलें।", "Saved reading progress could not be opened. Reopen this page to retry.")} }
            } else {
                nav { class: "actions", aria_label: language.text("कक्षा", "Class"),
                    for (level, first, label) in [(2, 6, language.text("कक्षा 2", "Class 2")), (1, 0, language.text("कक्षा 1 की नींव", "Class 1 foundations"))] {
                        button { disabled: crate::exercise_lock::locked(), aria_pressed: card.grade == level,
                            onclick: crate::exercise_lock::guard(move |_| save.call((first, false))), "{label}" }
                    }
                }
                label { {language.text("पढ़ने का कार्ड", "Reading card")}
                    select { value: "{index}", disabled: crate::exercise_lock::locked(), onchange: crate::exercise_lock::guard(move |e: Event<FormData>| {
                        if let Ok(i) = e.value().parse::<usize>() { if i < READING.len() { save.call((i, false)); } }
                    }),
                        for (i, c) in &cards { option { value: "{i}", "{c.skill[col]}" } }
                    }
                }
                h2 { "{card.skill[col]}" }
                p { class: "passage reading-text", lang: "{subject}", "{card.text[col]}" }
                p { role: "status", "{position + 1} / {cards.len()}" }
                if progress.read().completed.contains(card.id) {
                    p { role: "status", {language.text("पढ़ लिया", "Read")} }
                }
                div { class: "actions",
                    button { disabled: crate::exercise_lock::locked() || position == 0,
                        onclick: crate::exercise_lock::guard(move |_| save.call((index.saturating_sub(1), false))), {language.text("पिछला", "Previous")} }
                    button { class: "primary", disabled: crate::exercise_lock::locked(), onclick: crate::exercise_lock::guard(move |_| save.call((index, true))), {language.text("पढ़ लिया चिह्नित करें", "Mark read")} }
                    button { disabled: crate::exercise_lock::locked() || position + 1 == cards.len(),
                        onclick: crate::exercise_lock::guard(move |_| save.call((index + 1, false))), {language.text("अगला", "Next")} }
                }
                if !error().is_empty() { p { role: "alert", "{error}" } }
            }
        }
    }
}

#[component]
pub fn Handwriting(
    subject: String,
    language: Language,
    grade: u8,
    directory: PathBuf,
    scale: PaperScale,
    on_writing: EventHandler<u8>,
) -> Element {
    let mut level = use_signal(|| grade);
    let mut sentences = use_signal(|| false);
    let mut selected = use_signal(|| None::<usize>);
    if sentences() {
        return rsx! {
            button { disabled: crate::exercise_lock::locked(), onclick: crate::exercise_lock::guard(move |_| sentences.set(false)), {language.text("‹ लिखाई", "‹ Handwriting")} }
            crate::tracing_practice::TracingPractice { subject, grade: level(), directory, language, scale, sentences_only: true }
        };
    }
    let col = column(&subject);
    rsx! {
        section { class: "literacy-library", "data-handwriting-library": "true",
            h1 { {language.text("वाक्य और अनुच्छेद की लिखाई", "Sentence and paragraph handwriting")} }
            nav { class: "actions",
                for g in [2, 1] {
                    button { disabled: crate::exercise_lock::locked(), aria_pressed: level() == g,
                        onclick: crate::exercise_lock::guard(move |_| { level.set(g); selected.set(None); }),
                        {format!("{} {g}", language.text("कक्षा", "Class"))} }
                }
            }
            div { class: "actions",
                button { disabled: crate::exercise_lock::locked(), onclick: crate::exercise_lock::guard(move |_| sentences.set(true)), {language.text("वाक्य की ट्रेसिंग", "Sentence tracing")} }
                button { disabled: crate::exercise_lock::locked(), onclick: crate::exercise_lock::guard(move |_| on_writing.call(level())), {language.text("वाक्य लेखन अभ्यास", "Sentence writing exercises")} }
            }
            h2 { {language.text("अनुच्छेद देखकर लिखो", "Copy a paragraph")} }
            div { class: "cards",
                for (i, card) in PARAGRAPHS.iter().enumerate().filter(|(_,c)|c.grade == level()) {
                    button { disabled: crate::exercise_lock::locked(), aria_pressed: selected() == Some(i),
                        onclick: crate::exercise_lock::guard(move |_| selected.set(Some(i))), "{card.skill[col]}" }
                }
            }
            if let Some(index) = selected() {
                ParagraphCopy { key: "{subject}-{index}", subject: subject.clone(), index, language, directory, scale }
            }
        }
    }
}

fn paragraph_path(directory: &std::path::Path, subject: &str, card: &Card) -> PathBuf {
    directory.join(format!(
        "paragraph-{subject}-{}-{}.json",
        card.grade, card.id
    ))
}

#[component]
fn ParagraphCopy(
    subject: String,
    index: usize,
    language: Language,
    directory: PathBuf,
    scale: PaperScale,
) -> Element {
    let card = &PARAGRAPHS[index];
    let path = paragraph_path(&directory, &subject, card);
    let (mut draft, loaded) = crate::persistence::use_loaded(|| {
        crate::infrastructure::storage::load_local::<Ink>(&path).map_err(|e| e.to_string())
    });
    let failed = use_signal(|| false);
    let writer = crate::persistence::use_saver(path, failed);
    let save = use_callback(move |ink: Ink| {
        writer.call(ink.clone());
        draft.set(ink);
    });
    rsx! {
        section { "data-paragraph-copy": "true",
            p { class: "passage reading-text", lang: "{subject}", "{card.text[column(&subject)]}" }
            p { {language.text("ऊपर का अनुच्छेद नीचे देखकर लिखो।", "Copy the paragraph above onto the lines below.")} }
            if loaded.is_err() {
                p { role: "alert", {language.text("सहेजी लिखाई नहीं खुली। दोबारा खोलें।", "Saved handwriting could not be opened. Reopen this model to retry.")} }
            } else {
                crate::exercise_lock::LockControl { language }
                InkPad { id: "paragraph-copy-ink", model: "", initial: draft(), scale, language,
                    paper: crate::content::Paper::for_subject(&subject), lines: if card.grade == 1 { 6 } else { 10 },
                    full_sheet: true, available_width: true, on_ink: move |ink| save.call(ink) }
                if failed() {
                    p { role: "alert", {language.text("लिखाई नहीं सहेजी गई।", "Handwriting could not be saved.")} }
                    button { disabled: crate::exercise_lock::locked(), onclick: crate::exercise_lock::guard(move |_| save.call(draft())), {language.text("फिर सहेजें", "Try saving again")} }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn content_has_stable_unique_ids_and_required_coverage() {
        assert_eq!(READING.len(), 24);
        assert_eq!(READING.iter().filter(|c| c.grade == 1).count(), 6);
        assert_eq!(READING.iter().filter(|c| c.grade == 2).count(), 18);
        for cards in [READING, PARAGRAPHS] {
            let mut ids = BTreeSet::new();
            for c in cards {
                assert!(ids.insert(c.id));
                assert!(c.text.iter().all(|t| !t.trim().is_empty()));
            }
        }
        assert_eq!(PARAGRAPHS.iter().filter(|c| c.grade == 1).count(), 2);
        assert_eq!(PARAGRAPHS.iter().filter(|c| c.grade == 2).count(), 4);
    }
    #[test]
    fn reading_completion_and_paragraph_ink_survive_restart() {
        let dir = tempfile::tempdir().unwrap();
        for subject in ["hi", "en"] {
            let path = dir.path().join(format!("reading-only-{subject}.json"));
            let progress = ReadingProgress {
                last: Some(READING[6].id.into()),
                completed: [READING[6].id.to_owned()].into(),
            };
            crate::infrastructure::storage::save_local(&path, &progress).unwrap();
            let reopened: ReadingProgress =
                crate::infrastructure::storage::load_local(&path).unwrap();
            assert_eq!(reopened.last, progress.last);
            assert_eq!(reopened.completed, progress.completed);
            let ink = vec![vec![vec![[0.1, 0.2], [0.4, 0.5]]]];
            let path = paragraph_path(dir.path(), subject, &PARAGRAPHS[2]);
            crate::infrastructure::storage::save_local(&path, &ink).unwrap();
            assert_eq!(
                crate::infrastructure::storage::load_local::<Ink>(&path).unwrap(),
                ink
            );
        }
        assert!(serde_json::from_str::<ReadingProgress>("{}")
            .unwrap()
            .completed
            .is_empty());
        assert!(
            crate::infrastructure::storage::load_local::<ReadingProgress>(
                &dir.path().join("missing.json")
            )
            .unwrap()
            .last
            .is_none()
        );
        let broken = dir.path().join("broken.json");
        std::fs::write(&broken, "broken").unwrap();
        assert!(crate::infrastructure::storage::load_local::<ReadingProgress>(&broken).is_err());
        assert_eq!(std::fs::read_to_string(broken).unwrap(), "broken");
    }
}
