pub(crate) trait PictureIllustration {
    fn illustration(self) -> (&'static str, &'static str);
}
impl PictureIllustration for saksham_core::content::Picture {
    fn illustration(self) -> (&'static str, &'static str) {
        use base64::{engine::general_purpose::STANDARD, Engine as _};
        use std::sync::OnceLock;

        static ANIMALS: OnceLock<String> = OnceLock::new();
        static FOOD: OnceLock<String> = OnceLock::new();
        static PLAY: OnceLock<String> = OnceLock::new();
        // Mridang, Class 1 pp. 47 and 84 and Class 2 p. 8, NCERT.
        let (cache, jpeg, alt): (_, &[u8], _) = match self {
            Self::Animals => (&ANIMALS, include_bytes!("../../src/content/english/pictures/animals.jpg"),
                "Animals around a tree, including a monkey on the trunk and a lion."),
            Self::Food => (&FOOD, include_bytes!("../../src/content/english/pictures/food.jpg"),
                "Fruit and vegetables, including a watermelon slice, bananas and carrots."),
            Self::Play => (&PLAY, include_bytes!("../../src/content/english/pictures/play.jpg"),
                "Children playing outside. A child covers his eyes while another peeks from behind a tree."),
        };
        (
            cache.get_or_init(|| format!("data:image/jpeg;base64,{}", STANDARD.encode(jpeg))),
            alt,
        )
    }
}
