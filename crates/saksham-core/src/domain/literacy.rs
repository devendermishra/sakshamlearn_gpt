use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ReadingProgress {
    pub last: Option<String>,
    pub completed: BTreeSet<String>,
}
