use crate::{
    content::{ArithmeticHelp, Operation},
    state::Ink,
};

pub fn parse_numbers(text: &str) -> Option<Vec<u8>> {
    let normalize = |ch| match ch {
        '०'..='९' => char::from_u32('0' as u32 + ch as u32 - '०' as u32).unwrap(),
        _ => ch,
    };
    let numbers = text
        .split(|ch: char| ch.is_whitespace() || ch == ',')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let digits: String = part.chars().map(normalize).collect();
            if digits.bytes().all(|byte| byte.is_ascii_digit()) {
                digits.parse().ok()
            } else {
                None
            }
        })
        .collect::<Option<Vec<_>>>()?;
    (!numbers.is_empty()).then_some(numbers)
}
pub fn count_tallies(ink: &Ink) -> (usize, bool) {
    let mut count = 0;
    let mut invalid = false;
    for cell in ink.iter().filter(|cell| !cell.is_empty()) {
        let [stroke] = cell.as_slice() else {
            invalid = true;
            continue;
        };
        let (Some(first), Some(last)) = (stroke.first(), stroke.last()) else {
            invalid = true;
            continue;
        };
        let height = (last[1] - first[1]).abs();
        let width = stroke
            .iter()
            .map(|point| (point[0] - first[0]).abs())
            .fold(0.0, f32::max);
        let travel: f32 = stroke
            .windows(2)
            .map(|points| (points[1][1] - points[0][1]).abs())
            .sum();
        if height >= 0.25 && height >= 1.5 * width && travel <= 1.6 * height {
            count += 1;
        } else {
            invalid = true;
        }
    }
    (count, invalid)
}

#[derive(Debug, PartialEq, Eq)]
pub struct Places {
    pub left_tens: u8,
    pub left_ones: u8,
    pub right_tens: u8,
    pub right_ones: u8,
    pub borrow: bool,
    pub carry: u8,
    pub tens: u8,
    pub ones: u8,
}

pub fn places(help: ArithmeticHelp) -> Places {
    let (left_tens, left_ones) = (help.left / 10, help.left % 10);
    let (right_tens, right_ones) = (help.right / 10, help.right % 10);
    let borrow = help.operation == Operation::Subtract && left_ones < right_ones;
    let left_tens = left_tens - u8::from(borrow);
    let left_ones = left_ones + 10 * u8::from(borrow);
    let carry = if help.operation == Operation::Add {
        (left_ones + right_ones) / 10
    } else {
        0
    };
    let (tens, ones) = match help.operation {
        Operation::Add => (
            left_tens + right_tens + carry,
            (left_ones + right_ones) % 10,
        ),
        Operation::Subtract => (left_tens - right_tens, left_ones - right_ones),
    };
    Places {
        left_tens,
        left_ones,
        right_tens,
        right_ones,
        borrow,
        carry,
        tens,
        ones,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_single_answers_and_ordered_lists_in_both_scripts() {
        assert_eq!(parse_numbers(" ३७ "), Some(vec![37]));
        assert_eq!(parse_numbers("०, 39 १००"), Some(vec![0, 39, 100]));
        for input in ["", "1 + 2", "37.0", "256", "-2", "one"] {
            assert_eq!(parse_numbers(input), None, "{input}");
        }
    }

    #[test]
    fn counts_upright_marks_and_rejects_dots_and_multiple_marks_in_a_cell() {
        let line = vec![[0.4, 0.15], [0.43, 0.8]];
        assert_eq!(
            count_tallies(&vec![vec![line.clone()], vec![line.clone()]]),
            (2, false)
        );
        assert_eq!(
            count_tallies(&vec![vec![line.clone()], vec![vec![[0.5, 0.5]]]]),
            (1, true)
        );
        assert_eq!(count_tallies(&vec![vec![line.clone(), line]]), (0, true));
    }

    #[test]
    fn place_value_helper_carries_and_borrows_at_the_tens_boundary() {
        let add = places(ArithmeticHelp {
            left: 27,
            right: 38,
            operation: Operation::Add,
            place_value: true,
        });
        assert_eq!((add.carry, add.tens, add.ones), (1, 6, 5));
        let subtract = places(ArithmeticHelp {
            left: 60,
            right: 23,
            operation: Operation::Subtract,
            place_value: true,
        });
        assert!(subtract.borrow);
        assert_eq!(
            (
                subtract.left_tens,
                subtract.left_ones,
                subtract.tens,
                subtract.ones
            ),
            (5, 10, 3, 7)
        );
        let ordinary = places(ArithmeticHelp {
            left: 56,
            right: 23,
            operation: Operation::Subtract,
            place_value: true,
        });
        assert!(!ordinary.borrow);
        assert_eq!((ordinary.tens, ordinary.ones), (3, 3));
    }
}
