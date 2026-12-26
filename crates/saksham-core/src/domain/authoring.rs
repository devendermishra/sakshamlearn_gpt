//! Defaults and paper changes for parent-authored activities.
#[cfg(test)]
use crate::content::{self, Exercise};
use crate::content::{Group, Kind, Paper, Question, Topic};

pub fn blank_topic() -> Topic {
    Topic {
        id: String::new(),
        title: String::new(),
        grade: 1,
        group: Group::new("parent-practice", "अतिरिक्त अभ्यास"),
        exercises: Vec::new(),
        recall: Vec::new(),
        break_every: None,
        revision: 0,
    }
}

pub fn blank_question() -> Question {
    Question {
        prompt: String::new(),
        options: vec![String::new(); 4],
        answer: 0,
    }
}

pub fn retarget_trace_paper(topic: &mut Topic, previous: Paper, destination: Paper) {
    for exercise in &mut topic.exercises {
        if let Kind::Trace { paper, .. } = &mut exercise.kind {
            if *paper == previous {
                *paper = destination;
            }
        }
    }
}

pub fn empty_form(form: &str, paper: Paper) -> Kind {
    match form {
        "read" => Kind::Read(String::new(), blank_question()),
        "listen" => Kind::Listen(String::new(), blank_question()),
        "trace" => Kind::Trace {
            model: String::new(),
            guidance: String::new(),
            paper,
        },
        "write" => Kind::Compose(String::new(), 1, None),
        _ => Kind::Choice(blank_question()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trace_follows_new_subject_and_keeps_explicit_math_paper() {
        let mut topic = blank_topic();
        for paper in [Paper::Hindi, Paper::Digit] {
            topic.exercises.push(Exercise {
                picture: None,
                id: content::new_id(),
                kind: empty_form("trace", paper),
            });
        }
        retarget_trace_paper(&mut topic, Paper::Hindi, Paper::English);
        assert!(matches!(
            topic.exercises[0].kind,
            Kind::Trace {
                paper: Paper::English,
                ..
            }
        ));
        assert!(matches!(
            topic.exercises[1].kind,
            Kind::Trace {
                paper: Paper::Digit,
                ..
            }
        ));
        retarget_trace_paper(&mut topic, Paper::English, Paper::Hindi);
        assert!(matches!(
            topic.exercises[0].kind,
            Kind::Trace {
                paper: Paper::Hindi,
                ..
            }
        ));
    }
}
