use crate::language::Language;
use serde::Deserialize;
use std::sync::LazyLock;
#[derive(Deserialize)]
pub struct Card {
    pub id: String,
    pub en: String,
    pub hi: String,
    #[serde(default)]
    pub category: String,
    pub source: String,
    #[serde(default)]
    pub sound: String,
    #[serde(default)]
    pub page: usize,
}
impl Card {
    pub fn label(&self, l: Language) -> &str {
        l.text(&self.hi, &self.en)
    }
}
pub static CARDS: LazyLock<Vec<Card>> = LazyLock::new(|| {
    let mut cards: Vec<Card> = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/pictures/catalog.json"
    )))
    .unwrap();
    cards.extend(
        serde_json::from_str::<Vec<Card>>(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/practice/speech.json"
        )))
        .unwrap(),
    );
    cards
});
pub fn card(id: &str) -> Option<&'static Card> {
    CARDS.iter().find(|c| c.id == id)
}

pub fn word(word: &str) -> Option<&'static str> {
    match word.trim().to_lowercase().as_str() {
        "under" | "नीचे" => Some("under"),
        "near" | "पास" => Some("near"),
        "between" | "बीच" => Some("between"),
        "behind" | "पीछे" => Some("behind"),
        "apple" | "सेब" => Some("apple"),
        "banana" | "केला" => Some("banana"),
        "mango" | "आम" => Some("mango"),
        "dog" | "कुत्ता" => Some("dog"),
        "cat" | "बिल्ली" => Some("cat"),
        "cow" | "गाय" => Some("cow"),
        "eat" | "खाना" => Some("eating"),
        "drink" | "पानी" | "water" => Some("water"),
        "read" | "पढ़ना" => Some("reading"),
        "play" | "खेलना" => Some("playing"),
        "home" | "mother" | "father" | "माँ" | "पापा" | "घर" => Some("family"),
        "bag" | "बस्ता" => Some("bag"),
        "book" | "किताब" => Some("book"),
        "pencil" | "पेंसिल" => Some("pencil"),
        "rice" | "चावल" => Some("rice"),
        "milk" | "दूध" => Some("milk"),
        "hello" | "नमस्ते" => Some("greeting"),
        "chair" | "कुर्सी" => Some("speech-chair"),
        "table" | "मेज़" => Some("speech-table"),
        "shoes" | "जूते" => Some("speech-shoes"),
        _ => None,
    }
}
// Only concrete trace models and explicit practice prompts receive a shared picture.
// Recall questions are rendered without these contextual cues.
pub fn for_kind(kind: &crate::content::Kind) -> Option<&'static str> {
    use crate::content::Kind;
    match kind {
        Kind::Trace { model, .. } => word(model),
        Kind::Talk { prompt, .. } => match prompt.as_str() {
            "What is happening in the picture?" | "तस्वीर में क्या हो रहा है?" => {
                Some("playing")
            }
            _ => None,
        },
        Kind::Choice(q) => match q.prompt.as_str() {
            "There are 5 balls in each of 2 boxes. How many balls are there altogether?"
            | "2 डिब्बों में 5-5 गेंदें हैं। कुल कितनी गेंदें हैं?" => {
                Some("ball")
            }
            "There are 3 marbles in each of 3 bags. How many marbles are there altogether?"
            | "3 थैलियों में 3-3 कंचे हैं। कुल कितने कंचे हैं?" => {
                Some("bag")
            }
            _ => None,
        },
        Kind::Read(script, _) => match script.as_str() {
            "Count shoes in pairs: 2, 4, 6, 8. Add 2 each time."
            | "जूते जोड़ी में गिनो: 2, 4, 6, 8। हर बार 2 बढ़े।" => {
                Some("speech-shoes")
            }
            _ => None,
        },
        Kind::Solve { prompt, .. } => match prompt.as_str() {
            "There are 3 apples. Add 2 more. How many apples?" => Some("apple"),
            _ => None,
        },
        _ => None,
    }
}

pub fn groups(kind: &crate::content::Kind) -> Option<(usize, usize)> {
    if let crate::content::Kind::Read(script, _) = kind {
        match script.as_str(){
 "● ● | ● ● | ● ●. There are 3 equal groups with 2 dots in each group. 2 + 2 + 2 = 6."|"● ● | ● ● | ● ●। 3 बराबर समूह हैं। हर समूह में 2 बिंदु हैं। 2 + 2 + 2 = 6।"=>Some((3,2)),
 "● ● ● | ● ● ●. There are 2 groups with 3 dots each. 3 + 3 = 6. We can also write 3 × 2 = 6."|"● ● ● | ● ● ●। 2 समूह, हर समूह में 3। 3 + 3 = 6। इसे 3 × 2 = 6 भी लिखते हैं।"=>Some((2,3)),_=>None
 }
    } else {
        None
    }
}
