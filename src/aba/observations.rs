use crate::{
    keypad::{Keys, NumericField},
    language::Language,
    state::{Pin, State},
};
use dioxus::prelude::*;
use std::path::PathBuf;
use time::{Duration, OffsetDateTime, UtcOffset};

use saksham_core::observations::{parse_date, valid_time, Event, Records};

fn now() -> String {
    let value = OffsetDateTime::now_utc().to_offset(UtcOffset::from_hms(5, 30, 0).unwrap());
    format!("{}T{:02}:{:02}", value.date(), value.hour(), value.minute())
}

#[derive(Clone)]
struct Draft {
    id: Option<String>,
    behaviour: String,
    custom_name: String,
    observed_at: String,
    duration: String,
    context: String,
    response: String,
    notes: String,
}
impl Default for Draft {
    fn default() -> Self {
        Self {
            id: None,
            behaviour: String::new(),
            custom_name: String::new(),
            observed_at: now(),
            duration: String::new(),
            context: String::new(),
            response: String::new(),
            notes: String::new(),
        }
    }
}
impl From<Event> for Draft {
    fn from(e: Event) -> Self {
        Self {
            id: Some(e.id),
            behaviour: e.behaviour,
            custom_name: e.custom_name,
            observed_at: e.observed_at,
            duration: e
                .duration_seconds
                .map(|n| n.to_string())
                .unwrap_or_default(),
            context: e.context,
            response: e.response,
            notes: e.notes,
        }
    }
}
impl Draft {
    fn event(&self, language: Language) -> Result<Event, String> {
        if !matches!(
            self.behaviour.as_str(),
            "hand-flapping" | "stimming" | "custom"
        ) || (self.behaviour == "custom" && self.custom_name.trim().is_empty())
        {
            return Err(language
                .text(
                    "व्यवहार चुनें और अन्य व्यवहार का नाम भरें।",
                    "Choose a behaviour and name any custom behaviour.",
                )
                .into());
        }
        if !valid_time(&self.observed_at) {
            return Err(language
                .text("सही तारीख और समय भरें।", "Enter a valid date and time.")
                .into());
        }
        let duration_seconds = if self.duration.trim().is_empty() {
            None
        } else {
            Some(
                self.duration
                    .trim()
                    .parse::<u32>()
                    .ok()
                    .filter(|n| *n > 0)
                    .ok_or_else(|| {
                        language
                            .text(
                                "अवधि में पूरे सेकंड भरें, शून्य से अधिक।",
                                "Duration must be a positive whole number of seconds.",
                            )
                            .to_string()
                    })?,
            )
        };
        Ok(Event {
            id: self.id.clone().unwrap_or_else(crate::content::new_id),
            behaviour: self.behaviour.clone(),
            custom_name: if self.behaviour == "custom" {
                self.custom_name.trim().into()
            } else {
                String::new()
            },
            observed_at: self.observed_at.clone(),
            duration_seconds,
            context: self.context.trim().into(),
            response: self.response.trim().into(),
            notes: self.notes.trim().into(),
        })
    }
}

fn behaviour_name(event: &Event, language: Language) -> String {
    match event.behaviour.as_str() {
        "hand-flapping" => language.text("हाथ फड़फड़ाना", "Hand flapping").into(),
        "stimming" => language.text("अन्य स्टिमिंग", "Other stimming").into(),
        _ => event.custom_name.clone(),
    }
}

#[component]
pub fn Observations(
    data: Signal<State>,
    save_pin: Callback<Pin, Result<(), String>>,
    directory: PathBuf,
    language: Language,
) -> Element {
    let mut authorized = use_signal(|| false);
    let mut input = use_signal(String::new);
    let mut error = use_signal(String::new);
    use_future(move || async move {
        let mut lock = document::eval(include_str!("observation_lock.js"));
        while lock.recv::<bool>().await.is_ok() {
            authorized.set(false);
            input.set(String::new());
            error.set(String::new());
        }
    });
    let create = data.read().pin.is_none();
    rsx! {
        section { "data-observation-gate": "true",
            h2 { {language.text("व्यवहार अवलोकन", "Behaviour observations")} }
            if !authorized() {
                form { onsubmit: move |e| {
                    e.prevent_default();
                    let value = input();
                    if !(4..=8).contains(&value.len()) || !value.bytes().all(|b|b.is_ascii_digit()) {
                        error.set(language.text("4 से 8 अंकों का PIN भरें।", "Use 4 to 8 digits.").into()); return;
                    }
                    let pin = data.peek().pin.clone();
                    let result = match pin {
                        Some(pin) if pin.matches(&value) => Ok(()),
                        Some(_) => Err(language.text("गलत PIN।", "Incorrect PIN.").into()),
                        None => save_pin.call(Pin::new(&value)),
                    };
                    input.set(String::new());
                    match result { Ok(()) => { authorized.set(true); error.set(String::new()); }, Err(e) => error.set(e) }
                },
                    NumericField { label: if create { language.text("अभिभावक PIN बनाएँ", "Set a parent PIN") } else { language.text("अभिभावक PIN भरें", "Enter your parent PIN") }, value: input(), language, limit: 8, keys: Keys::Pin, on_change: move |s| input.set(s) }
                    button { r#type: "submit", {language.text("खोलें", "Unlock")} }
                }
                if !error().is_empty() { p { role: "alert", "{error}" } }
            } else {
                div { "data-observation-private": "true",
                    button { onclick: move |_| { authorized.set(false); input.set(String::new()); }, {language.text("लॉक करें", "Lock observations")} }
                    EventLog { directory, language }
                }
            }
        }
    }
}

#[component]
fn EventLog(directory: PathBuf, language: Language) -> Element {
    let path = directory.join("aba-observations.json");
    let (mut records, loaded) = crate::persistence::use_loaded(|| {
        crate::infrastructure::storage::load_local::<Records>(&path).map_err(|e| e.to_string())
    });
    let mut draft = use_signal(Draft::default);
    let mut error = use_signal(String::new);
    let mut status = use_signal(String::new);
    let mut deleting = use_signal(|| None::<String>);
    let mut filter = use_signal(String::new);
    let mut date_filter = use_signal(String::new);
    let save = use_callback(move |next: Records| -> bool {
        match crate::infrastructure::storage::save_local(&path, &next) {
            Ok(()) => {
                records.set(next);
                error.set(String::new());
                true
            }
            Err(_) => {
                error.set(
                    language
                        .text(
                            "अवलोकन नहीं सहेजा गया। फिर कोशिश करें।",
                            "Observations could not be saved. Please try again.",
                        )
                        .into(),
                );
                false
            }
        }
    });
    if loaded.is_err() {
        return rsx! { p { role: "alert", {language.text("सहेजे अवलोकन नहीं खुले। लॉक करके दोबारा खोलें।", "Saved observations could not be opened. Lock and unlock to retry.")} } };
    }
    let selected_date =
        parse_date(&date_filter()).unwrap_or_else(crate::infrastructure::clock::india_date);
    let counts = records.read().counts(selected_date, &filter());
    let mut history: Vec<_> = records
        .read()
        .events
        .iter()
        .filter(|e| {
            (filter().is_empty() || e.behaviour == filter())
                && (date_filter().is_empty() || e.observed_at.starts_with(&date_filter()))
        })
        .cloned()
        .collect();
    history.sort_by(|a, b| {
        b.observed_at
            .cmp(&a.observed_at)
            .then_with(|| a.id.cmp(&b.id))
    });
    rsx! {
        section { class: "observation-log",
            p { {language.text("हर प्रविष्टि एक घटना है। समय भारतीय समय (IST) में है।", "Each entry records one occurrence. All times use India time (IST).")} }
            form { class: "observation-form", onsubmit: move |e| {
                e.prevent_default(); status.set(String::new());
                let event = draft.peek().event(language);
                match event {
                    Ok(event) => {
                        let mut next = records.peek().clone(); next.upsert(event);
                        if save.call(next) { draft.set(Draft::default()); status.set(language.text("अवलोकन सहेजा गया।", "Observation saved.").into()); }
                    },
                    Err(e) => error.set(e),
                }
            },
                h3 { if draft.read().id.is_some() { {language.text("घटना बदलें", "Edit event")} } else { {language.text("घटना दर्ज करें", "Record an event")} } }
                label { {language.text("व्यवहार", "Behaviour")}
                    select { aria_label: language.text("व्यवहार", "Behaviour"), required: true, value: "{draft.read().behaviour}", onchange: move |e| draft.write().behaviour = e.value(),
                        option { value: "", {language.text("व्यवहार चुनें", "Choose behaviour")} }
                        option { value: "hand-flapping", {language.text("हाथ फड़फड़ाना", "Hand flapping")} }
                        option { value: "stimming", {language.text("अन्य स्टिमिंग", "Other stimming")} }
                        option { value: "custom", {language.text("अन्य व्यवहार", "Custom behaviour")} }
                    }
                }
                if draft.read().behaviour == "custom" {
                    label { {language.text("व्यवहार का नाम", "Behaviour name")}
                        input { required: true, value: "{draft.read().custom_name}", oninput: move |e| draft.write().custom_name = e.value() }
                    }
                }
                label { {language.text("तारीख और समय (IST)", "Date and time (IST)")}
                    input { r#type: "datetime-local", required: true, value: "{draft.read().observed_at}", oninput: move |e| draft.write().observed_at = e.value() }
                }
                label { {language.text("अवधि (सेकंड, वैकल्पिक)", "Duration (seconds, optional)")}
                    input { r#type: "number", min: "1", step: "1", value: "{draft.read().duration}", oninput: move |e| draft.write().duration = e.value() }
                }
                label { {language.text("परिस्थिति", "Context")}
                    textarea { value: "{draft.read().context}", oninput: move |e| draft.write().context = e.value() }
                }
                label { {language.text("बड़े की प्रतिक्रिया", "Adult response")}
                    textarea { value: "{draft.read().response}", oninput: move |e| draft.write().response = e.value() }
                }
                label { {language.text("नोट्स", "Notes")}
                    textarea { value: "{draft.read().notes}", oninput: move |e| draft.write().notes = e.value() }
                }
                div { class: "actions",
                    button { r#type: "submit", class: "primary", {language.text("घटना सहेजें", "Save event")} }
                    button { r#type: "button", onclick: move |_| { draft.set(Draft::default()); error.set(String::new()); }, {language.text("रद्द करें", "Cancel edit")} }
                }
            }
            if !error().is_empty() { p { role: "alert", "{error}" } }
            p { role: "status", "{status}" }
            h3 { {language.text("दर्ज घटनाओं की संख्या", "Recorded occurrences")} }
            div { class: "actions",
                label { {language.text("व्यवहार फ़िल्टर", "Behaviour filter")}
                    select { aria_label: language.text("व्यवहार फ़िल्टर", "Behaviour filter"), value: "{filter}", onchange: move |e| filter.set(e.value()),
                        option { value: "", {language.text("सभी व्यवहार", "All behaviours")} }
                        option { value: "hand-flapping", {language.text("हाथ फड़फड़ाना", "Hand flapping")} }
                        option { value: "stimming", {language.text("अन्य स्टिमिंग", "Other stimming")} }
                        option { value: "custom", {language.text("अन्य व्यवहार", "Custom behaviour")} }
                    }
                }
                label { {language.text("तारीख फ़िल्टर", "Date filter")}
                    input { r#type: "date", value: "{date_filter}", oninput: move |e| date_filter.set(e.value()) }
                }
                button { onclick: move |_| { date_filter.set(String::new()); filter.set(String::new()); }, {language.text("फ़िल्टर हटाएँ", "Clear filters")} }
            }
            p { {format!("{} · {selected_date}: {}", language.text("दिन", "Day"), counts.0)} }
            p { {format!("{} · {} – {selected_date}: {}", language.text("सात दिन", "Seven days"), selected_date - Duration::days(6), counts.1)} }
            p { {language.text("ये दर्ज घटनाएँ हैं, प्रति घंटे की दर नहीं। तारीख खाली होने पर गिनती आज तक की है और इतिहास सभी दिनों का है।", "These are recorded occurrences, not an hourly rate. With no date filter, counts use today and history includes all dates.")} }
            h3 { {language.text("घटनाओं का इतिहास", "Event history")} }
            if history.is_empty() { p { {language.text("कोई घटना दर्ज नहीं है।", "No recorded events.")} } }
            for event in history {
                article { class: "aba-panel", key: "{event.id}",
                    h4 { "{behaviour_name(&event, language)}" }
                    p { {format!("{} IST", event.observed_at.replace('T', " "))} }
                    if let Some(seconds) = event.duration_seconds { p { {format!("{}: {seconds}", language.text("अवधि (सेकंड)", "Duration (seconds)"))} } }
                    p { class: "reading-text", {format!("{}: {}", language.text("परिस्थिति", "Context"), event.context)} }
                    p { class: "reading-text", {format!("{}: {}", language.text("बड़े की प्रतिक्रिया", "Adult response"), event.response)} }
                    p { class: "reading-text", {format!("{}: {}", language.text("नोट्स", "Notes"), event.notes)} }
                    div { class: "actions",
                        button { onclick: { let event = event.clone(); move |_| { draft.set(Draft::from(event.clone())); error.set(String::new()); status.set(String::new()); } }, {language.text("बदलें", "Edit event")} }
                        button { onclick: { let id = event.id.clone(); move |_| deleting.set(Some(id.clone())) }, {language.text("मिटाएँ", "Delete event")} }
                    }
                    if deleting() == Some(event.id.clone()) {
                        p { {language.text("इस घटना को मिटाएँ?", "Delete this event?")} }
                        button { onclick: { let id = event.id.clone(); move |_| {
                            let mut next = records.peek().clone(); next.remove(&id);
                            if save.call(next) { deleting.set(None); if draft.peek().id.as_ref() == Some(&id) { draft.set(Draft::default()); } }
                        } }, {language.text("मिटाना पक्का करें", "Confirm delete")} }
                        button { onclick: move |_| deleting.set(None), {language.text("रखें", "Keep event")} }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn event(at: &str) -> Event {
        Draft {
            behaviour: "hand-flapping".into(),
            observed_at: at.into(),
            ..Draft::default()
        }
        .event(Language::English)
        .unwrap()
    }
    #[test]
    fn crud_counts_and_recovery() {
        let mut records = Records::default();
        let first = event("2026-12-13T09:30");
        let id = first.id.clone();
        records.upsert(first.clone());
        records.upsert(event("2026-12-07T10:00"));
        records.upsert(event("2026-12-06T10:00"));
        assert_eq!(
            records.counts(parse_date("2026-12-13").unwrap(), ""),
            (1, 2)
        );
        let mut edited = first;
        edited.duration_seconds = Some(12);
        records.upsert(edited);
        assert_eq!(records.events.len(), 3);
        assert_eq!(
            records
                .events
                .iter()
                .find(|e| e.id == id)
                .unwrap()
                .duration_seconds,
            Some(12)
        );
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("aba-observations.json");
        crate::infrastructure::storage::save_local(&path, &records).unwrap();
        let mut reopened: Records = crate::infrastructure::storage::load_local(&path).unwrap();
        reopened.remove(&id);
        crate::infrastructure::storage::save_local(&path, &reopened).unwrap();
        assert_eq!(
            crate::infrastructure::storage::load_local::<Records>(&path)
                .unwrap()
                .events
                .len(),
            2
        );
        assert!(serde_json::from_str::<Records>("{}")
            .unwrap()
            .events
            .is_empty());
        std::fs::write(&path, "broken").unwrap();
        assert!(crate::infrastructure::storage::load_local::<Records>(&path).is_err());
        assert_eq!(std::fs::read_to_string(path).unwrap(), "broken");
    }
    #[test]
    fn invalid_entries_are_rejected() {
        for text in [
            "",
            "2026-02-30T12:00",
            "2026-12-13T24:00",
            "2026-12-13T12:61",
        ] {
            assert!(!valid_time(text));
        }
        let mut draft = Draft {
            behaviour: "custom".into(),
            ..Draft::default()
        };
        assert!(draft.event(Language::Hindi).is_err());
        draft.custom_name = "Rocking".into();
        draft.duration = "-1".into();
        assert!(draft.event(Language::English).is_err());
        draft.duration = "0".into();
        assert!(draft.event(Language::English).is_err());
        draft.duration = "2".into();
        assert!(draft.event(Language::English).is_ok());
    }
}
