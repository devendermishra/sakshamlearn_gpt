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
