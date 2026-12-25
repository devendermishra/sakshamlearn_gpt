use crate::state::Ink;
pub fn continuous_rough_ink(initial: Ink) -> Ink {
    if initial.len() <= 1 {
        return initial;
    }
    let mut sheet = Vec::new();
    for (index, cell) in initial.into_iter().enumerate() {
        for mut stroke in cell {
            for point in &mut stroke {
                point[0] = ((index % 10) as f32 + point[0]) / 10.0;
                point[1] = ((index / 10) as f32 + point[1]) / 6.0;
            }
            sheet.push(stroke);
        }
    }
    vec![sheet]
}
