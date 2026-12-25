use crate::state::Stroke;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::LazyLock,
};
#[derive(Deserialize)]
pub struct Sheet {
    pub page: usize,
    pub row: usize,
    pub file: String,
}
pub static SHEETS: LazyLock<Vec<Sheet>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/practice/pencil.json"
    )))
    .unwrap()
});
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    pub position: usize,
    pub paused: bool,
    pub strokes: BTreeMap<usize, Vec<Stroke>>,
    pub completed: BTreeSet<usize>,
}
