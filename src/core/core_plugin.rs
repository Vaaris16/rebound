use bevy::prelude::*;

use crate::core::{
    background::{bg_color::set_bg_color, bg_music::bg_music},
    player::spawn_player::spawn_player,
};

pub struct CorePlugin;

impl Plugin for CorePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (set_bg_color, bg_music, spawn_player));
    }
}
