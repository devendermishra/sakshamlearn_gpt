use crate::{
    content::{ArithmeticHelp, Operation, Paper},
    language::Language,
    state::Ink,
};
use dioxus::prelude::*;
use serde::Deserialize;

use saksham_core::handwriting::{
    alphabet_rows, PaperScale, DIGIT_CELL_MM, ENGLISH_NOTEBOOK_GAP_MM, ENGLISH_ROW_MM,
    HINDI_BAND_MM, WORK_GRID_COLUMNS,
};

#[derive(Deserialize)]
struct InkEvent {
    ink: Ink,
    done: bool,
}

#[derive(Clone, Copy)]
pub struct AvailableWidth(pub bool);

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
    #[props(default)] notebook: Option<ArithmeticHelp>,
    #[props(default)] table_size: Option<u8>,
    #[props(default)] table_trace: Option<u8>,
    #[props(default)] language: Language,
    #[props(default)] done_label: Option<&'static str>,
    #[props(default)] on_ink: Option<EventHandler<Ink>>,
    #[props(default)] on_done: Option<EventHandler<Ink>>,
) -> Element {
    let alphabet_row =
        paper == Paper::English && model.len() == 1 && model.as_bytes()[0].is_ascii_alphabetic();
    let initial = if alphabet_row {
        alphabet_rows(initial)
    } else {
        initial
    };
    let available_width = available_width
        || alphabet_row
        || try_consume_context::<AvailableWidth>().is_some_and(|v| v.0);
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
        Paper::Hindi | Paper::English | Paper::Blank => 1,
    };
    let config = serde_json::json!({
        "id": id, "model": model, "initial": initial, "readonly": readonly,
        "square": !matches!(paper, Paper::Hindi | Paper::English | Paper::Blank),
        "plain": paper == Paper::Blank,
        "fullSheet": full_sheet, "availableWidth": available_width, "alphabetRow": alphabet_row, "lineTrace": line_trace, "equationWidth": equation_width,
        "englishPaper": english_paper, "digitWidth": digit_width,
        "sentenceWidth": 145.0 * scale.horizontal,
        "blankColumns": blank_columns, "noteColumns": notes, "lines": lines,
        "tableTrace": table_trace,
        "allowMouse": !cfg!(target_os = "android"), "english": language == Language::English,
    });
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
        spawn(async move {
            while let Ok(event) = eval.recv::<InkEvent>().await {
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
        _ => "ink ink-square",
    };
    let class = if full_sheet {
        format!("{class} ink-full-sheet")
    } else {
        class.to_owned()
    };
    let class = if available_width && !full_sheet && matches!(paper, Paper::Hindi | Paper::English)
    {
        format!("{class} ink-available-width")
    } else {
        class
    };
    let english_gap = if english_paper {
        ENGLISH_NOTEBOOK_GAP_MM * scale.vertical
    } else {
        0.0
    };
    let paper_style = format!(
        "--cell:{}px;--height:{}px;--columns:{columns};--notes:{notes};--rows:{lines};--english-gap:{english_gap}px",
        cell * scale.horizontal,
        height * scale.vertical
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
