use bevy::prelude::*;

use crate::{
    GameState,
    screens::game::{
        game_plugin::GameSet,
        ui::score::spawn_score::{spawn_score, update_score},
    },
};

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Game), spawn_score)
            .add_systems(Update, update_score.in_set(GameSet));
    }
}
