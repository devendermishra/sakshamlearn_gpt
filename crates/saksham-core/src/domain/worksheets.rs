use crate::{math_help::parse_numbers, state::Ink};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::LazyLock};
#[derive(Deserialize)]
pub struct Sheet {
    pub id: String,
    pub subject: String,
    pub grade: u8,
    pub pack: String,
    pub title: String,
    #[serde(default)]
    pub adult: String,
    pub tasks: Vec<Task>,
}

#[derive(Deserialize)]
pub struct Task {
    pub prompt: String,
    #[serde(default)]
    pub picture: Option<String>,
    #[serde(default)]
    pub context: String,
    #[serde(default)]
    pub hint: String,
    #[serde(default)]
    pub key: String,
    #[serde(flatten)]
    pub action: Action,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    Choice {
        options: Vec<String>,
        correct: usize,
    },
    Order {
        options: Vec<String>,
        order: Vec<usize>,
    },
    Number {
        answer: String,
    },
    Trace {
        model: String,
    },
    Write,
    Draw,
    Adult,
}

pub static SHEETS: LazyLock<Vec<Sheet>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("content/worksheets.json"))
        .expect("bundled worksheets are valid")
});

#[derive(Clone, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct Progress {
    pub position: usize,
    pub drafts: BTreeMap<usize, Draft>,
}

#[derive(Clone, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct Draft {
    pub ink: Ink,
    pub taps: Vec<usize>,
    pub input: String,
    pub checked: bool,
}

// None means no scored response has been checked yet.
pub fn needs_correction(action: &Action, draft: &Draft) -> Option<bool> {
    match action {
        Action::Choice { correct, .. } => draft.taps.last().map(|selected| selected != correct),
        Action::Number { answer } if draft.checked => Some(!same_number(&draft.input, answer)),
        Action::Order { order, .. } if draft.checked || draft.taps.len() == order.len() => {
            Some(draft.checked)
        }
        _ => None,
    }
}

pub fn same_number(input: &str, answer: &str) -> bool {
    parse_numbers(input).is_some_and(|value| Some(value) == parse_numbers(answer))
}
