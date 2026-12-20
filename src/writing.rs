use crate::{
    content::{ArithmeticHelp, Operation, Paper},
    language::Language,
    state::Ink,
};
use dioxus::prelude::*;
use serde::Deserialize;

#[derive(Clone,Copy)]
pub struct PaperContext { pub subject:Signal<String>,pub grade:Signal<u8> }
#[derive(Clone,Copy)]
pub struct PaperIdentity(pub Signal<String>);
pub fn use_paper_identity(value:String){
    let mut key=use_signal(||value.clone());if *key.peek()!=value{key.set(value);}
    use_context_provider(||PaperIdentity(key));
}
pub fn use_paper_context(value:String,level:u8){
    let mut subject=use_signal(||value.clone());let mut grade=use_signal(||level);
    if *subject.peek()!=value{subject.set(value);}if *grade.peek()!=level{grade.set(level);}
    use_context_provider(||PaperContext{subject,grade});
}
fn paper_geometry(path:Option<&std::path::Path>,has_ink:bool,original:Paper,requested:crate::saksham::PaperSpec)->Result<crate::saksham::PaperSpec,String>{
    if let Some(path)=path.filter(|p|p.exists()){
        return serde_json::from_slice(&std::fs::read(path).map_err(|e|e.to_string())?).map_err(|e|format!("Saved paper could not be opened: {e}"));
    }
    Ok(if has_ink{crate::saksham::PaperSpec::legacy(original)}else{requested})
}

pub const CALIBRATION_MM: f64 = 80.0;
const CSS_PIXELS_PER_MM: f64 = 96.0 / 25.4;
const DIGIT_CELL_MM: f64 = 11.0;
const WORK_GRID_COLUMNS: usize = 10;
const HINDI_BAND_MM: f64 = 8.0;
// Four rules at 4 mm intervals. Existing 2 mm margins plus 1.6 mm extra
// separate the last rule of one row from the first of the next by 5.6 mm.
const ENGLISH_ROW_MM: f64 = 16.0;
const ENGLISH_NOTEBOOK_GAP_MM: f64 = 1.6;

#[derive(Clone, Copy, PartialEq)]
pub struct PaperScale {
    pub horizontal: f64,
    pub vertical: f64,
}

impl PaperScale {
    pub fn from_saved(horizontal: Option<f64>, vertical: Option<f64>) -> Self {
        let horizontal = horizontal
            .filter(|value| valid_scale(*value))
            .unwrap_or(CSS_PIXELS_PER_MM);
        let vertical = vertical
            .filter(|value| valid_scale(*value))
            .unwrap_or(horizontal);
        Self {
            horizontal,
            vertical,
        }
    }

    pub fn corrected(self, measured_width: f64, measured_height: f64) -> Option<Self> {
        let horizontal = self.horizontal * CALIBRATION_MM / measured_width;
        let vertical = self.vertical * CALIBRATION_MM / measured_height;
        (valid_scale(horizontal) && valid_scale(vertical)).then_some(Self {
            horizontal,
            vertical,
        })
    }
}

fn valid_scale(value: f64) -> bool {
    (1.0..=10.0).contains(&value)
}

#[derive(Deserialize)]
struct InkEvent {
    ink: Ink,
    done: bool,
}

#[derive(Clone, Copy)]
pub struct AvailableWidth(pub bool);

// Older alphabet cards stored three cells per row. Merge them into the new
// full-width rows in calibrated coordinates, without changing stroke height.
fn alphabet_rows(initial: Ink) -> Ink {
    if initial.len()!=6 { return initial; }
    let mut rows: Ink=vec![Vec::new();2];
    for (index,cell) in initial.into_iter().enumerate() {
        for mut stroke in cell {
            for point in &mut stroke {point[0]=((index%3) as f32+point[0])*40.0/145.0;}
            rows[index/3].push(stroke);
        }
    }
    rows
}

#[component]
pub fn InkPad(
    id: String,
    model: String,
    initial: Ink,
    scale: PaperScale,
    #[props(default = 1)] lines: usize,
    #[props(default)] work_columns: Option<usize>,
    #[props(default)] full_sheet: bool,
    #[props(default)] available_width: bool,
    #[props(default)] single_trace: bool,
    #[props(default)] readonly: bool,
    #[props(default)] paper: Paper,
    #[props(default)] geometry:Option<crate::saksham::PaperSpec>,
    #[props(default=true)] capture_paper:bool,
    #[props(default)] notebook: Option<ArithmeticHelp>,
    #[props(default)] table_size: Option<u8>,
    #[props(default)] table_trace: Option<u8>,
    #[props(default)] language: Language,
    #[props(default)] done_label: Option<&'static str>,
    #[props(default)] on_ink: Option<EventHandler<Ink>>,
    #[props(default)] on_done: Option<EventHandler<Ink>>,
) -> Element {
    let mut paper_error=use_signal(String::new);
    let mut paper_pending=use_signal(||None::<(Ink,bool)>);
    let assessment=try_consume_context::<crate::activity::AssessmentMemory>();
    let context=try_consume_context::<PaperContext>();
    let subject=context.map(|c|(c.subject)()).unwrap_or_else(||if matches!(paper,Paper::Digit|Paper::Notebook|Paper::NotebookCarry|Paper::NotebookBorrow){"math".into()}else if paper==Paper::English{"en".into()}else{"hi".into()});
    let grade=context.map(|c|(c.grade)()).unwrap_or(2);
    let identity=try_consume_context::<PaperIdentity>().map(|k|(k.0)()).unwrap_or_else(||format!("{subject}/{grade}"));
    let requested=if table_size.is_some()||table_trace.is_some()||!model.is_empty(){crate::saksham::PaperSpec::legacy(paper)}else{crate::saksham::current().paper(&subject,grade,&identity,paper)};
    let geometry_path=try_consume_context::<crate::rough_sheet::WorkDirectory>().map(|d|{
        use sha2::{Digest,Sha256};d.0.join("paper-geometry").join(format!("{:x}.json",Sha256::digest(format!("{identity}/{id}").as_bytes())))
    });
    let resolved=geometry.map(Ok).unwrap_or_else(||paper_geometry(geometry_path.as_deref(),initial.iter().any(|c|!c.is_empty()),paper,requested));
    let load_error=resolved.as_ref().err().cloned();
    let resolved=resolved.unwrap_or_else(|_|crate::saksham::PaperSpec::legacy(paper));
    let paper=resolved.style;let ruled=paper==Paper::Ruled;
    let notebook=if ruled{None}else{notebook};
    let readonly=readonly||load_error.is_some();
    let alphabet_row = paper==Paper::English && model.len()==1 && model.as_bytes()[0].is_ascii_alphabetic();
    let initial = if alphabet_row {alphabet_rows(initial)} else {initial};
    let available_width = available_width || alphabet_row || try_consume_context::<AvailableWidth>().is_some_and(|v| v.0);
    let equation_width = if table_trace.is_some() {
        5
    } else if paper == Paper::Digit && single_trace {
        model.chars().count()
    } else {
        0
    };
    let digit_width = match (paper, model.as_bytes()) {
        (Paper::Digit, [b'0'..=b'9', b'0'..=b'9']) => 2,
        (Paper::Digit, [b'0'..=b'9', b'0'..=b'9', b'0'..=b'9']) => 3,
        _ => 0,
    };
    let tracing = !model.is_empty() || table_trace.is_some();
    let line_trace = tracing && (single_trace || alphabet_row) && paper != Paper::Digit;
    let english_paper = paper == Paper::English;
    let notes = paper.regrouping_cells();
    let blank_columns = match paper {
        Paper::Digit => work_columns.unwrap_or(WORK_GRID_COLUMNS),
        Paper::Notebook | Paper::NotebookCarry | Paper::NotebookBorrow => 2,
        Paper::Hindi | Paper::English | Paper::Blank | Paper::Ruled => 1,
    };
    let config = serde_json::json!({
        "id": id, "model": model, "initial": initial, "readonly": readonly,
        "square": !matches!(paper, Paper::Hindi | Paper::English | Paper::Blank | Paper::Ruled),
        "plain": matches!(paper,Paper::Blank|Paper::Ruled), "ruled":ruled,
        "fullSheet": full_sheet, "availableWidth": available_width, "alphabetRow": alphabet_row, "lineTrace": line_trace, "equationWidth": equation_width,
        "englishPaper": english_paper, "digitWidth": digit_width,
        "sentenceWidth": 145.0 * scale.horizontal,
        "blankColumns": blank_columns, "noteColumns": notes, "lines": lines,
        "tableTrace": table_trace,
        "allowMouse": !cfg!(target_os = "android"), "english": language == Language::English,
    });
    let save_geometry_path=geometry_path.clone();
    use_effect(move || {
        let script = format!(
            "const config = {config};\n{}\n{}\n{}",
            include_str!("trace.js"),
            include_str!("trace_guide.js"),
            include_str!("ink.js")
        );
        let mut eval = document::eval(&script);
        if readonly {
            return;
        }
        let save_geometry_path=save_geometry_path.clone();
        spawn(async move {
            while let Ok(event) = eval.recv::<InkEvent>().await {
                if capture_paper{if let Some(mut context)=assessment{context.0.write().paper=Some(resolved);}}
                if let Some(path)=&save_geometry_path {
                    if let Err(error)=crate::state::save_local(path,&resolved){paper_pending.set(Some((event.ink,event.done)));paper_error.set(format!("Paper settings could not be saved: {error}"));continue;}
                }
                if event.done {
                    if let Some(done) = on_done {
                        done.call(event.ink);
                    }
                    break;
                }
                if let Some(save) = on_ink {
                    save.call(event.ink);
                }
            }
        });
    });
    let (cell, height) = match paper {
        Paper::Hindi if full_sheet => (96.0, HINDI_BAND_MM),
        Paper::Hindi if line_trace => (145.0, 3.0 * HINDI_BAND_MM),
        Paper::English if full_sheet || line_trace => (145.0, ENGLISH_ROW_MM),
        Paper::Hindi if model.is_empty() => (96.0, 3.0 * HINDI_BAND_MM),
        Paper::Hindi => (30.0, 3.0 * HINDI_BAND_MM),
        Paper::English if tracing => (40.0, ENGLISH_ROW_MM),
        Paper::English => (120.0, ENGLISH_ROW_MM),
        Paper::Ruled => (145.0,resolved.line_mm),
        _ => (DIGIT_CELL_MM, DIGIT_CELL_MM),
    };
    let columns = match (paper, tracing) {
        _ if table_trace.is_some() => 2 * equation_width,
        _ if line_trace => 1,
        _ if equation_width > 0 => equation_width,
        (Paper::Digit, true) if digit_width > 0 => 2 * digit_width,
        (Paper::Digit, true) => 10,
        (Paper::Hindi, true) => 6,
        (Paper::English, true) => 3,
        _ => blank_columns,
    };
    let class = match (paper, tracing) {
        (Paper::Hindi, true) if !line_trace => "ink ink-hindi ink-hindi-trace",
        (Paper::Hindi, _) => "ink ink-hindi",
        (Paper::English, _) => "ink ink-english",
        (Paper::Blank, _) => "ink ink-blank",
        (Paper::Ruled, _) => "ink ink-ruled",
        _ => "ink ink-square",
    };
    let class = if full_sheet {
        format!("{class} ink-full-sheet")
    } else {
        class.to_owned()
    };
    let class = if available_width && !full_sheet && matches!(paper, Paper::Hindi | Paper::English) {
        format!("{class} ink-available-width")
    } else { class };
    let english_gap = if english_paper {
        ENGLISH_NOTEBOOK_GAP_MM * scale.vertical
    } else {
        0.0
    };
    let paper_style = format!(
        "--cell:{}px;--height:{}px;--columns:{columns};--notes:{notes};--rows:{lines};--english-gap:{english_gap}px;--rule-gap:{}px;--rule-margin:{}px",
        cell * scale.horizontal,
        height * scale.vertical,resolved.line_mm*scale.vertical,resolved.margin_mm*scale.horizontal
    );
    let model_label = language.text("नमूना", "Example");
    let full_stop = language.text("।", ".");
    let two_rows = language.text(
        "ऊपर बिंदियों पर लिखो, नीचे खुद लिखो।",
        "Trace the dotted digits above, then write in the blank squares below.",
    );
    let done = done_label.unwrap_or_else(|| language.text("हो गया", "Done"));
    let can_finish = on_done.is_some();
    rsx! {
        section { id: "{id}", class: "{class}", style: "{paper_style}",
            if let Some(error)=load_error {p{role:"alert","{error}"}}
            if !paper_error().is_empty(){p{role:"alert","{paper_error}"}
                button{onclick:move |_|{if let Some((ink,done))=paper_pending(){let result=geometry_path.as_ref().map(|p|crate::state::save_local(p,&resolved)).unwrap_or(Ok(()));match result{Ok(())=>{paper_error.set(String::new());paper_pending.set(None);if done{if let Some(callback)=on_done{callback.call(ink);}}else if let Some(callback)=on_ink{callback.call(ink);}},Err(e)=>paper_error.set(e.to_string())}}},"Retry saving paper"}
            }
            if tracing && matches!(paper, Paper::Hindi | Paper::English) {
                p { class: "instructions", {language.text("पहली पंक्ति में बिंदियों पर लिखो। दूसरी पंक्ति में खुद लिखो।", "Trace the dots on the first row. Write on your own on the second row.")} }
                if alphabet_row {
                    p { class: "letter-placement-hint",
                        {match language {
                            Language::Hindi => format!("{model} को सफेद हिस्से में लिखो।"),
                            Language::English => format!("Write {model} in the white band."),
                        }}
                    }
                }
            } else if equation_width > 0 {
                p { class: "instructions", "{two_rows}" }
            } else if digit_width > 0 {
                p { class: "instructions", "{model_label} {model}{full_stop} {two_rows}" }
            } else if tracing && paper == Paper::Digit {
                p { class: "instructions", {language.text("पहले पाँच बिंदियों वाले खाने, फिर पाँच खाली खाने", "Trace the first five squares, then write in the five blank squares.")} }
            }
            if tracing {
                p { class: "trace-direction-key", {language.text("नीले तीर की दिशा में बिंदियों पर लिखो।", "Follow the dots in the direction of the blue arrows.")} }
            }
            div { class: if notebook.is_some() { "ink-scroll notebook-stack" } else { "ink-scroll" },
                if table_trace.is_some() {
                    div { class: "table-trace-headings",
                        span { {language.text("बिंदियों पर लिखो", "Trace")} }
                        span { {language.text("खुद लिखो", "Write on your own")} }
                    }
                }
                if notes > 0 { div { class: "regroup-grid" } }
                if let Some(problem) = notebook {
                    {
                        let sign = match problem.operation { Operation::Add => "+", Operation::Subtract => "−" };
                        rsx! {
                            for (value, operator) in [(problem.left, ""), (problem.right, sign)] {
                                div { class: "notebook-row", aria_hidden: "true",
                                    span { "{operator}" }
                                    span { if value >= 10 { "{value / 10}" } }
                                    span { "{value % 10}" }
                                }
                            }
                        }
                    }
                    div { class: "notebook-rule" }
                }
                if let Some(size) = table_size {
                    div { class: "table-writing-grid",
                        div { class: "table-writing-labels",
                            for groups in 1..=10 { div { "{size} × {groups} =" } }
                        }
                        div { class: "ink-grid" }
                    }
                } else {
                    div { class: "ink-trace-layout",
                        div { class: "ink-example" }
                        div { class: "ink-grid" }
                    }
                }
                if notebook.is_some() { div { class: "notebook-rule" } }
            }
            if !readonly {
                div { class: "actions",
                    button { class: "icon-only", "data-ink-tool": "pen", aria_pressed: "true", aria_label: language.text("पेन", "Pen"), title: language.text("पेन", "Pen") }
                    button { class: "icon-only", "data-ink-tool": "eraser", aria_pressed: "false", aria_label: language.text("रबड़", "Eraser"), title: language.text("रबड़", "Eraser") }
                    button { class: "icon-only", "data-undo": "", aria_label: language.text("एक रेखा हटाओ", "Undo last stroke"), title: language.text("एक रेखा हटाओ", "Undo last stroke") }
                    button { class: "icon-only", "data-clear": "", aria_label: language.text("फिर से लिखो", "Clear writing"), title: language.text("फिर से लिखो", "Clear writing") }
                    if can_finish { button { disabled: crate::exercise_lock::locked(), class: "primary", "data-done": "", "{done}" } }
                }
                p { role: "status", class: "ink-status" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paper_changes_preserve_existing_ink_geometry(){
        let dir=tempfile::tempdir().unwrap();let path=dir.path().join("paper.json");let ruled=crate::saksham::PaperSpec{style:Paper::Ruled,line_mm:9.0,margin_mm:12.0};
        assert_eq!(paper_geometry(Some(&path),false,Paper::English,ruled).unwrap().style,Paper::Ruled);
        assert_eq!(paper_geometry(Some(&path),true,Paper::English,ruled).unwrap().style,Paper::English);
        crate::state::save_local(&path,&ruled).unwrap();assert_eq!(paper_geometry(Some(&path),true,Paper::English,crate::saksham::PaperSpec::legacy(Paper::Digit)).unwrap(),ruled);
        std::fs::write(&path,b"broken").unwrap();assert!(paper_geometry(Some(&path),true,Paper::English,ruled).is_err());assert_eq!(std::fs::read(&path).unwrap(),b"broken");
    }

    #[test]
    fn old_alphabet_cells_merge_without_moving_saved_handwriting() {
        let mut old: Ink=vec![Vec::new();6];
        old[1]=vec![vec![[0.25,0.5],[0.75,0.6]]];
        old[5]=vec![vec![[0.5,0.7]]];
        let rows=alphabet_rows(old);
        assert_eq!(rows.len(),2);
        assert!((rows[0][0][0][0]*145.0-50.0).abs()<0.001);
        assert!((rows[1][0][0][0]*145.0-100.0).abs()<0.001);
        assert_eq!(rows[0][0][0][1],0.5);
        assert_eq!(alphabet_rows(rows.clone()),rows);
        assert!(alphabet_rows(Vec::new()).is_empty());
    }

    #[test]
    fn adjusts_both_axes_from_physical_measurements() {
        let initial = PaperScale::from_saved(Some(4.0), None);
        let corrected = initial.corrected(100.0, 64.0).unwrap();
        assert_eq!(corrected.horizontal, 3.2);
        assert_eq!(corrected.vertical, 5.0);
        assert!(initial.corrected(0.0, 80.0).is_none());
        assert!(initial.corrected(80.0, f64::NAN).is_none());
        assert!(initial.corrected(-80.0, 80.0).is_none());
    }

    #[test]
    fn keeps_legacy_calibration_and_defaults_invalid_values() {
        let legacy = PaperScale::from_saved(Some(4.2), None);
        assert_eq!(legacy.horizontal, 4.2);
        assert_eq!(legacy.vertical, 4.2);
        let default = PaperScale::from_saved(Some(f64::NAN), Some(0.0));
        assert_eq!(default.horizontal, CSS_PIXELS_PER_MM);
        assert_eq!(default.vertical, CSS_PIXELS_PER_MM);
    }
}
