use crate::{
    content::{self, Kind},
    language::Language,
};
#[derive(Clone, Copy, PartialEq)]
pub enum Set {
    HindiLetters,
    Barakhadi(usize),
    Capitals,
    SmallLetters,
    Words,
    Sentences,
    Numbers,
    Addition,
    Table(u8),
}

impl Set {
    pub fn title(self, language: Language) -> String {
        match self {
            Self::HindiLetters => language.text("एक अक्षर", "Single Hindi letter").into(),
            Self::Barakhadi(_) => language.text("एक बारहखड़ी", "Single barahkhadi").into(),
            Self::Capitals => language.text("बड़े अक्षर A–Z", "Capital letters A–Z").into(),
            Self::SmallLetters => language.text("छोटे अक्षर a–z", "Small letters a–z").into(),
            Self::Words => language.text("रोज़ के शब्द", "Common words").into(),
            Self::Sentences => language.text("छोटे वाक्य", "Short sentences").into(),
            Self::Numbers => language.text("संख्याएँ", "Numbers").into(),
            Self::Addition => language.text("जोड़", "Addition").into(),
            Self::Table(table) => match language {
                Language::Hindi => format!("{table} का पहाड़ा"),
                Language::English => format!("{table} times table"),
            },
        }
    }
}

pub struct Model {
    pub id: String,
    pub text: String,
}

pub fn hindi_consonants() -> Vec<String> {
    content::BUNDLED
        .iter()
        .filter(|s| s.id == "hi")
        .flat_map(|s| &s.topics)
        .filter(|t| t.grade == 1 && t.group.id == "barakhadi")
        .map(|t| t.title.clone())
        .collect()
}

pub fn hindi_letters() -> Vec<String> {
    let mut letters: Vec<String> = content::BUNDLED
        .iter()
        .filter(|s| s.id == "hi")
        .flat_map(|s| &s.topics)
        .filter(|t| t.grade == 1 && t.id.starts_with("vowels-"))
        .flat_map(|t| &t.exercises)
        .filter_map(|e| match &e.kind {
            Kind::Trace { model, .. } => Some(model.clone()),
            _ => None,
        })
        .collect();
    letters.extend(hindi_consonants());
    letters
}

pub fn models(subject: &str, grade: u8, set: Set) -> Vec<Model> {
    match set {
        Set::HindiLetters => hindi_letters()
            .into_iter()
            .map(|text| Model {
                id: format!("letter-{text}"),
                text,
            })
            .collect(),
        Set::Capitals | Set::SmallLetters => {
            let letters = if set == Set::Capitals {
                b'A'..=b'Z'
            } else {
                b'a'..=b'z'
            };
            letters
                .map(|ch| Model {
                    id: format!("letter-{}", ch as char),
                    text: (ch as char).to_string(),
                })
                .collect()
        }
        Set::Barakhadi(index) => hindi_consonants()
            .get(index)
            .map(|letter| {
                ["", "ा", "ि", "ी", "ु", "ू", "े", "ै", "ो", "ौ", "ं", "ः"]
                    .iter()
                    .enumerate()
                    .map(|(form, matra)| Model {
                        id: format!("barakhadi-{letter}-{form}"),
                        text: format!("{letter}{matra}"),
                    })
                    .collect()
            })
            .unwrap_or_default(),
        Set::Words => {
            let mut seen = BTreeSet::new();
            content::BUNDLED
                .iter()
                .filter(|item| item.id == subject)
                .flat_map(|item| &item.topics)
                .filter(|topic| topic.grade == grade && topic.group.id == "everyday-words")
                .flat_map(|topic| {
                    topic.exercises.iter().filter_map(|exercise| {
                        if let Kind::Trace { model, .. } = &exercise.kind {
                            Some(Model {
                                id: format!("{}-{}", topic.id, exercise.id),
                                text: model.clone(),
                            })
                        } else {
                            None
                        }
                    })
                })
                .filter(|model| seen.insert(model.text.clone()))
                .collect()
        }
        Set::Sentences => {
            let sentences: &[&str] = match (subject, grade) {
                ("hi", 1) => &[
                    "यह मेरा घर है।",
                    "माँ रोटी बनाती हैं।",
                    "यह लाल सेब है।",
                    "मैं पानी पीता हूँ।",
                    "मेरे पास किताब है।",
                    "मैं स्कूल जाता हूँ।",
                ],
                ("hi", _) => &[
                    "मैं अपने दोस्त के साथ खेलती हूँ।",
                    "नीमा ने एक कहानी पढ़ी।",
                    "हमने पेड़ को पानी दिया।",
                    "मेरा बस्ता मेज़ के पास है।",
                    "पहले पढ़ो, फिर लिखो।",
                    "आज आकाश में बादल हैं।",
                ],
                ("en", 1) => &[
                    "This is my bag.",
                    "I drink water.",
                    "I see a red ball.",
                    "We play at home.",
                    "This is my book.",
                    "I like apples.",
                ],
                _ => &[
                    "My book is on the table.",
                    "I play with my friend.",
                    "Please give me a pencil.",
                    "We water the plants.",
                    "First read, then write.",
                    "The sky is full of clouds.",
                ],
            };
            sentences
                .iter()
                .enumerate()
                .map(|(index, text)| Model {
                    id: format!("sentence-{index:02}"),
                    text: (*text).into(),
                })
                .collect()
        }
        Set::Numbers => (0..=if grade == 1 { 20 } else { 100 })
            .map(|value| Model {
                id: format!("number-{value}"),
                text: value.to_string(),
            })
            .collect(),
        Set::Addition => {
            let pairs: &[(u16, u16)] = if grade == 1 {
                &[
                    (1, 2),
                    (2, 3),
                    (3, 4),
                    (4, 4),
                    (5, 4),
                    (6, 4),
                    (8, 4),
                    (5, 9),
                    (9, 7),
                    (10, 10),
                ]
            } else {
                &[
                    (12, 5),
                    (17, 8),
                    (23, 14),
                    (28, 7),
                    (36, 18),
                    (47, 16),
                    (59, 12),
                    (65, 24),
                    (48, 37),
                    (56, 44),
                ]
            };
            pairs
                .iter()
                .map(|&(left, right)| Model {
                    id: format!("add-{left}-{right}"),
                    text: format!("{left}+{right}={}", left + right),
                })
                .collect()
        }
        Set::Table(table) => (1u8..=10)
            .map(|right| Model {
                id: format!("table-{table}-{right}"),
                text: format!("{table}×{right}={}", u16::from(table) * u16::from(right)),
            })
            .collect(),
    }
}

use std::collections::BTreeSet;
