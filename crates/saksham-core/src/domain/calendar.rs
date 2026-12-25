use time::{Date, Duration};
pub fn month_bounds(date: Date) -> (Date, Date) {
    let first = date.replace_day(1).expect("every month has a first day");
    let last = first
        .replace_day(date.month().length(date.year()))
        .expect("valid last day of month");
    (first, last)
}

pub fn calendar_bounds(today: Date) -> (Date, Date) {
    let (first, last) = month_bounds(today);
    let first = first.min(today - Duration::DAY);
    let last = last.max(today + Duration::DAY);
    let start = first - Duration::days(first.weekday().number_days_from_monday().into());
    let end = last + Duration::days(6 - i64::from(last.weekday().number_days_from_monday()));
    (start, end)
}
