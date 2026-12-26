//! Physical paper geometry and compatible saved-ink conversion.
use crate::state::Ink;

pub const CALIBRATION_MM: f64 = 80.0;
pub const CSS_PIXELS_PER_MM: f64 = 96.0 / 25.4;
pub const DIGIT_CELL_MM: f64 = 11.0;
pub const WORK_GRID_COLUMNS: usize = 10;
pub const HINDI_BAND_MM: f64 = 8.0;
// Four rules at 4 mm intervals. Existing 2 mm margins plus 1.6 mm extra
// separate the last rule of one row from the first of the next by 5.6 mm.
pub const ENGLISH_ROW_MM: f64 = 16.0;
pub const ENGLISH_NOTEBOOK_GAP_MM: f64 = 1.6;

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

// Older alphabet cards stored three cells per row. Merge them into the new
// full-width rows in calibrated coordinates, without changing stroke height.
pub fn alphabet_rows(initial: Ink) -> Ink {
    if initial.len() != 6 {
        return initial;
    }
    let mut rows: Ink = vec![Vec::new(); 2];
    for (index, cell) in initial.into_iter().enumerate() {
        for mut stroke in cell {
            for point in &mut stroke {
                point[0] = ((index % 3) as f32 + point[0]) * 40.0 / 145.0;
            }
            rows[index / 3].push(stroke);
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_alphabet_cells_merge_without_moving_saved_handwriting() {
        let mut old: Ink = vec![Vec::new(); 6];
        old[1] = vec![vec![[0.25, 0.5], [0.75, 0.6]]];
        old[5] = vec![vec![[0.5, 0.7]]];
        let rows = alphabet_rows(old);
        assert_eq!(rows.len(), 2);
        assert!((rows[0][0][0][0] * 145.0 - 50.0).abs() < 0.001);
        assert!((rows[1][0][0][0] * 145.0 - 100.0).abs() < 0.001);
        assert_eq!(rows[0][0][0][1], 0.5);
        assert_eq!(alphabet_rows(rows.clone()), rows);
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
