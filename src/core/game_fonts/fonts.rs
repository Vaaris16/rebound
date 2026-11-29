use bevy::prelude::*;

pub enum GameFonts {
    PressStart2P,
}

impl GameFonts {
    pub fn path(&self) -> &'static str {
        match self {
            GameFonts::PressStart2P => "fonts/press_start_2p/PressStart2P-Regular.ttf",
        }
    }
}
