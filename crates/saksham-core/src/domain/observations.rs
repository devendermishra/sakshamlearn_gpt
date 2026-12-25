use serde::{Deserialize, Serialize};
use time::{Date, Duration, Month, Time};
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Records {
    pub events: Vec<Event>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Event {
    pub id: String,
    pub behaviour: String,
    pub custom_name: String,
    // India local time, to minute precision, independent of device timezone.
    pub observed_at: String,
    pub duration_seconds: Option<u32>,
    pub context: String,
    pub response: String,
    pub notes: String,
}

pub fn parse_date(text: &str) -> Option<Date> {
    if text.len() != 10 {
        return None;
    }
    let parts: Vec<_> = text.split('-').collect();
    if parts.len() != 3 {
        return None;
    }
    Date::from_calendar_date(
        parts[0].parse().ok()?,
        Month::try_from(parts[1].parse::<u8>().ok()?).ok()?,
        parts[2].parse().ok()?,
    )
    .ok()
}

pub fn valid_time(text: &str) -> bool {
    let Some((date, clock)) = text.split_once('T') else {
        return false;
    };
    let Some((hour, minute)) = clock.split_once(':') else {
        return false;
    };
    text.len() == 16
        && parse_date(date).is_some()
        && hour
            .parse::<u8>()
            .ok()
            .zip(minute.parse::<u8>().ok())
            .is_some_and(|(h, m)| Time::from_hms(h, m, 0).is_ok())
}

impl Records {
    pub fn upsert(&mut self, event: Event) {
        if let Some(previous) = self.events.iter_mut().find(|e| e.id == event.id) {
            *previous = event;
        } else {
            self.events.push(event);
        }
    }
    pub fn remove(&mut self, id: &str) {
        self.events.retain(|e| e.id != id);
    }
    pub fn counts(&self, day: Date, behaviour: &str) -> (usize, usize) {
        let start = day - Duration::days(6);
        let mut daily = 0;
        let mut weekly = 0;
        for event in self
            .events
            .iter()
            .filter(|e| behaviour.is_empty() || e.behaviour == behaviour)
        {
            if let Some(date) = event.observed_at.split('T').next().and_then(parse_date) {
                daily += usize::from(date == day);
                weekly += usize::from(date >= start && date <= day);
            }
        }
        (daily, weekly)
    }
}
