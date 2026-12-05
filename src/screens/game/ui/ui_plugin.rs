use bevy::prelude::*;

use crate::{
    GameState,
    screens::game::{
        game_plugin::GameSet,
        ui::{
            ball_lives::spawn_ball_lives::{BallLives, spawn_ball_lives},
            score::spawn_score::{spawn_score, update_score},
        },
    },
};

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Game), (spawn_score, spawn_ball_lives))
            .insert_resource(BallLives::default())
            .add_systems(Update, update_score.in_set(GameSet));
    }
}
