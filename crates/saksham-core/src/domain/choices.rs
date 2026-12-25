//! Display four choices without changing saved question or selection indices.
use crate::content::Question;
use serde::Deserialize;
use std::{collections::BTreeMap, sync::LazyLock};

#[derive(Deserialize)]
struct Distractors {
    prompt: String,
    options: Vec<String>,
    extras: Vec<String>,
}

fn key(prompt: &str, options: &[String]) -> String {
    format!("{prompt}\u{1f}{}", options.join("\u{1f}"))
}

static EDITED: LazyLock<BTreeMap<String, Vec<String>>> = LazyLock::new(|| {
    let rows: Vec<Distractors> =
        serde_json::from_str(include_str!("content/choice_distractors.json"))
            .expect("bundled distractors are valid");
    rows.into_iter()
        .map(|r| (key(&r.prompt, &r.options), r.extras))
        .collect()
});

pub fn binary(options: &[String]) -> bool {
    if options.len() != 2 {
        return false;
    }
    let a = options[0].trim().to_lowercase();
    let b = options[1].trim().to_lowercase();
    [
        ("yes", "no"),
        ("true", "false"),
        ("हाँ", "नहीं"),
        ("सही", "गलत"),
    ]
    .iter()
    .any(|(x, y)| (a == *x && b == *y) || (a == *y && b == *x))
}

/// Existing choices retain their source index, including old five/six-choice
/// worksheets. Always include the correct answer and any restored selection.
pub fn four(question: &Question, selected: Option<usize>) -> Vec<(usize, String)> {
    if binary(&question.options) {
        return question.options.iter().cloned().enumerate().collect();
    }
    let mut options = question.options.clone();
    if options.len() < 4 {
        let candidates = EDITED
            .get(&key(&question.prompt, &options))
            .cloned()
            .unwrap_or_else(|| generated(question));
        for option in candidates {
            if options.len() == 4 {
                break;
            }
            if !option.trim().is_empty() && !options.iter().any(|old| old.trim() == option.trim()) {
                options.push(option);
            }
        }
    }
    // Older parent-authored questions can have arbitrary text. The original
    // single correct answer means neither combined alternative is correct.
    let hindi = question
        .prompt
        .chars()
        .any(|c| ('\u{0900}'..='\u{097f}').contains(&c));
    for extra in if hindi {
        ["ऊपर के सभी विकल्प", "ऊपर के विकल्पों में से कोई नहीं"]
    } else {
        [
            "All of the original choices",
            "None of the original choices",
        ]
    } {
        if options.len() < 4 && !options.iter().any(|v| v == extra) {
            options.push(extra.into());
        }
    }
    let mut indices: Vec<usize> = (0..options.len().min(4)).collect();
    for index in [Some(question.answer), selected].into_iter().flatten() {
        if index < options.len() && !indices.contains(&index) {
            let replace = indices
                .iter()
                .rposition(|&i| i != question.answer && Some(i) != selected)
                .unwrap_or(indices.len() - 1);
            indices[replace] = index;
        }
    }
    indices.sort_unstable();
    indices
        .into_iter()
        .map(|i| (i, options[i].clone()))
        .collect()
}

fn generated(q: &Question) -> Vec<String> {
    let Some(correct) = q.options.get(q.answer) else {
        return vec![];
    };
    if q.options.iter().all(|o| o.parse::<u32>().is_ok()) {
        let n = correct.parse::<u32>().unwrap();
        return (1..=8)
            .flat_map(|d| [n.checked_add(d), n.checked_sub(d)])
            .flatten()
            .map(|v| v.to_string())
            .collect();
    }
    if q.options
        .iter()
        .all(|s| s.len() == 1 && s.chars().all(|c| c.is_ascii_alphabetic()))
    {
        let special = ["taller", "tall", "closed", "round", "tail", "below", "dot"]
            .iter()
            .any(|s| q.prompt.to_lowercase().contains(s));
        let letters = if special {
            "acefklmnorstuvwxz"
        } else if correct.chars().next().unwrap().is_ascii_uppercase() {
            "ABCDEFGHIJKLMNOPQRSTUVWXYZ"
        } else {
            "abcdefghijklmnopqrstuvwxyz"
        };
        return letters.chars().map(|c| c.to_string()).collect();
    }
    let matras = "ािीुूृेैोौंः";
    let roots: Vec<_> = q
        .options
        .iter()
        .map(|s| s.trim_end_matches(|c| matras.contains(c)))
        .collect();
    if !roots.is_empty()
        && !roots[0].is_empty()
        && roots.iter().all(|r| *r == roots[0])
        && correct
            .chars()
            .all(|c| ('\u{0900}'..='\u{097f}').contains(&c))
    {
        if roots[0].chars().count() == 1 && "अआइईउऊऋएऐओऔ".contains(roots[0]) {
            return [
                "अ", "आ", "इ", "ई", "उ", "ऊ", "ऋ", "ए", "ऐ", "ओ", "औ", "अं", "अः",
            ]
            .into_iter()
            .map(str::to_string)
            .collect();
        }
        return std::iter::once(roots[0].to_string())
            .chain(matras.chars().map(|m| format!("{}{m}", roots[0])))
            .collect();
    }
    if q.options.iter().all(|s| {
        s.chars().count() == 1 && s.chars().all(|c| ('\u{0900}'..='\u{097f}').contains(&c))
    }) {
        return "अआइईउऊऋएऐओऔकमगनपल".chars().map(|c| c.to_string()).collect();
    }
    vec![]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn four_choices_keep_source_indices_and_saved_selections() {
        let q = Question {
            prompt: "Choose a number".into(),
            options: (0..6).map(|i| i.to_string()).collect(),
            answer: 5,
        };
        let choices = four(&q, Some(4));
        assert_eq!(choices.len(), 4);
        assert!(choices.iter().any(|(i, _)| *i == 5));
        assert!(choices.iter().any(|(i, _)| *i == 4));
        let q = Question::pair("9 + 1 = __", "10", "11", 0);
        let choices = four(&q, None);
        assert_eq!(choices.len(), 4);
        assert_eq!(choices[0], (0, "10".into()));
        assert_eq!(
            choices
                .iter()
                .map(|(_, s)| s)
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            4
        );
        assert_eq!(
            four(
                &Question::pair("A circle has corners.", "True", "False", 1),
                None
            )
            .len(),
            2
        );
        let vowels = four(&Question::pair("अनुस्वार चुनो।", "अं", "अः", 0), None);
        assert_eq!(vowels[2].1, "अ");
        assert_eq!(vowels[3].1, "आ");
    }

    #[test]
    fn bundled_lessons_and_worksheets_show_distinct_choices_with_the_correct_source_answer() {
        fn check(q: &Question) {
            let choices = four(q, None);
            assert_eq!(
                choices.len(),
                if binary(&q.options) { 2 } else { 4 },
                "{}",
                q.prompt
            );
            assert!(
                choices
                    .iter()
                    .any(|(i, s)| *i == q.answer && *s == q.options[q.answer]),
                "{}",
                q.prompt
            );
            assert_eq!(
                choices
                    .iter()
                    .map(|(_, s)| s.trim())
                    .collect::<std::collections::BTreeSet<_>>()
                    .len(),
                choices.len(),
                "{}",
                q.prompt
            );
            if !binary(&q.options) {
                assert!(
                    !choices
                        .iter()
                        .any(|(_, s)| s == "All of the original choices"
                            || s == "None of the original choices"
                            || s == "ऊपर के सभी विकल्प"
                            || s == "ऊपर के विकल्पों में से कोई नहीं"),
                    "Missing reviewed distractors: {} {:?}",
                    q.prompt,
                    q.options
                );
            }
        }
        for s in crate::content::BUNDLED.iter() {
            for original in &s.topics {
                for t in [original, crate::content::english_math_topic(original)]
                    .into_iter()
                    .take(if s.id == "math" { 2 } else { 1 })
                {
                    for q in &t.recall {
                        check(q);
                    }
                    for e in &t.exercises {
                        match &e.kind {
                            crate::content::Kind::Choice(q)
                            | crate::content::Kind::Picture(_, q)
                            | crate::content::Kind::Read(_, q)
                            | crate::content::Kind::Listen(_, q)
                            | crate::content::Kind::Answer(_, q)
                            | crate::content::Kind::Count { question: q, .. } => check(q),
                            _ => {}
                        }
                    }
                }
            }
        }
        for s in crate::worksheets::SHEETS.iter() {
            for t in &s.tasks {
                if let crate::worksheets::Action::Choice { options, correct } = &t.action {
                    check(&Question {
                        prompt: t.prompt.clone(),
                        options: options.clone(),
                        answer: *correct,
                    });
                }
            }
        }
    }
}
