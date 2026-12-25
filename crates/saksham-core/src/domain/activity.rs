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

// Stored inside the existing exercise draft, independently of ink and rough work.
#[derive(Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TableEntry {
    pub size: u8,
    pub index: usize,
    pub answers: [String; 10],
    pub correct: [bool; 10],
    pub wrong: bool,
    pub missed: bool,
}

impl TableEntry {
    pub fn restored(mut self, size: u8) -> Self {
        if self.size != size {
            return Self {
                size,
                ..Self::default()
            };
        }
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
pub fn table_choices(size: u8, index: usize) -> Vec<u8> {
    use rand::{seq::SliceRandom, SeedableRng};
    let expected = i16::from(size) * (index as i16 + 1);
    let mut choices = vec![expected as u8];
    for offset in [
        i16::from(size),
        -i16::from(size),
        1,
        -1,
        2,
        -2,
        3,
        -3,
        4,
        -4,
    ] {
        let candidate = expected + offset;
        if (0..=255).contains(&candidate) && !choices.contains(&(candidate as u8)) {
            choices.push(candidate as u8);
            if choices.len() == 5 {
                break;
            }
        }
    }
    let mut rng = rand::rngs::StdRng::seed_from_u64(u64::from(size) * 31 + index as u64);
    choices.shuffle(&mut rng);
    choices
}
