use crate::language::Language;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use dioxus::prelude::*;
pub use saksham_core::pictures::{card, CARDS};
use std::{
    collections::BTreeMap,
    sync::{LazyLock, OnceLock},
};
type ImageCache = LazyLock<BTreeMap<&'static str, (&'static [u8], OnceLock<String>)>>;
static IMAGES: ImageCache = LazyLock::new(|| {
    let entries: &[(&str, &[u8])] = &[
        ("under", include_bytes!("../assets/pictures/under.jpg")),
        ("near", include_bytes!("../assets/pictures/near.jpg")),
        ("between", include_bytes!("../assets/pictures/between.jpg")),
        ("behind", include_bytes!("../assets/pictures/behind.jpg")),
        ("apple", include_bytes!("../assets/pictures/apple.jpg")),
        ("banana", include_bytes!("../assets/pictures/banana.jpg")),
        ("mango", include_bytes!("../assets/pictures/mango.jpg")),
        ("dog", include_bytes!("../assets/pictures/dog.jpg")),
        ("cat", include_bytes!("../assets/pictures/cat.jpg")),
        ("cow", include_bytes!("../assets/pictures/cow.jpg")),
        ("eating", include_bytes!("../assets/pictures/eating.jpg")),
        ("reading", include_bytes!("../assets/pictures/reading.jpg")),
        ("playing", include_bytes!("../assets/pictures/playing.jpg")),
        ("car", include_bytes!("../assets/pictures/car.jpg")),
        ("bus", include_bytes!("../assets/pictures/bus.jpg")),
        ("train", include_bytes!("../assets/pictures/train.jpg")),
        ("parrot", include_bytes!("../assets/pictures/parrot.jpg")),
        ("crow", include_bytes!("../assets/pictures/crow.jpg")),
        ("sparrow", include_bytes!("../assets/pictures/sparrow.jpg")),
        ("doctor", include_bytes!("../assets/pictures/doctor.jpg")),
        ("teacher", include_bytes!("../assets/pictures/teacher.jpg")),
        ("farmer", include_bytes!("../assets/pictures/farmer.jpg")),
        ("summer", include_bytes!("../assets/pictures/summer.jpg")),
        ("rain", include_bytes!("../assets/pictures/rain.jpg")),
        ("winter", include_bytes!("../assets/pictures/winter.jpg")),
        ("kitchen", include_bytes!("../assets/pictures/kitchen.jpg")),
        (
            "bathroom",
            include_bytes!("../assets/pictures/bathroom.jpg"),
        ),
        ("bank", include_bytes!("../assets/pictures/bank.jpg")),
        ("bin", include_bytes!("../assets/pictures/bin.jpg")),
        ("pencil", include_bytes!("../assets/pictures/pencil.jpg")),
        ("ball", include_bytes!("../assets/pictures/ball.jpg")),
        ("cup", include_bytes!("../assets/pictures/cup.jpg")),
        ("waiting", include_bytes!("../assets/pictures/waiting.jpg")),
        (
            "greeting",
            include_bytes!("../assets/pictures/greeting.jpg"),
        ),
        (
            "delivery",
            include_bytes!("../assets/pictures/delivery.jpg"),
        ),
        ("request", include_bytes!("../assets/pictures/request.jpg")),
        ("family", include_bytes!("../assets/pictures/family.jpg")),
        ("book", include_bytes!("../assets/pictures/book.jpg")),
        ("bag", include_bytes!("../assets/pictures/bag.jpg")),
        ("water", include_bytes!("../assets/pictures/water.jpg")),
        ("milk", include_bytes!("../assets/pictures/milk.jpg")),
        ("rice", include_bytes!("../assets/pictures/rice.jpg")),
        (
            "speech-baby",
            include_bytes!("../assets/practice/speech-baby.jpg"),
        ),
        (
            "speech-dad",
            include_bytes!("../assets/practice/speech-dad.jpg"),
        ),
        (
            "speech-mom",
            include_bytes!("../assets/practice/speech-mom.jpg"),
        ),
        (
            "speech-panda",
            include_bytes!("../assets/practice/speech-panda.jpg"),
        ),
        (
            "speech-lamp",
            include_bytes!("../assets/practice/speech-lamp.jpg"),
        ),
        (
            "speech-fan",
            include_bytes!("../assets/practice/speech-fan.jpg"),
        ),
        (
            "speech-apple",
            include_bytes!("../assets/practice/speech-apple.jpg"),
        ),
        (
            "speech-cat",
            include_bytes!("../assets/practice/speech-cat.jpg"),
        ),
        (
            "speech-ball",
            include_bytes!("../assets/practice/speech-ball.jpg"),
        ),
        (
            "speech-doll",
            include_bytes!("../assets/practice/speech-doll.jpg"),
        ),
        (
            "speech-blocks",
            include_bytes!("../assets/practice/speech-blocks.jpg"),
        ),
        (
            "speech-train",
            include_bytes!("../assets/practice/speech-train.jpg"),
        ),
        (
            "speech-hat",
            include_bytes!("../assets/practice/speech-hat.jpg"),
        ),
        (
            "speech-shoes",
            include_bytes!("../assets/practice/speech-shoes.jpg"),
        ),
        (
            "speech-socks",
            include_bytes!("../assets/practice/speech-socks.jpg"),
        ),
        (
            "speech-shirt",
            include_bytes!("../assets/practice/speech-shirt.jpg"),
        ),
        (
            "speech-chair",
            include_bytes!("../assets/practice/speech-chair.jpg"),
        ),
        (
            "speech-table",
            include_bytes!("../assets/practice/speech-table.jpg"),
        ),
        (
            "speech-bed",
            include_bytes!("../assets/practice/speech-bed.jpg"),
        ),
        (
            "speech-book",
            include_bytes!("../assets/practice/speech-book.jpg"),
        ),
        (
            "speech-happy",
            include_bytes!("../assets/practice/speech-happy.jpg"),
        ),
        (
            "speech-sad",
            include_bytes!("../assets/practice/speech-sad.jpg"),
        ),
        (
            "speech-hungry",
            include_bytes!("../assets/practice/speech-hungry.jpg"),
        ),
        (
            "speech-tired",
            include_bytes!("../assets/practice/speech-tired.jpg"),
        ),
    ];
    entries
        .iter()
        .map(|(id, bytes)| (*id, (*bytes, OnceLock::new())))
        .collect()
});
pub fn source(id: &str) -> &'static str {
    IMAGES.get(id).map_or("", |(bytes, encoded)| {
        encoded
            .get_or_init(|| format!("data:image/jpeg;base64,{}", STANDARD.encode(bytes)))
            .as_str()
    })
}
static PRACTICE: ImageCache = LazyLock::new(|| {
    let entries: &[(&str, &[u8])] = &[
        (
            "pencil-1.jpg",
            include_bytes!("../assets/practice/pencil-1.jpg"),
        ),
        (
            "pencil-1-row-1.jpg",
            include_bytes!("../assets/practice/pencil-1-row-1.jpg"),
        ),
        (
            "pencil-1-row-2.jpg",
            include_bytes!("../assets/practice/pencil-1-row-2.jpg"),
        ),
        (
            "pencil-1-row-3.jpg",
            include_bytes!("../assets/practice/pencil-1-row-3.jpg"),
        ),
        (
            "pencil-1-row-4.jpg",
            include_bytes!("../assets/practice/pencil-1-row-4.jpg"),
        ),
        (
            "pencil-1-row-5.jpg",
            include_bytes!("../assets/practice/pencil-1-row-5.jpg"),
        ),
        (
            "pencil-1-row-6.jpg",
            include_bytes!("../assets/practice/pencil-1-row-6.jpg"),
        ),
        (
            "pencil-1-row-7.jpg",
            include_bytes!("../assets/practice/pencil-1-row-7.jpg"),
        ),
        (
            "pencil-2.jpg",
            include_bytes!("../assets/practice/pencil-2.jpg"),
        ),
        (
            "pencil-2-row-1.jpg",
            include_bytes!("../assets/practice/pencil-2-row-1.jpg"),
        ),
        (
            "pencil-2-row-2.jpg",
            include_bytes!("../assets/practice/pencil-2-row-2.jpg"),
        ),
        (
            "pencil-2-row-3.jpg",
            include_bytes!("../assets/practice/pencil-2-row-3.jpg"),
        ),
        (
            "pencil-2-row-4.jpg",
            include_bytes!("../assets/practice/pencil-2-row-4.jpg"),
        ),
        (
            "pencil-2-row-5.jpg",
            include_bytes!("../assets/practice/pencil-2-row-5.jpg"),
        ),
        (
            "pencil-2-row-6.jpg",
            include_bytes!("../assets/practice/pencil-2-row-6.jpg"),
        ),
        (
            "pencil-2-row-7.jpg",
            include_bytes!("../assets/practice/pencil-2-row-7.jpg"),
        ),
        (
            "pencil-3.jpg",
            include_bytes!("../assets/practice/pencil-3.jpg"),
        ),
        (
            "pencil-3-row-1.jpg",
            include_bytes!("../assets/practice/pencil-3-row-1.jpg"),
        ),
        (
            "pencil-3-row-2.jpg",
            include_bytes!("../assets/practice/pencil-3-row-2.jpg"),
        ),
        (
            "pencil-3-row-3.jpg",
            include_bytes!("../assets/practice/pencil-3-row-3.jpg"),
        ),
        (
            "pencil-3-row-4.jpg",
            include_bytes!("../assets/practice/pencil-3-row-4.jpg"),
        ),
        (
            "pencil-3-row-5.jpg",
            include_bytes!("../assets/practice/pencil-3-row-5.jpg"),
        ),
        (
            "pencil-3-row-6.jpg",
            include_bytes!("../assets/practice/pencil-3-row-6.jpg"),
        ),
        (
            "pencil-3-row-7.jpg",
            include_bytes!("../assets/practice/pencil-3-row-7.jpg"),
        ),
        (
            "pencil-3-row-8.jpg",
            include_bytes!("../assets/practice/pencil-3-row-8.jpg"),
        ),
        (
            "pencil-4.jpg",
            include_bytes!("../assets/practice/pencil-4.jpg"),
        ),
        (
            "pencil-4-row-1.jpg",
            include_bytes!("../assets/practice/pencil-4-row-1.jpg"),
        ),
        (
            "pencil-4-row-2.jpg",
            include_bytes!("../assets/practice/pencil-4-row-2.jpg"),
        ),
        (
            "pencil-4-row-3.jpg",
            include_bytes!("../assets/practice/pencil-4-row-3.jpg"),
        ),
        (
            "pencil-4-row-4.jpg",
            include_bytes!("../assets/practice/pencil-4-row-4.jpg"),
        ),
        (
            "pencil-4-row-5.jpg",
            include_bytes!("../assets/practice/pencil-4-row-5.jpg"),
        ),
        (
            "pencil-4-row-6.jpg",
            include_bytes!("../assets/practice/pencil-4-row-6.jpg"),
        ),
        (
            "pencil-4-row-7.jpg",
            include_bytes!("../assets/practice/pencil-4-row-7.jpg"),
        ),
        (
            "pencil-4-row-8.jpg",
            include_bytes!("../assets/practice/pencil-4-row-8.jpg"),
        ),
        (
            "pencil-5.jpg",
            include_bytes!("../assets/practice/pencil-5.jpg"),
        ),
        (
            "pencil-5-row-1.jpg",
            include_bytes!("../assets/practice/pencil-5-row-1.jpg"),
        ),
        (
            "pencil-5-row-2.jpg",
            include_bytes!("../assets/practice/pencil-5-row-2.jpg"),
        ),
        (
            "pencil-5-row-3.jpg",
            include_bytes!("../assets/practice/pencil-5-row-3.jpg"),
        ),
        (
            "pencil-5-row-4.jpg",
            include_bytes!("../assets/practice/pencil-5-row-4.jpg"),
        ),
        (
            "pencil-5-row-5.jpg",
            include_bytes!("../assets/practice/pencil-5-row-5.jpg"),
        ),
        (
            "pencil-5-row-6.jpg",
            include_bytes!("../assets/practice/pencil-5-row-6.jpg"),
        ),
        (
            "pencil-5-row-7.jpg",
            include_bytes!("../assets/practice/pencil-5-row-7.jpg"),
        ),
        (
            "pencil-5-row-8.jpg",
            include_bytes!("../assets/practice/pencil-5-row-8.jpg"),
        ),
        (
            "pencil-6.jpg",
            include_bytes!("../assets/practice/pencil-6.jpg"),
        ),
        (
            "pencil-6-row-1.jpg",
            include_bytes!("../assets/practice/pencil-6-row-1.jpg"),
        ),
        (
            "pencil-6-row-2.jpg",
            include_bytes!("../assets/practice/pencil-6-row-2.jpg"),
        ),
        (
            "pencil-6-row-3.jpg",
            include_bytes!("../assets/practice/pencil-6-row-3.jpg"),
        ),
        (
            "pencil-6-row-4.jpg",
            include_bytes!("../assets/practice/pencil-6-row-4.jpg"),
        ),
        (
            "pencil-6-row-5.jpg",
            include_bytes!("../assets/practice/pencil-6-row-5.jpg"),
        ),
        (
            "pencil-6-row-6.jpg",
            include_bytes!("../assets/practice/pencil-6-row-6.jpg"),
        ),
        (
            "pencil-6-row-7.jpg",
            include_bytes!("../assets/practice/pencil-6-row-7.jpg"),
        ),
        (
            "pencil-6-row-8.jpg",
            include_bytes!("../assets/practice/pencil-6-row-8.jpg"),
        ),
        (
            "pencil-7.jpg",
            include_bytes!("../assets/practice/pencil-7.jpg"),
        ),
        (
            "pencil-7-row-1.jpg",
            include_bytes!("../assets/practice/pencil-7-row-1.jpg"),
        ),
        (
            "pencil-7-row-2.jpg",
            include_bytes!("../assets/practice/pencil-7-row-2.jpg"),
        ),
        (
            "pencil-7-row-3.jpg",
            include_bytes!("../assets/practice/pencil-7-row-3.jpg"),
        ),
        (
            "pencil-7-row-4.jpg",
            include_bytes!("../assets/practice/pencil-7-row-4.jpg"),
        ),
        (
            "pencil-7-row-5.jpg",
            include_bytes!("../assets/practice/pencil-7-row-5.jpg"),
        ),
        (
            "pencil-7-row-6.jpg",
            include_bytes!("../assets/practice/pencil-7-row-6.jpg"),
        ),
        (
            "pencil-7-row-7.jpg",
            include_bytes!("../assets/practice/pencil-7-row-7.jpg"),
        ),
        (
            "pencil-7-row-8.jpg",
            include_bytes!("../assets/practice/pencil-7-row-8.jpg"),
        ),
        (
            "pencil-8.jpg",
            include_bytes!("../assets/practice/pencil-8.jpg"),
        ),
        (
            "pencil-8-row-1.jpg",
            include_bytes!("../assets/practice/pencil-8-row-1.jpg"),
        ),
        (
            "pencil-8-row-2.jpg",
            include_bytes!("../assets/practice/pencil-8-row-2.jpg"),
        ),
        (
            "pencil-8-row-3.jpg",
            include_bytes!("../assets/practice/pencil-8-row-3.jpg"),
        ),
        (
            "pencil-8-row-4.jpg",
            include_bytes!("../assets/practice/pencil-8-row-4.jpg"),
        ),
        (
            "pencil-8-row-5.jpg",
            include_bytes!("../assets/practice/pencil-8-row-5.jpg"),
        ),
        (
            "pencil-8-row-6.jpg",
            include_bytes!("../assets/practice/pencil-8-row-6.jpg"),
        ),
        (
            "pencil-8-row-7.jpg",
            include_bytes!("../assets/practice/pencil-8-row-7.jpg"),
        ),
        (
            "pencil-8-row-8.jpg",
            include_bytes!("../assets/practice/pencil-8-row-8.jpg"),
        ),
        (
            "pencil-9.jpg",
            include_bytes!("../assets/practice/pencil-9.jpg"),
        ),
        (
            "pencil-10.jpg",
            include_bytes!("../assets/practice/pencil-10.jpg"),
        ),
        (
            "pencil-11.jpg",
            include_bytes!("../assets/practice/pencil-11.jpg"),
        ),
        (
            "pencil-12.jpg",
            include_bytes!("../assets/practice/pencil-12.jpg"),
        ),
        (
            "pencil-13.jpg",
            include_bytes!("../assets/practice/pencil-13.jpg"),
        ),
        (
            "pencil-14.jpg",
            include_bytes!("../assets/practice/pencil-14.jpg"),
        ),
    ];
    entries
        .iter()
        .map(|(id, bytes)| (*id, (*bytes, OnceLock::new())))
        .collect()
});
pub fn practice(file: &str) -> String {
    PRACTICE
        .get(file)
        .map(|(bytes, encoded)| {
            encoded
                .get_or_init(|| format!("data:image/jpeg;base64,{}", STANDARD.encode(bytes)))
                .clone()
        })
        .unwrap_or_default()
}
#[component]
pub fn Image(id: String, language: Language, #[props(default)] compact: bool) -> Element {
    let Some(c) = card(&id) else {
        return rsx! {};
    };
    rsx! { img { class:if compact {"practice-picture compact"} else {"practice-picture"},src:source(&id),alt:c.label(language),loading:"lazy" } }
}
// Explicit bilingual vocabulary mappings. Never infer pictures from partial prompt text.
pub use saksham_core::pictures::{for_kind, groups};
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_is_complete_and_unique() {
        let mut ids = std::collections::BTreeSet::new();
        for c in CARDS.iter() {
            assert!(ids.insert(&c.id));
            assert!(!source(&c.id).is_empty());
            assert!(!c.hi.is_empty());
            assert!(!c.source.is_empty());
        }
        assert_eq!(
            CARDS.iter().filter(|c| c.id.starts_with("speech-")).count(),
            24
        );
    }
}

#[cfg(test)]
mod compatibility_tests {
    #[test]
    fn older_exercises_and_optional_picture_round_trip() {
        let old = serde_json::json!({"id":"legacy","kind":crate::content::Kind::Trace{model:"apple".into(),guidance:"Trace".into(),paper:crate::content::Paper::English}});
        let mut e: crate::content::Exercise = serde_json::from_value(old.clone()).unwrap();
        assert!(e.picture.is_none());
        assert_eq!(serde_json::to_value(&e).unwrap(), old);
        e.picture = Some("apple".into());
        let r: crate::content::Exercise =
            serde_json::from_str(&serde_json::to_string(&e).unwrap()).unwrap();
        assert_eq!(r.picture.as_deref(), Some("apple"));
    }
    #[test]
    fn everyday_picture_mappings_cover_both_classes_and_languages() {
        for subject in crate::content::BUNDLED
            .iter()
            .filter(|s| matches!(s.id.as_str(), "en" | "hi"))
        {
            for grade in [1, 2] {
                assert!(subject
                    .topics
                    .iter()
                    .filter(|t| t.grade == grade)
                    .flat_map(|t| &t.exercises)
                    .any(|e| e.picture.is_some()));
            }
        }
    }
}
