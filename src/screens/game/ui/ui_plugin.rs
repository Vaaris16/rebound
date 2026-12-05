use bevy::prelude::*;

use crate::{
    GameState,
    screens::game::{
        game_plugin::GameSet,
        ui::{
            ball_lives::spawn_ball_lives::{BallLives, end_game, spawn_ball_lives},
            score::spawn_score::{Score, spawn_score, update_score},
        },
    },
};

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Game), (spawn_score, spawn_ball_lives))
            .insert_resource(BallLives::default())
            .add_systems(Update, (update_score, end_game).in_set(GameSet))
            .add_systems(OnExit(GameState::Game), reset_ball_lives)
            .add_systems(OnEnter(GameState::SplashScreen), reset_score);
    }
}

fn reset_ball_lives(mut ball_lives: ResMut<BallLives>) {
    ball_lives.0 = BallLives::default().0;
}

fn reset_score(mut score: ResMut<Score>) {
    score.0 = Score::default().0;
}
