use bevy::prelude::*;

use crate::core::{background::bg_color::set_bg_color, player::spawn_player::spawn_player};

pub struct CorePlugin;

impl Plugin for CorePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (set_bg_color, spawn_player));
    }
}
