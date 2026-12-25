use crate::{aba_home_plans as home_plans, language::Language};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub fn cards(id: &str) -> &'static [&'static str] {
    match id {
        "fruit" => &["apple", "banana", "mango"],
        "animals" => &["dog", "cat", "cow"],
        "actions" | "action-sentences" | "picture-description" => &["eating", "reading", "playing"],
        "boy-girl" => &["eating", "reading", "playing"],
        "transport-birds" => &["car", "bus", "train", "parrot", "crow", "sparrow"],
        "professionals" => &["doctor", "teacher", "farmer"],
        "seasonal-puzzle" => &["summer", "rain", "winter"],
        "request-action" => &["request", "ball", "cup"],
        "request-missing" => &["pencil", "book", "bag"],
        "pattern-box" => &["ball", "apple", "banana"],
        "give-item" => &["delivery", "ball", "book"],
        "greetings" | "social-question" => &["greeting", "family", "speech-happy"],
        "eye-contact" | "name-call" => &["family", "greeting", "waiting"],
        "waiting" => &["waiting", "ball", "request"],
        "what-questions" | "yes-no" | "object-description" => &["cup", "ball", "pencil"],
        "cheek-massage" => &["family"],
        "spirometer" => &["waiting"],
        "articulation-r" => &["rice", "parrot", "car"],
        "articulation-l" => &["speech-lamp", "milk", "ball"],
        "articulation-s" => &["summer", "pencil", "bus"],
        "where-cooking" => &["kitchen", "rice", "cup"],
        "where-bathing" => &["bathroom", "speech-tired", "water"],
        "where-money" => &["bank", "bag", "family"],
        "where-rubbish" => &["bin", "book", "pencil"],
        _ => &[],
    }
}
pub fn resolved(id: &str) -> &str {
    match id {
        "lamp" => "speech-lamp",
        "school" => "bag",
        _ => id,
    }
}
pub fn activity(id: &str) -> Option<&'static home_plans::Activity> {
    home_plans::PLANS
        .iter()
        .flat_map(|p| p.activities)
        .find(|a| a.id == id)
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Round {
    pub position: usize,
    pub boundary: bool,
    pub paused: bool,
    pub responses: BTreeMap<usize, String>,
    pub choices: BTreeMap<usize, usize>,
    pub helped: bool,
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    pub selected: String,
    pub activities: BTreeMap<String, Round>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Identify,
    Match,
    Name,
    Sort,
    Pattern,
    YesNo,
    Adult,
}
pub fn mode(id: &str, position: usize) -> Mode {
    match id {
        "pattern-box" => Mode::Pattern,
        "yes-no" => Mode::YesNo,
        "transport-birds" if position % 3 == 2 => Mode::Sort,
        "fruit" | "animals" | "professionals" | "transport-birds" => match position % 3 {
            0 => Mode::Identify,
            1 => Mode::Match,
            _ => Mode::Name,
        },
        _ => Mode::Adult,
    }
}
pub fn cue(id: &str, l: Language, default: &str) -> String {
    let (hi, en) = match id {
        "actions" => ("तस्वीर में कौन-सा काम हो रहा है?", "What action is happening?"),
        "action-sentences" => (
            "तस्वीर के बारे में पूरा वाक्य बोलें।",
            "Say a full sentence about the picture.",
        ),
        "boy-girl" => (
            "बड़े तस्वीर के व्यक्ति का परिचय दें, फिर पहचानने का अभ्यास करें।",
            "An adult introduces the person in the picture, then practises identifying them.",
        ),
        "seasonal-puzzle" => (
            "मौसम का नाम बोलें। बड़े साथ में असली पहेली का एक टुकड़ा रखें।",
            "Name the season. Place one piece of a real seasonal puzzle together.",
        ),
        "request-action" => (
            "तस्वीर या इशारे से मनपसंद काम करने को कहें।",
            "Use words, the picture, or a gesture to request an action.",
        ),
        "request-missing" => (
            "अभ्यास में कौन-सी चीज़ चाहिए? बोलकर या इशारे से माँगें।",
            "What item do you need for this activity? Ask with words or a gesture.",
        ),
        "give-item" => (
            "बड़े एक निर्देश दें, फिर चीज़ सही व्यक्ति को दें।",
            "An adult gives one instruction. Deliver the object to that person.",
        ),
        "greetings" | "social-question" => (
            "हाथ हिलाकर नमस्ते कहें। फिर पूछें: आप कैसे हैं?",
            "Wave hello. Then ask: How are you?",
        ),
        "what-questions" => (
            "चीज़ का नाम बोलें। बड़े तस्वीर छिपाकर पूछें कि इसका क्या उपयोग है।",
            "Name the object. An adult then hides the picture and asks what it is used for.",
        ),
        "picture-description" => (
            "तस्वीर में कौन है और क्या हो रहा है?",
            "Who is in the picture, and what is happening?",
        ),
        "object-description" => (
            "यह क्या है? कैसी दिखती है? कहाँ काम आती है?",
            "What is it? What does it look like? Where is it used?",
        ),
        "where-cooking" => ("खाना कहाँ बनाते हैं?", "Where do we cook food?"),
        "where-bathing" => ("कहाँ नहाते हैं?", "Where do we bathe?"),
        "where-money" => ("पैसे कहाँ रखते हैं?", "Where do we keep money?"),
        "where-rubbish" => ("कूड़ा कहाँ डालते हैं?", "Where do we put rubbish?"),
        _ => return default.to_string(),
    };
    l.text(hi, en).to_string()
}
