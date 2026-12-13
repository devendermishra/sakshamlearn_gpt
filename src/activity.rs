use crate::{
    content::{ArithmeticHelp, Kind, Paper, Question},
    math_help::{ArithmeticHelper, NumberCheck},
    progress::Input,
    state::{HelperDraft, Ink},
    writing::InkPad,
};


// Optional, pane-owned answer memory. Standalone lessons do not provide this context.
#[derive(Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ActivityDraft {
    #[serde(default)]
    pub assessment: Option<crate::assessment::Context>,
    pub correction_required: bool,
    pub selected: Option<usize>,
    pub missed: bool,
    pub choices_shown: bool,
    pub passage_ready: bool,
    pub answer_mode: bool,
    pub starter: Option<String>,
    pub write_mode: bool,
    pub table_entry: TableEntry,
    pub table_checking_writing: bool,
}

#[derive(Clone, Copy)]
pub struct ActivityMemory(pub Signal<ActivityDraft>);

// Daily exercises require a checked correct response before moving on.
#[derive(Clone, Copy)]
pub(crate) struct RequireCorrect;
fn requires_correct() -> bool { try_consume_context::<RequireCorrect>().is_some() }
#[derive(Clone, Copy)]
struct AssessmentMemory(Signal<crate::assessment::Context>);
fn note_error() {
    if let Some(mut m) = try_consume_context::<AssessmentMemory>() { m.0.write().prior_errors = true; }
}
fn note_hint() {
    if let Some(mut m) = try_consume_context::<AssessmentMemory>() { let mut c=m.0.write(); c.hint_used=true; c.model_visible=true; }
}
pub(crate) fn note_solution() {
    if let Some(mut m) = try_consume_context::<AssessmentMemory>() { let mut c=m.0.write(); c.solution_exposed=true; c.model_visible=true; }
}


pub(crate) fn note_helper() {
    if let Some(mut m)=try_consume_context::<AssessmentMemory>() {m.0.write().helper_used=true;}
}

#[component]
pub fn AnswerFeedback(correct: bool, text: String) -> Element {
    rsx! {
        div { class: if correct { "answer-feedback correct" } else { "answer-feedback incorrect" }, role: "status",
            span { class: "answer-symbol", aria_hidden: "true", if correct { "✓" } else { "✕" } }
            span { "{text}" }
        }
    }
}

#[component]
fn CorrectAnswer(language: Language, on_advance: EventHandler<()>) -> Element {
    rsx! {
        AnswerFeedback { correct: true, text: language.text("सही!", "Correct!") }
        button { disabled: crate::exercise_lock::locked(), class: "primary", onclick: crate::exercise_lock::guard(move |_| on_advance.call(())),
            {language.text("आगे", "Next")}
        }
    }
}

#[component]
fn SolveActivity(
    prompt: String,
    solution: String,
    answer: Vec<u8>,
    helper: Option<ArithmeticHelp>,
    notebook: bool,
    #[props(default)] table_size: Option<u8>,
    lines: usize,
    initial: Ink,
    helper_draft: HelperDraft,
    scale: PaperScale,
    language: Language,
    on_ink: EventHandler<Ink>,
    on_input: EventHandler<Input>,
) -> Element {
    let memory = try_use_context::<ActivityMemory>();
    let strict = requires_correct();
    let resume = table_size.is_some() && memory.is_some_and(|m| m.0.peek().table_checking_writing);
    let mut checked = use_signal(|| resume.then(|| initial.clone()));
    use_effect(move || {
        let checking = checked().is_some();
        if table_size.is_some() {
            if let Some(mut memory) = memory {
                if memory.0.peek().table_checking_writing != checking {
                    memory.0.write().table_checking_writing = checking;
                }
            }
        }
    });
    let mut correct = use_signal(|| None::<bool>);
    let mut tried = use_signal(|| false);
    use_effect(move || {
        if strict {
            if let Some(mut memory) = memory {
                let required = match correct() {
                    Some(true) => false,
                    Some(false) => true,
                    None => tried() || memory.0.peek().correction_required,
                };
                if memory.0.peek().correction_required != required {
                    memory.0.write().correction_required = required;
                }
            }
        }
    });
    let equation = if notebook { helper } else { None };
    let paper = equation.map_or(Paper::Digit, ArithmeticHelp::notebook_paper);
    let legacy = answer.is_empty();
    let label = if legacy {
        language.text("हल देखो", "Check solution")
    } else {
        language.text("जवाब दर्ज करो", "Enter answer")
    };
    let answer_label = if answer.len() > 1 {
        language.text(
            "अपनी लिखी संख्याएँ क्रम से दर्ज करो।",
            "Enter the numbers you wrote, in order.",
        )
    } else {
        language.text("अपना लिखा जवाब दर्ज करो।", "Enter the answer you wrote.")
    };
    rsx! {
        h2 { class: if notebook { "visually-hidden" } else { "" }, "{prompt}" }
        if let Some(help) = helper {
            ArithmeticHelper { help, language, scale, initial: helper_draft,
                on_draft: move |draft| on_input.call(Input::Helper(draft)) }
        }
        if let Some(work) = checked() {
            InkPad { key: "{language.code()}", id: "checked-math-ink", model: "", initial: work.clone(),
                scale, lines, paper, notebook: equation, table_size, language, readonly: true }
            if legacy || correct().is_some() {
                h3 { {language.text("सही हल", "Worked solution")} }
                p { class: "passage", "{solution}" }
                if correct() == Some(true) {
                    CorrectAnswer { language, on_advance: move |_| {
                        on_input.call(Input::SubmitSolution { ink: work.clone(), correct: true });
                    } }
                } else {
                    if correct() == Some(false) {
                        AnswerFeedback { correct: false, text: language.text("फिर कोशिश करो।", if strict { "Try again." } else { "Try again next time." }) }
                    }
                    if strict && !legacy {
                        button { class: "primary", onclick: move |_| { correct.set(None); tried.set(false); },
                            {language.text("फिर कोशिश करो", "Try again")} }
                    } else {
                    button { disabled: crate::exercise_lock::locked(), class: "primary", onclick: crate::exercise_lock::guard(move |_| {
                        let input = if legacy { Input::Submit(work.clone()) }
                            else { Input::SubmitSolution { ink: work.clone(), correct: false } };
                        on_input.call(input);
                    }), {language.text("आगे", "Next")} }
                    }
                }
            } else {
                if let Some(size) = table_size {
                    TableAnswers { size, language, written: true,
                        on_done: move |_| correct.set(Some(true)) }
                } else {
                    NumberCheck { label: answer_label, expected: answer, language,
                        on_correct: move |_| correct.set(Some(true)), on_wrong: move |_| { note_error(); tried.set(true); } }
                }
                button { class: "quiet", onclick: move |_| {
                    checked.set(None); tried.set(false);
                    if table_size.is_some() {
                        if let Some(mut memory) = memory { memory.0.write().table_entry = TableEntry::default(); }
                    }
                },
                    {language.text("लिखा हुआ बदलो", "Edit writing")} }
                if tried() {
                    button { class: "quiet", onclick: move |_| { note_solution(); correct.set(Some(false)); },
                        {language.text("हल दिखाओ", "Show worked solution")} }
                }
            }
        } else {
            if notebook {
                p {
                    {match paper {
                        Paper::NotebookCarry => language.text("आगे जाने वाली दहाई ऊपर लिखो। जवाब रेखा के नीचे लिखो।", "Write the carry above the tens. Write the answer below the line."),
                        Paper::NotebookBorrow => language.text("नई दहाई और इकाइयाँ ऊपर लिखो। जवाब रेखा के नीचे लिखो।", "Write the new tens and ones above. Write the answer below the line."),
                        _ => language.text("रेखा के नीचे जवाब लिखो।", "Write the answer under the line."),
                    }}
                }
            } else if table_size.is_some() {
                p { {language.text("हर पूरी संख्या एक खाने में लिखो, जैसे 10 या 100।", "Write each whole number in one box, such as 10 or 100.")} }
            } else {
                p { {language.text("खानों में अपना हल लिखो। हर खाने में एक अंक या चिह्न लिखो।", "Write your working in the grid. Use one square for each digit or symbol.")} }
            }
            {rsx! {
                InkPad { key: "{language.code()}", id: "solve-math-ink", model: "", initial, scale,
                    lines, paper, notebook: equation, table_size, language, done_label: label, on_ink,
                    on_done: move |ink| checked.set(Some(ink)) }
            }}
        }
    }
}
use crate::{language::Language, writing::PaperScale};
use dioxus::prelude::*;
#[component]
fn Choice(
    passage: String,
    question: Question,
    #[props(default)] recall: bool,
    language: Language,
    on_done: EventHandler<bool>,
) -> Element {
    let memory = try_use_context::<ActivityMemory>();
    let strict = requires_correct();
    let saved = memory.map(|m| m.0.peek().clone()).unwrap_or_default();
    let mut show = use_signal(|| !recall || saved.choices_shown);
    let mut missed = use_signal(|| saved.missed);
    let mut wrong = use_signal(|| saved.selected.is_some_and(|index| index != question.answer));
    let mut correct = use_signal(|| saved.selected == Some(question.answer));
    let mut selected = use_signal(|| saved.selected);
    let choices = use_signal(|| crate::choices::four(&question,saved.selected));
    let answer = question.answer;
    use_effect(move || {
        let (shown, missed, selected) = (show(), missed(), selected());
        if let Some(mut memory) = memory {
            let mut next = memory.0.peek().clone();
            next.choices_shown = shown; next.missed = missed; next.selected = selected;
            if strict { next.correction_required = selected.is_some_and(|index| index != answer); }
            if *memory.0.peek() != next { memory.0.set(next); }
        }
    });
    let q = question;
    let answer_label = language.text("सही जवाब है:", "The correct answer is");
    rsx! {
        if !passage.is_empty() { p { class: "passage", "{passage}" } }
        h2 { class: "exercise-prompt", "{q.prompt}" }
        if !show() {
            p { {language.text("पहले अपना जवाब सोचो।", "Think of your answer first.")} }
            button { class: "primary", onclick: move |_| show.set(true), {language.text("विकल्प देखो", "Show choices")} }
            button { class: "quiet", onclick: move |_| { note_hint(); missed.set(true); show.set(true); }, {language.text("संकेत चाहिए", "I need a hint")} }
        } else {
        div { class: "cards answers",
            for (index, option) in choices() {
                button { key: "{index}", disabled: correct(), aria_pressed: selected()==Some(index),
                    class: if selected()==Some(index) { if index==q.answer { "answer-choice answer-correct" } else { "answer-choice answer-wrong" } } else { "answer-choice" },
                    onclick: move |_| {
                    if !correct() {
                        selected.set(Some(index));
                        if index == q.answer { correct.set(true); }
                        else { note_error(); missed.set(true); wrong.set(true); }
                    }
                },
                    if selected()==Some(index) { span { class: "choice-mark", aria_hidden: "true", if index==q.answer { "✓" } else { "✕" } } }
                    "{option}"
                }
            }
        }
        if correct() {
            CorrectAnswer { language, on_advance: move |_| on_done.call(missed()) }
        } else if missed() {
            if wrong() {
                AnswerFeedback { correct: false, text: language.text(
                    "फिर कोशिश करो। सवाल और विकल्प फिर देखो।",
                    "Try again. Look at the question and choices once more.",
                ) }
            } else {
                p { role: "status", "{answer_label} {q.options[q.answer]}" }
            }
            if strict {
                button { disabled: true, class: "quiet", {language.text("आगे", "Next")} }
            } else {
                button { disabled: crate::exercise_lock::locked(), class: "quiet", onclick: crate::exercise_lock::guard(move |_| on_done.call(true)), {language.text("आगे", "Next")} }
            }
        }
        }
    }
}

#[component]
fn PassageActivity(
    script: String,
    question: Question,
    #[props(default)] listen: bool,
    language: Language,
    on_done: EventHandler<bool>,
) -> Element {
    let memory = try_use_context::<ActivityMemory>();
    let saved = memory.map(|m| m.0.peek().clone()).unwrap_or_default();
    let mut ready = use_signal(|| saved.passage_ready);
    use_effect(move || {
        let ready=ready();
        if let Some(mut memory)=memory {
            let mut next=memory.0.peek().clone(); next.passage_ready=ready;
            if *memory.0.peek()!=next { memory.0.set(next); }
        }
    });
    let repeat = if listen {
        language.text("फिर सुनो", "Listen again")
    } else {
        language.text("फिर पढ़ो", "Read again")
    };
    let next = if listen {
        language.text("सुन लिया", "I listened")
    } else {
        language.text("पढ़ लिया", "I’ve read it")
    };
    rsx! {
        if ready() {
            Choice { passage: String::new(), question, language, on_done }
            button { disabled: crate::exercise_lock::locked(), class: "quiet", onclick: crate::exercise_lock::guard(move |_| ready.set(false)), "{repeat}" }
        } else {
            if listen {
                h2 { {language.text("ध्यान से सुनो", "Listen carefully")} }
                details { open: true,
                    summary { {language.text("बड़े पढ़कर सुनाएँ", "An adult can read this aloud")} }
                    p { class: "passage", "{script}" }
                }
            } else {
                p { class: "passage", "{script}" }
            }
            button { class: "primary", onclick: move |_| ready.set(true), "{next}" }
        }
    }
}

#[component]
fn TalkActivity(
    picture: String,
    prompt: String,
    starters: Vec<String>,
    adult: String,
    initial: Ink,
    scale: PaperScale,
    on_ink: EventHandler<Ink>,
    on_written: EventHandler<Ink>,
    language: Language,
    paper: Paper,
    on_done: EventHandler<()>,
) -> Element {
    let memory=try_use_context::<ActivityMemory>();
    let saved=memory.map(|m|m.0.peek().clone()).unwrap_or_default();
    let mut picked=use_signal(||saved.starter);
    let mut write=use_signal(||saved.write_mode);
    use_effect(move || {
        let (starter,write_mode)=(picked(),write());
        if let Some(mut memory)=memory {
            let mut next=memory.0.peek().clone(); next.starter=starter; next.write_mode=write_mode;
            if *memory.0.peek()!=next { memory.0.set(next); }
        }
    });
    rsx! {
        p { class: "picture-cue", "{picture}" }
        h2 { "{prompt}" }
        details { summary { {language.text("बड़ों के लिए बातचीत का संकेत", "Conversation cue for adults")} } p { class: "learning-text", "{adult}" } }
        if write() {
            InkPad { key: "{language.code()}", language, id: "talk-ink", model: "", initial, scale, paper, on_ink, on_done: on_written }
        } else {
            div { class: "cards",
                for starter in starters {
                    button { key: "{starter}", aria_pressed: picked().as_deref() == Some(starter.as_str()),
                        class: "learning-text", onclick: move |_| picked.set(Some(starter.clone())), "{starter}" }
                }
            }
            if let Some(response) = picked() {
                p { class: "learning-text", role: "status", "{response}" }
            }
            button { class: "quiet", onclick: move |_| write.set(true), {language.text("लिखकर बताओ", "Write your answer")} }
            button { disabled: crate::exercise_lock::locked(), class: "primary", onclick: crate::exercise_lock::guard(move |_| on_done.call(())), {language.text("बात हो गई", "Done talking")} }
        }
    }
}

#[component]
fn WrittenAnswer(
    passage: String,
    question: Question,
    initial: Ink,
    scale: PaperScale,
    on_ink: EventHandler<Ink>,
    on_written: EventHandler<Ink>,
    language: Language,
    paper: Paper,
    on_done: EventHandler<bool>,
) -> Element {
    let memory=try_use_context::<ActivityMemory>();
    let saved=memory.map(|m|m.0.peek().clone()).unwrap_or_default();
    let mut tap=use_signal(||saved.answer_mode);
    use_effect(move || {
        let tap=tap();
        if let Some(mut memory)=memory {
            let mut next=memory.0.peek().clone(); next.answer_mode=tap;
            if *memory.0.peek()!=next { memory.0.set(next); }
        }
    });
    rsx! {
        if tap() {
            Choice { passage, question, language, on_done }
        } else {
            p { class: "passage", "{passage}" }
            h2 { "{question.prompt}" }
            {rsx! {
                InkPad { key: "{language.code()}", language, id: "answer-ink", model: "", initial, scale, paper, on_ink,
                    on_done: on_written }
            }}
            button { class: "quiet", onclick: move |_| tap.set(true), {language.text("जवाब चुनो", "Choose an answer")} }
        }
    }
}

#[component]
pub(crate) fn TableConcept(size: u8, language: Language) -> Element {
    rsx! {
        details { class: "table-concept",
            summary { onclick:move |_|note_solution(), {language.text("पहाड़े का मतलब समझो", "Understand the table")} }
            p { {match language {
                Language::Hindi => format!("{size} × समूहों की संख्या: हर समूह में {size} वस्तुएँ हैं।"),
                Language::English => format!("{size} × number of groups: each group contains {size} objects."),
            }} }
            div { class: "table-concept-examples",
                for groups in 0u8..=10 {
                    figure { key: "{groups}",
                        figcaption { class: "table-concept-meaning",
                            p { {match language {
                                Language::Hindi => format!("{size} के {groups} समूह"),
                                Language::English if groups == 1 => format!("1 group of {size}"),
                                Language::English => format!("{groups} groups of {size}"),
                            }} }
                        strong { "{size} × {groups} = {size * groups}" }
                        }
                        div { class: "table-concept-pattern",
                        div { class: "table-group-diagram", aria_hidden: "true",
                            if groups == 0 {
                                span { class: "table-zero", "∅" }
                            }
                            for group in 0..groups {
                                if group > 0 { span { "+" } }
                                span { class: if group + 1 == groups { "table-object-group table-new-group" } else { "table-object-group" },
                                    for dot in 0..size { span { key: "{dot}", class: "table-dot" } }
                                }
                            }
                        }
                        p { class: "table-total", {language.text("कुल", "Total")} " = {size * groups}" }
                        if groups == 0 {
                            p { {language.text("कोई समूह नहीं, इसलिए कोई वस्तु नहीं।", "No groups means no objects.")} }
                        }
                        if groups > 0 { p { class: "table-addition",
                            {(0..groups).map(|_| size.to_string()).collect::<Vec<_>>().join(" + ")}
                            " = {size * groups}"
                        } }
                        if groups > 0 {
                            p { class: "table-from-previous",
                                {language.text("पिछला कुल", "Previous total")}
                                " {size * (groups - 1)} + {size} = {size * groups}"
                            }
                            p { class: "table-count-on",
                                {language.text("पिछले कुल से आगे गिनो: ", "Count on from the previous total: ")}
                                {(size * (groups - 1)..=size * groups).map(|number| number.to_string()).collect::<Vec<_>>().join(" → ")}
                            }
                        }
                        }
                    }
                }
            }
            p { {match language {
                Language::Hindi => format!("हर नया समूह जोड़ने पर कुल में {size} और जुड़ते हैं।"),
                Language::English => format!("Each new group adds {size} more to the total."),
            }} }
        }
    }
}

// Stored inside the existing exercise draft, independently of ink and rough work.
#[derive(Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TableEntry {
    size: u8,
    index: usize,
    answers: [String; 10],
    correct: [bool; 10],
    wrong: bool,
    missed: bool,
}

impl TableEntry {
    fn restored(mut self, size: u8) -> Self {
        if self.size != size { return Self { size, ..Self::default() }; }
        // Reject stale checked answers and never skip unfinished facts.
        for index in 0..10 {
            self.correct[index] &= crate::math_help::parse_numbers(&self.answers[index])
                == Some(vec![size * (index as u8 + 1)]);
        }
        self.index = self.index.min(9);
        if let Some(first) = self.correct.iter().position(|done| !done) {
            self.index = self.index.min(first);
        }
        self
    }
}

// Stable across breaks/restarts, with the correct answer in a shuffled position.
fn table_choices(size: u8, index: usize) -> Vec<u8> {
    use rand::{seq::SliceRandom, SeedableRng};
    let expected = i16::from(size) * (index as i16 + 1);
    let mut choices = vec![expected as u8];
    for offset in [i16::from(size), -i16::from(size), 1, -1, 2, -2, 3, -3, 4, -4] {
        let candidate = expected + offset;
        if (0..=255).contains(&candidate) && !choices.contains(&(candidate as u8)) {
            choices.push(candidate as u8);
            if choices.len() == 5 { break; }
        }
    }
    let mut rng = rand::rngs::StdRng::seed_from_u64(u64::from(size) * 31 + index as u64);
    choices.shuffle(&mut rng);
    choices
}

#[cfg(test)]
mod table_entry_tests {
    use super::*;

    #[test]
    fn five_table_choices_are_unique_stable_and_include_each_answer() {
        let mut positions = std::collections::BTreeSet::new();
        for size in 1..=10 {
            for index in 0..10 {
                let choices = table_choices(size, index);
                assert_eq!(choices.len(), 5);
                assert_eq!(choices.iter().collect::<std::collections::BTreeSet<_>>().len(), 5);
                let expected = size * (index as u8 + 1);
                positions.insert(choices.iter().position(|value| *value == expected).unwrap());
                assert_eq!(choices, table_choices(size, index));
            }
        }
        assert_eq!(positions.len(), 5);
    }

    #[test]
    fn older_drafts_default_to_an_unanswered_table() {
        let old: ActivityDraft = serde_json::from_str("{}").unwrap();
        let restored = old.table_entry.restored(10);
        assert_eq!(restored.index, 0);
        assert!(restored.correct.iter().all(|done| !done));
        assert!(!old.table_checking_writing);
    }

    #[test]
    fn restore_retains_partial_work_and_errors_but_rejects_stale_confirmations() {
        let mut entry = TableEntry { size: 10, index: 1, missed: true, ..Default::default() };
        entry.answers[0] = "१०".into(); entry.correct[0] = true;
        entry.answers[1] = "2".into();
        let round_trip: TableEntry = serde_json::from_str(&serde_json::to_string(&entry).unwrap()).unwrap();
        assert!(round_trip.clone().restored(10) == entry);
        entry.correct[1] = true; entry.index = usize::MAX;
        let repaired = entry.clone().restored(10);
        assert_eq!(repaired.index, 1); assert!(!repaired.correct[1]);
        assert!(repaired.missed);
        let other_table = entry.restored(3);
        assert_eq!(other_table.index, 0);
        assert!(other_table.answers.iter().all(String::is_empty));
    }
}

#[component]
fn TableAnswers(size: u8, language: Language, #[props(default)] written: bool,
    on_done: EventHandler<bool>) -> Element {
    let memory = try_use_context::<ActivityMemory>();
    let strict = requires_correct();
    let saved = memory.map(|m| m.0.peek().table_entry.clone()).unwrap_or_default();
    let mut entry = use_signal(|| saved.restored(size));
    use_effect(move || {
        let value = entry();
        if let Some(mut memory) = memory {
            let mut draft = memory.0.peek().clone();
            if strict {
                if value.wrong { draft.correction_required = true; }
                else if value.correct[value.index] { draft.correction_required = false; }
            }
            draft.table_entry = value;
            if *memory.0.peek() != draft { memory.0.set(draft); }
        }
    });
    let state = entry();
    let index = state.index;
    let confirmed = state.correct[index];
    let answer = state.answers[index].clone();
    let equation = format!("{size} × {} =", index + 1);
    let progress = match language {
        Language::Hindi => format!("पहाड़ा: {} / 10", index + 1),
        Language::English => format!("Fact {} of 10", index + 1),
    };
    let mut edit = move |value: String| {
        let value: String = value.chars().filter(|ch| ch.is_ascii_digit() || ('०'..='९').contains(ch)).take(3).collect();
        let mut next = entry.write();
        if !next.correct[index] { next.answers[index] = value; next.wrong = false; }
    };
    rsx! {
        section { class: "table-answer-entry", aria_label: language.text("पहाड़े का जवाब", "Times table answer"),
            p { class: "table-fact-progress", "{progress}" }
            p { if strict {
                    if written { {language.text("इस पंक्ति में लिखी संख्या चुनो।", "Tap the number you wrote in this row.")} }
                    else { {language.text("सही जवाब चुनो।", "Tap the correct answer.")} }
                } else if written { {language.text("इस पंक्ति में लिखा जवाब दर्ज करो।", "Enter the answer you wrote in this row.")} }
                else { {language.text("जवाब दबाओ, फिर जाँचो।", "Tap your answer, then check.")} } }
            form { onsubmit: move |event| {
                event.prevent_default();
                if strict || confirmed || entry.peek().answers[index].is_empty() { return; }
                let valid = crate::math_help::parse_numbers(&entry.peek().answers[index]) == Some(vec![size * (index as u8 + 1)]);
                let mut next = entry.write();
                next.correct[index] = valid;
                next.wrong = !valid;
                if !valid { next.missed = true; note_error(); }
            },
                if strict {
                    p { class: "table-fact-equation", "{equation} " if answer.is_empty() { "?" } else { "{answer}" } }
                    div { class: "table-answer-choices", role: "group", aria_label: language.text("पाँच जवाब", "Five answer choices"),
                        for option in table_choices(size, index) {
                            button { r#type: "button", disabled: confirmed,
                                aria_pressed: answer == option.to_string(),
                                class: if answer == option.to_string() {
                                    if confirmed { "answer-choice answer-correct" } else if state.wrong { "answer-choice answer-wrong" } else { "answer-choice" }
                                } else { "answer-choice" },
                                onclick: move |_| {
                                    if entry.peek().correct[index] { return; }
                                    let valid = option == size * (index as u8 + 1);
                                    let mut next = entry.write();
                                    next.answers[index] = option.to_string();
                                    next.correct[index] = valid;
                                    next.wrong = !valid;
                                    if !valid { next.missed = true; note_error(); }
                                },
                                "{option}"
                                if answer == option.to_string() { span { aria_hidden: "true", if confirmed { " ✓" } else if state.wrong { " ✕" } } }
                            }
                        }
                    }
                } else {
                label { class: "table-fact-equation", "{equation}"
                    input { aria_label: equation, r#type: "text", inputmode: "none", autocomplete: "off", maxlength: 3,
                        value: "{answer}", disabled: confirmed,
                        oninput: move |event| edit(event.value()) }
                }
                div { class: "keypad table-number-pad", role: "group", aria_label: language.text("अंकों का कीपैड", "Numeric keypad"),
                    for digit in ["1", "2", "3", "4", "5", "6", "7", "8", "9"] {
                        button { r#type: "button", disabled: confirmed, onclick: move |_| {
                            let value = format!("{}{digit}", entry.peek().answers[index]); edit(value);
                        }, "{digit}" }
                    }
                    span { aria_hidden: "true" }
                    button { r#type: "button", disabled: confirmed, onclick: move |_| {
                        let value = format!("{}0", entry.peek().answers[index]); edit(value);
                    }, "0" }
                    button { r#type: "button", disabled: confirmed,
                        aria_label: language.text("एक अंक मिटाओ", "Backspace"), title: language.text("एक अंक मिटाओ", "Backspace"),
                        onclick: move |_| { let mut value = entry.peek().answers[index].clone(); value.pop(); edit(value); }, "⌫" }
                }
                }
                div { class: "table-fact-feedback", aria_live: "polite",
                    if confirmed { AnswerFeedback { correct: true, text: language.text("सही!", "Correct!") } }
                    else if state.wrong { AnswerFeedback { correct: false, text: language.text("फिर कोशिश करो।", "Try again.") } }
                }
                div { class: "table-fact-actions",
                    if !strict {
                        button { class: "primary", r#type: "submit", disabled: confirmed || answer.is_empty(),
                            {language.text("जाँचो", "Check")} }
                    }
                    if index < 9 {
                    button { class: "primary", r#type: "button", disabled: !confirmed,
                        onclick: move |_| {
                            if !entry.peek().correct[index] { return; }
                            if index < 9 { let mut next = entry.write(); next.index += 1; next.wrong = false; }
                        },
                        {language.text("आगे", "Next")} }
                    } else {
                        button { class: "primary", r#type: "button", disabled: !confirmed || crate::exercise_lock::locked(),
                            onclick: crate::exercise_lock::guard(move |_| {
                                if entry.peek().correct.iter().all(|done| *done) { on_done.call(entry.peek().missed); }
                            }), {language.text("आगे", "Next")} }
                    }
                }
            }
        }
    }
}

#[component]
fn TableActivity(
    size: u8,
    writing: bool,
    initial: Ink,
    scale: PaperScale,
    language: Language,
    on_input: EventHandler<Input>,
) -> Element {
    let prompt = match language {
        Language::Hindi => format!("{size} का पूरा पहाड़ा: ×1 से ×10"),
        Language::English => format!("The complete {size} times table: ×1 to ×10"),
    };
    rsx! {
        TableConcept { size, language }
        section { class: "table-sheet",
        if writing {
            SolveActivity { prompt,
                solution: (1..=10).map(|groups| format!("{size} × {groups} = {}", size * groups)).collect::<Vec<_>>().join("\n"),
                answer: (1..=10).map(|groups| size * groups).collect::<Vec<_>>(),
                helper: None, notebook: false, table_size: Some(size), lines: 10, initial, helper_draft: HelperDraft::default(), scale, language,
                on_ink: move |ink| on_input.call(Input::Draft(ink)), on_input }
        } else {
            h2 { "{prompt}" }
            TableAnswers { size, language,
                on_done: move |missed| on_input.call(Input::Answer(missed)) }
        }
        }
    }
}

#[component]
pub fn Activity(
    kind: Kind,
    #[props(default)] picture: Option<String>,
    #[props(default)] rough_key: Option<String>,
    initial: Ink,
    scale: PaperScale,
    #[props(default)] recall: bool,
    #[props(default)] helper_draft: HelperDraft,
    #[props(default)] language: Language,
    #[props(default)] ruled_paper: Paper,
    #[props(default)] handwriting: bool,
    #[props(default)] revision_source: Option<(Ink, usize)>,
    on_input: EventHandler<Input>,
) -> Element {
    let memory = try_use_context::<ActivityMemory>();
    let mut evidence = use_signal(|| memory.and_then(|m|m.0.peek().assessment.clone()).unwrap_or_default());
    use_context_provider(|| AssessmentMemory(evidence));
    use_effect(move || {
        let context = evidence();
        if let Some(mut memory) = memory {
            if memory.0.peek().assessment.as_ref()!=Some(&context) {
                let mut next = memory.0.peek().clone(); next.assessment = Some(context); memory.0.set(next);
            }
        }
    });
    let on_input = crate::exercise_lock::input_handler(on_input);
    let on_input = EventHandler::new(move |input: Input| {
        if matches!(input, Input::Helper(_)) { evidence.write().helper_used = true; }
        if input.is_draft() { on_input.call(input); }
        else { on_input.call(Input::Assessed(Box::new(input),evidence.peek().clone())); }
    });
    let on_done = move |missed| on_input.call(Input::Answer(missed));
    let on_ink = move |ink| on_input.call(Input::Draft(ink));
    let on_written = move |ink| on_input.call(Input::Submit(ink));
    let picture_groups = if recall { None } else { crate::pictures::groups(&kind) };
    let content = match kind {
        Kind::Table { size, writing } => rsx! {
            TableActivity { size, writing, initial, scale, language, on_input }
        },
        Kind::Choice(question) => {
            rsx! { Choice { passage: "", question, recall, language, on_done } }
        }
        Kind::Picture(picture, question) => {
            let (src, alt) = picture.illustration();
            rsx! {
                img { class: "lesson-picture", src, alt }
                Choice { passage: "", question, language, on_done }
            }
        }
        Kind::ReadOnly(text) => rsx! {
            section { class: "reading-only", lang: language.code(),
                h2 { {language.text("केवल पढ़ने का अभ्यास", "Reading practice")} }
                p { class: "learning-text", style: "white-space: pre-line; line-height: 1.8; font-size: clamp(28px, 3vw, 36px); font-family: 'Noto Sans Devanagari', sans-serif", "{text}" }
                button { class: "primary", disabled: crate::exercise_lock::locked(),
                    onclick: move |_| on_input.call(Input::ReadDone),
                    {language.text("पूरा किया", "Mark done")}
                }
            }
        },
        Kind::Read(script, question) => {
            rsx! { PassageActivity { script, question, language, on_done } }
        }
        Kind::Listen(script, question) => {
            rsx! { PassageActivity { script, question, listen: true, language, on_done } }
        }
        Kind::Count {
            quantity,
            visual,
            question,
        } => rsx! {
            div { class: "count-objects", aria_label: language.text("गिनने के लिए चित्र", "Objects to count"),
                for index in 0..quantity { span { key: "{index}",
                    if visual == "🍎" { crate::pictures::Image { id: "apple".to_string(), language, compact: true } }
                    else if visual == "🔵" { crate::pictures::Image { id: "ball".to_string(), language, compact: true } }
                    else { "{visual}" }
                } }
            }
            Choice { passage: "", question, language, on_done }
        },
        Kind::Answer(passage, question) => rsx! {
            WrittenAnswer { passage, question, initial, scale, language, paper: ruled_paper, on_ink, on_written, on_done }
        },
        Kind::Talk {
            picture,
            prompt,
            starters,
            adult,
        } => rsx! {
            TalkActivity { picture, prompt, starters, adult, initial, scale, language, paper: ruled_paper, on_ink, on_written,
                on_done: move |_| on_done(false) }
        },
        Kind::Trace {
            model,
            guidance,
            paper,
        } => rsx! {
            h2 { {language.text("बिंदियों पर लिखो, फिर खुद लिखो", "Trace the dots, then write on your own")} }
            if !guidance.is_empty() { details { summary { {language.text("लिखने का तरीका", "How to write")} } p { class: "learning-text", "{guidance}" } } }
            {rsx! {
                InkPad { key: "{language.code()}", language, id: "trace-ink", model, initial, scale, paper, on_ink, on_done: on_written }
            }}
        },
        Kind::Compose(prompt, lines, dictation) => rsx! {
            h2 { class: "exercise-prompt", "{prompt}" }
            if let Some(words) = dictation {
                details { summary { {language.text("बड़े बोलकर सुनाएँ", "An adult can read this aloud")} } p { class: "learning-text", "{words}" } }
            }
            {rsx! {
                InkPad { key: "{language.code()}", language, id: "compose-ink", model: "", initial, scale, paper: ruled_paper, lines, on_ink, on_done: on_written }
            }}
        },
        Kind::Revise(prompt, lines) => rsx! {
            h2 { "{prompt}" }
            if let Some((ink, previous_lines)) = revision_source {
                p { {language.text("तुम्हारी पिछली लिखाई", "Your previous writing")} }
                InkPad { id: "previous-writing", model: "", initial: ink, scale,
                    lines: previous_lines, language, paper: ruled_paper, readonly: true }
            } else {
                p { {language.text("याद करके वाक्य लिखो।", "Write the sentence again from memory.")} }
            }
            InkPad { id: "revision-ink", model: "", initial, scale, lines, language,
                paper: ruled_paper, on_ink, on_done: on_written }
        },
        Kind::Solve {
            prompt,
            solution,
            answer,
            helper,
            lines,
            notebook,
        } => rsx! {
            SolveActivity { prompt, solution, answer, helper, notebook, lines, initial, helper_draft, scale, language, on_ink, on_input }
        },
    };
    rsx! { div { class: if handwriting { "handwriting-content" } else { "" },
        if let Some(id) = picture { crate::pictures::Image { id, language } }
        if let Some((groups,size)) = picture_groups {
            div { class: "picture-groups", aria_label: language.text("बराबर समूह", "Equal groups"),
                for group in 0..groups { div { key: "{group}",
                    for index in 0..size { crate::pictures::Image { key: "{index}", id: "ball".to_string(), language, compact: true } }
                } }
            }
        }
        details { class: "assessment-help",
            summary { {language.text("मदद दर्ज करें (वैकल्पिक)", "Record adult help (optional)")} }
            label { {language.text("मदद का स्तर", "Adult assistance")}
                select { disabled: crate::exercise_lock::locked(), aria_label: "Adult assistance", value: format!("{:?}", evidence.read().assistance),
                    onchange: move |event| {
                        use crate::assessment::Assistance::*;
                        evidence.write().assistance = match event.value().as_str() {
                            "Independent"=>Independent, "VisualPrompt"=>VisualPrompt,
                            "VerbalPrompt"=>VerbalPrompt, "Guided"=>Guided, _=>Unreported };
                    },
                    option { value: "Unreported", "Unreported · दर्ज नहीं" }
                    option { value: "Independent", "Independent · स्वयं" }
                    option { value: "VisualPrompt", "Visual prompt · दिखाकर" }
                    option { value: "VerbalPrompt", "Verbal prompt · बोलकर" }
                    option { value: "Guided", "Guided · साथ में" }
                }
            }
        }
        crate::exercise_lock::LockControl { language }
        {content}
        if let Some(exercise_key) = rough_key {
            crate::rough_sheet::ExerciseRoughWork { exercise_key, language, scale }
        }
        } }
}


#[component]
pub fn RememberedActivity(
    data: Signal<crate::state::State>, commit: Callback<crate::state::State>, memory_key: String,
    kind: Kind, #[props(default)] picture: Option<String>, #[props(default)] math: bool, initial: Ink, scale: PaperScale,
    #[props(default)] recall: bool, #[props(default)] helper_draft: HelperDraft,
    #[props(default)] language: Language, #[props(default)] ruled_paper: Paper,
    #[props(default)] handwriting: bool, #[props(default)] revision_source: Option<(Ink,usize)>,
    on_input: EventHandler<Input>,
) -> Element {
    let rough_key = math.then(|| memory_key.clone());
    let memory = use_signal(||data.peek().activity_drafts.get(&memory_key).cloned().unwrap_or_default());
    use_context_provider(||ActivityMemory(memory));
    use_effect(move || {
        let draft=memory(); let mut next=data.peek().clone();
        if next.activity_drafts.get(&memory_key)!=Some(&draft) { next.activity_drafts.insert(memory_key.clone(),draft); commit.call(next); }
    });
    rsx! { Activity { kind,picture,rough_key,initial,scale,recall,helper_draft,language,ruled_paper,handwriting,revision_source,on_input } }
}
