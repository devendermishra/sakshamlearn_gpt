use crate::{
    language::Language,
    state::{self, Stroke},
};
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
    sync::LazyLock,
};

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Sheet {
    #[serde(default)] pub(crate) id: String,
    #[serde(default)] pub(crate) revision: u32,
    #[serde(default)] pub(crate) reference: String,
    #[serde(default)] pub(crate) crop: Option<[f64;4]>,
    pub(crate) page: usize,
    pub(crate) row: usize,
    pub(crate) file: String,
}
pub(crate) static DEFAULT_SHEETS: LazyLock<Vec<Sheet>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../assets/practice/pencil.json")).unwrap());
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Progress {
    position: usize,
    #[serde(default)] version:u8,
    #[serde(default)] last:Option<String>,
    #[serde(default)] by_id:BTreeMap<String,Vec<Stroke>>,
    #[serde(default)] completed_ids:BTreeSet<String>,
    paused: bool,
    strokes: BTreeMap<usize, Vec<Stroke>>,
    completed: BTreeSet<usize>,
}

pub(crate) fn artwork(file: &str) -> String {
    crate::pictures::practice(file)
}

// Bounds of the complete tracing pattern, excluding worksheet margins.
// The original image/canvas coordinates are retained for saved strokes.
pub(crate) fn pattern_crop(page: usize) -> Option<[f64; 4]> {
    match page {
        9 => Some([0.09, 0.23, 0.80, 0.56]),
        10 => Some([0.08, 0.12, 0.81, 0.75]),
        11 => Some([0.12, 0.24, 0.75, 0.54]),
        12 => Some([0.11, 0.135, 0.78, 0.76]),
        13 => Some([0.085, 0.28, 0.81, 0.49]),
        14 => Some([0.06, 0.20, 0.86, 0.61]),
        _ => None,
    }
}

#[component]
pub fn Basic(directory: PathBuf, language: Language) -> Element {
    let path = directory.join("basic-pencil.json");
    let (mut progress, loaded) = crate::persistence::use_loaded(|| load_progress(&path).map_err(|e| e.to_string()));
    let failed = use_signal(|| false);
    let mut page_list = use_signal(|| false);
    let save_progress = crate::persistence::use_saver(path.clone(), failed);
    let persist = use_callback(move |next: Progress| {
        save_progress.call(next.clone());
        progress.set(next);
    });
    let bank=sheets();
    if bank.is_empty(){return rsx!{p{"This learning file has no Basic activities."}};}
    let position=progress.read().last.as_ref().and_then(|id|bank.iter().position(|s|s.key()==*id)).unwrap_or(progress.read().position).min(bank.len()-1);
    let sheet=bank[position].clone();
    let ink_key=sheet.key();let done_key=ink_key.clone();
    let pages:BTreeSet<_>=bank.iter().map(|s|s.page).collect();
    let completed=bank.iter().filter(|s|progress.read().completed_ids.contains(&s.key())).count();
    rsx! {
        section { class: if sheet.row == 0 && !page_list() && !progress.read().paused && loaded.is_ok() { "basic-module basic-pattern-mode" } else { "basic-module" },
            h1 { {language.text("बुनियादी अभ्यास", "Basic")} }
            if loaded.is_err() {
                p { role: "alert", {language.text("सहेजा अभ्यास नहीं खुला। वापस जाकर फिर कोशिश करें।", "Saved practice could not be opened. Go back and try again.")} }
            } else {
                p { {language.text("पेंसिल नियंत्रण", "Pencil control")} " · {position+1} / {sheets().len()} · {completed} " {language.text("पूरे", "complete")} }
                if failed() {
                    p { role: "alert", {language.text("अभ्यास सहेजा नहीं गया।", "Practice could not be saved.")} }
                    button { onclick: move |_| persist.call(progress()), {language.text("फिर सहेजें", "Retry save")} }
                }
                nav { class: "actions",
                    button { disabled: crate::exercise_lock::locked(), onclick: crate::exercise_lock::guard(move |_| page_list.toggle()), {language.text("सभी पन्ने", "All pages")} }
                    button { onclick: move |_| { let mut n=progress(); n.paused=!n.paused; persist.call(n); }, {language.text("आराम / जारी रखें", "Break / Continue")} }
                }
                if page_list() {
                    div { class: "practice-page-grid",
                        for page in pages {
                            button { disabled: crate::exercise_lock::locked(), onclick: crate::exercise_lock::guard(move |_| {
                                let mut n=progress(); n.position=sheets().iter().position(|s| s.page==page).unwrap_or(0); n.last=Some(sheets()[n.position].key()); n.paused=false; persist.call(n); page_list.set(false);
                            }), "{language.text(\"पन्ना\", \"Page\")} {page}" }
                        }
                    }
                } else if progress.read().paused {
                    h2 { {language.text("थोड़ा आराम करें", "Take a short break")} }
                    button { class: "primary", onclick: move |_| { let mut n=progress(); n.paused=false; persist.call(n); }, {language.text("जारी रखें", "Continue")} }
                } else {
                  div { key: "pencil-band-{position}", class: "pencil-activity",
                    crate::exercise_lock::LockControl { language }
                    div { class: "visual-instruction",
                        crate::pictures::Image { id: "pencil".to_string(), language }
                        p { {if sheet.row == 0 { language.text("शुरू के निशान से बिंदुओं पर पेन चलाएँ।", "Start at the marker and follow the dots with your pen.") } else { language.text("शुरू के निशान से पथ पर धीरे चलें। उँगली से बटन छुएँ, पेन से लिखें।", "Start at the marker and follow the path slowly. Tap controls with a finger; draw with the pen.") }} }
                    }
                    h2 { "{language.text(\"पन्ना\", \"Page\")} {sheet.page}" if sheet.row>0 { " · {language.text(\"अभ्यास पंक्ति\", \"Practice band\")} {sheet.row}" } }
                    PencilCanvas { src: artwork(&sheet.file), fit_page: sheet.row == 0, crop: sheet.crop,
                        initial: progress.read().by_id.get(&ink_key).cloned().unwrap_or_default(), language,
                        on_edit: move |strokes:Vec<Stroke>| { let mut n=progress(); n.by_id.insert(ink_key.clone(),strokes.clone());n.strokes.insert(position,strokes);n.last=Some(ink_key.clone()); persist.call(n); } }
                    details { summary { {language.text("पूरा पन्ना देखें", "Full-page reference")} }
                        img { class: "pencil-reference", src: artwork(&sheet.reference), alt: language.text("पूरा पेंसिल अभ्यास पन्ना", "Full pencil-control worksheet") }
                    }
                    nav { class: "actions",
                        button { disabled: crate::exercise_lock::locked() || (position==0), onclick: crate::exercise_lock::guard(move |_| { let mut n=progress(); n.position=position-1;n.last=Some(sheets()[n.position].key()); persist.call(n); }), {language.text("पिछला", "Previous")} }
                        button { disabled: crate::exercise_lock::locked(), class: "primary", aria_pressed: progress.read().completed_ids.contains(&sheet.key()), onclick: crate::exercise_lock::guard(move |_| {
                            let mut n=progress(); if !n.completed_ids.insert(done_key.clone()) {n.completed_ids.remove(&done_key);n.completed.remove(&position);}else{n.completed.insert(position);} persist.call(n);
                        }), {if progress.read().completed.contains(&position) { language.text("✓ पूरा", "✓ Complete") } else { language.text("पूरा चिह्नित करें", "Mark complete") }} }
                        button { disabled: crate::exercise_lock::locked() || (position+1==sheets().len()), onclick: crate::exercise_lock::guard(move |_| { let mut n=progress(); n.position=position+1;n.last=Some(sheets()[n.position].key()); persist.call(n); }), {language.text("अगला", "Next")} }
                    }
                  }
                }
            }
        }
    }
}

#[component]
pub(crate) fn PencilCanvas(
    src: String,
    fit_page: bool,
    crop: Option<[f64; 4]>,
    initial: Vec<Stroke>,
    language: Language,
    on_edit: EventHandler<Vec<Stroke>>,
) -> Element {
    let mut zoom = use_signal(|| 100);
    let mut pan = use_signal(|| false);
    use_effect(move || {
        let config = serde_json::json!({"initial":initial,"fitPage":fit_page,"crop":crop,"allowMouse":!cfg!(target_os="android")});
        let mut eval = document::eval(&format!(
            "const config={config};\n{}",
            include_str!("pencil.js")
        ));
        spawn(async move {
            while let Ok(strokes) = eval.recv::<Vec<Stroke>>().await {
                on_edit.call(strokes);
            }
        });
    });
    rsx! {
        div { id: "pencil-workspace", class: if fit_page { "pencil-full-page" } else { "" },
            nav { class: "actions",
                button { class: "icon-only", "data-pencil-action": "pen", aria_pressed: "true", aria_label: language.text("पेन", "Pen"), title: language.text("पेन", "Pen") }
                button { class: "icon-only", "data-pencil-action": "eraser", aria_pressed: "false", aria_label: language.text("रबड़", "Eraser"), title: language.text("रबड़", "Eraser") }
                button { class: "icon-only", "data-pencil-action": "undo", aria_label: language.text("पिछला निशान हटाएँ", "Undo stroke"), title: language.text("पिछला निशान हटाएँ", "Undo stroke") }
                button { class: "icon-only", "data-pencil-action": "clear", aria_label: language.text("इस अभ्यास को साफ करें", "Clear exercise"), title: language.text("इस अभ्यास को साफ करें", "Clear exercise") }
                if !fit_page {
                button { aria_pressed: pan(), onclick: move |_| pan.toggle(), {if pan() { language.text("पेन से लिखें", "Draw with pen") } else { language.text("पन्ना खिसकाएँ", "Move page") }} }
                button { disabled: zoom()<=100, onclick: move |_| zoom.set(zoom()-50), "−" }
                span { "{zoom()}%" }
                button { disabled: zoom()>=250, onclick: move |_| zoom.set(zoom()+50), "+" }
                }
            }
            div { class: "pencil-scroll",
                div { class: "pencil-frame", style: "width: calc(var(--pencil-fit-width, 100%) * {zoom()} / 100);",
                  div { class: "pencil-surface",
                    img { src, draggable: "false", alt: language.text("पेंसिल से पथ पर चलें", "Trace the pencil-control path") }
                    canvas { style: if pan() { "pointer-events: none;" } else { "touch-action: none;" }, aria_label: language.text("पेंसिल अभ्यास कैनवास", "Pencil practice canvas") }
                  }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_source_pages_and_bands_exist() {
        assert_eq!(sheets().len(), 68);
        for page in 1..=14 {
            assert_eq!(
                sheets().iter().filter(|s| s.page == page).count(),
                if page <= 2 {
                    7
                } else if page <= 8 {
                    8
                } else {
                    1
                }
            );
        }
        for s in sheets().iter() {
            assert!(!artwork(&s.file).is_empty());
        }
    }
    #[test]
    fn saves_strokes_completion_and_pause() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("basic.json");
        let mut p = Progress::default();
        p.position = 4;
        p.paused = true;
        p.completed.insert(2);
        p.strokes.insert(4, vec![vec![[0.2, 0.3], [0.5, 0.6]]]);
        state::save_local(&path, &p).unwrap();
        let r: Progress = state::load_local(&path).unwrap();
        assert!(r.paused);
        assert_eq!(r.position, 4);
        assert_eq!(r.strokes[&4], p.strokes[&4]);
        assert!(r.completed.contains(&2));
    }
}

pub(crate) fn sheets() -> std::sync::Arc<Vec<Sheet>> { crate::saksham::basic() }

impl Sheet {pub fn key(&self)->String {let id=if self.id.is_empty(){format!("basic-{}-{}",self.page,self.row)}else{self.id.clone()};if self.revision==0{id}else{format!("{id}@{}",self.revision)}}}
fn load_progress(path:&std::path::Path)->std::io::Result<Progress>{let mut p:Progress=state::load_local(path)?;if p.version==0{for (index,ink) in &p.strokes{if let Some(s)=DEFAULT_SHEETS.get(*index){p.by_id.insert(s.key(),ink.clone());}}for index in &p.completed{if let Some(s)=DEFAULT_SHEETS.get(*index){p.completed_ids.insert(s.key());}}if p.last.is_none(){p.last=DEFAULT_SHEETS.get(p.position).map(Sheet::key);}p.version=1;}Ok(p)}
