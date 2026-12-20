use crate::{
    content::Paper,
    language::Language,
    state::{self, Ink},
    writing::{InkPad, PaperScale},
};
use dioxus::prelude::*;
use std::path::PathBuf;

#[component]
pub fn RoughSheet(path: PathBuf, paper: Paper, language: Language, scale: PaperScale) -> Element {
    crate::writing::use_paper_identity(format!("rough/{}",path.file_name().unwrap_or_default().to_string_lossy()));
    let lines = match paper {
        Paper::Digit => 18,
        Paper::English => 12,
        _ => 24,
    };
    let (mut draft, saved) = crate::persistence::use_loaded(|| state::load_local::<Ink>(&path).map_err(|error| error.to_string()));
    let failed = use_signal(|| false);
    let save_ink = crate::persistence::use_saver(path.clone(), failed);
    let save = use_callback(move |ink: Ink| {
        save_ink.call(ink.clone());
        draft.set(ink);
    });
    let title = language.text("रफ़ कॉपी", "Rough Sheet");
    rsx! {
        section { class: "rough-notebook",
            h1 { "{title}" }
            details { class: "learner-help",
                summary { {language.text("मदद", "Help")} }
                p { {language.text("पेन से कुछ भी लिखो या बनाओ।", "Use your pen to write or draw anywhere on the sheet.")} }
            }
            if saved.is_ok() {
                crate::exercise_lock::LockControl { language }
                InkPad { id: "rough-ink", model: String::new(), initial: draft(),
                    scale, paper, lines, full_sheet: true, language, on_ink: move |ink| save.call(ink) }
                if failed() {
                    p { role: "alert", {language.text("कॉपी सहेजी नहीं गई।", "The sheet could not be saved.")} }
                    button { onclick: move |_| save.call(draft()), {language.text("फिर सहेजें", "Try saving again")} }
                }
            } else {
                p { role: "alert", {language.text("कॉपी नहीं खुली।", "The saved sheet could not be opened.")} }
            }
        }
    }
}


#[derive(Clone)]
pub struct WorkDirectory(pub PathBuf);

pub fn rough_path(directory: &std::path::Path, exercise_key: &str) -> PathBuf {
    use sha2::{Digest, Sha256};
    directory.join(format!("rough-exercise-{:x}.json", Sha256::digest(exercise_key.as_bytes())))
}

#[component]
pub fn ExerciseRoughWork(exercise_key: String, language: Language, scale: PaperScale) -> Element {
    let directory = try_consume_context::<WorkDirectory>();
    if let Some(directory) = directory {
        rsx! { EmbeddedRoughWork { directory: directory.0, exercise_key, language, scale } }
    } else { rsx! {} }
}

// Old exercise rough work used ten separate canvases per row. A sheet with
// one cell is already continuous and must never be converted a second time.
fn continuous_rough_ink(initial: Ink) -> Ink {
    if initial.len() <= 1 { return initial; }
    let mut sheet = Vec::new();
    for (index, cell) in initial.into_iter().enumerate() {
        for mut stroke in cell {
            for point in &mut stroke {
                point[0] = ((index % 10) as f32 + point[0]) / 10.0;
                point[1] = ((index / 10) as f32 + point[1]) / 6.0;
            }
            sheet.push(stroke);
        }
    }
    vec![sheet]
}

#[component]
pub fn EmbeddedRoughWork(directory: PathBuf, exercise_key: String, language: Language, scale: PaperScale) -> Element {
    crate::writing::use_paper_identity(exercise_key.clone());
    let path = rough_path(&directory, &exercise_key);
    let (mut draft, loaded) = crate::persistence::use_loaded(|| state::load_local::<Ink>(&path).map_err(|e|e.to_string()));
    let failed = use_signal(|| false);
    let saver = crate::persistence::use_saver(path, failed);
    let save = use_callback(move |ink: Ink| { saver.call(ink.clone()); draft.set(ink); });
    let mut opened = use_signal(|| false);
    rsx! {
        details { class: "embedded-rough", open: opened(),
            summary { onclick: move |event| { event.prevent_default(); opened.set(!opened()); },
                {language.text("रफ़ काम", "Rough work")} }
            if opened() {
                if loaded.is_ok() {
                    InkPad { id: "exercise-rough-ink", capture_paper:false, model: "", initial: continuous_rough_ink(draft()), paper: Paper::Digit,
                        scale, language, lines: 6, full_sheet: true, on_ink: move |ink| save.call(ink) }
                    if failed() {
                        p { role: "alert", {language.text("रफ़ काम सहेजा नहीं गया।", "Rough work could not be saved.")} }
                        button { onclick: move |_| save.call(draft()), {language.text("फिर सहेजें", "Try saving again")} }
                    }
                } else { p { role: "alert", {language.text("सहेजा रफ़ काम नहीं खुला।", "Saved rough work could not be opened.")} } }
            }
        }
    }
}

#[cfg(test)]
mod exercise_tests {
    use super::*;
    #[test]
    fn legacy_rough_ink_keeps_positions_and_converts_only_once() {
        let mut legacy: Ink = vec![Vec::new(); 60];
        legacy[0] = vec![vec![[0.5, 0.5]]];
        legacy[27] = vec![vec![[0.2, 0.4], [0.8, 0.9]]];
        legacy[59] = vec![vec![[1.0, 1.0]]];
        let sheet = continuous_rough_ink(legacy);
        assert_eq!(sheet.len(), 1);
        assert_eq!(sheet[0].len(), 3);
        assert!((sheet[0][1][0][0] - 0.72).abs() < 1e-6);
        assert!((sheet[0][1][0][1] - 0.4).abs() < 1e-6);
        assert_eq!(sheet[0][2][0], [1.0, 1.0]);
        assert_eq!(continuous_rough_ink(sheet.clone()), sheet);
        assert!(continuous_rough_ink(Vec::new()).is_empty());
        assert_eq!(continuous_rough_ink(vec![Vec::new(); 60]), vec![Vec::<Vec<[f32; 2]>>::new()]);
    }

    #[test]
    fn scratch_paper_is_stable_separate_and_round_trips() {
        let dir=tempfile::tempdir().unwrap();
        let first=rough_path(dir.path(),"daily-math-lesson-1");
        assert_eq!(first,rough_path(dir.path(),"daily-math-lesson-1"));
        assert_ne!(first,rough_path(dir.path(),"daily-math-lesson-2"));
        assert_eq!(rough_path(dir.path(),"../unsafe/क").parent(),Some(dir.path()));
        let ink: Ink=vec![vec![vec![[0.1,0.2],[0.4,0.5]]]];
        state::save_local(&first,&ink).unwrap();
        assert_eq!(state::load_local::<Ink>(&first).unwrap(),ink);
    }
}
