use crate::language::Language;
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    pub palette: Palette,
    pub background: Background,
}

pub enum AppearanceChange {
    Palette(Palette),
    Background(Background),
}

impl Appearance {
    pub fn apply(&mut self, change: AppearanceChange) {
        match change {
            AppearanceChange::Palette(palette) => self.palette = palette,
            AppearanceChange::Background(background) => self.background = background,
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Palette {
    Sky,
    Marigold,
    Plum,
    #[default]
    #[serde(other)]
    Forest,
}

impl Palette {
    pub const ALL: [Self; 4] = [Self::Forest, Self::Sky, Self::Marigold, Self::Plum];

    pub fn id(self) -> &'static str {
        match self {
            Self::Forest => "forest",
            Self::Sky => "sky",
            Self::Marigold => "marigold",
            Self::Plum => "plum",
        }
    }

    pub fn label(self, language: Language) -> &'static str {
        match self {
            Self::Forest => language.text("जंगल", "Forest"),
            Self::Sky => language.text("आसमानी", "Sky"),
            Self::Marigold => language.text("गेंदा", "Marigold"),
            Self::Plum => language.text("जामुनी", "Plum"),
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Background {
    Playground,
    Animals,
    Plain,
    #[default]
    #[serde(other)]
    Storybook,
}

impl Background {
    pub const ALL: [Self; 4] = [
        Self::Storybook,
        Self::Playground,
        Self::Animals,
        Self::Plain,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Storybook => "storybook",
            Self::Playground => "playground",
            Self::Animals => "animals",
            Self::Plain => "plain",
        }
    }

    pub fn label(self, language: Language) -> &'static str {
        match self {
            Self::Storybook => language.text("कहानी की किताब", "Storybook"),
            Self::Playground => language.text("खेल का मैदान", "Playground"),
            Self::Animals => language.text("जानवरों की दुनिया", "Animal friends"),
            Self::Plain => language.text("सादा", "Plain"),
        }
    }
}
