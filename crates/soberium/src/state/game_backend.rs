use super::Choice;
use gtk::glib;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "SoberiumBackend")]
#[serde(rename_all = "snake_case")]
pub enum GameBackend {
    #[default]
    Cordial,
    Quadra,
}

impl Choice for GameBackend {
    const ALL: &'static [Self] = &[Self::Cordial, Self::Quadra];

    fn label(self) -> &'static str {
        match self {
            Self::Cordial => "Cordial",
            Self::Quadra => "Quadra",
        }
    }
}
