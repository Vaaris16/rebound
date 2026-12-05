use bevy::prelude::*;

use crate::{
    GameState,
    screens::game::{
        ball::{move_ball, spawn_ball},
        collision::collision_plugin::CollisionPlugin,
        enemies::enemies_plugin::EnemiesPlugin,
        paddles::{move_paddles, resize_paddles, spawn_paddle_1, spawn_paddle_2},
        ui::{
            score::spawn_score::{Score, ScoreTimer},
            ui_plugin::UiPlugin,
        },
        walls::{spawn_bottom_wall, spawn_top_wall},
    },
};

pub struct GamePlugin;

#[derive(SystemSet, Clone, Debug, Hash, PartialEq, Eq)]
pub struct GameSet;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(Update, GameSet.run_if(in_state(GameState::Game)));
        app.add_systems(OnEnter(GameState::Game), spawn_game)
            .add_systems(
                Update,
                (move_paddles, move_ball, resize_paddles).in_set(GameSet),
            )
            .insert_resource(Score::default())
            .insert_resource(ScoreTimer::default())
            .add_plugins((UiPlugin, EnemiesPlugin, CollisionPlugin));
    }
}

fn spawn_game(mut commands: Commands, window: Single<&Window>) {
    println!("SPAWNING GAME!");
    commands.spawn_scene(bsn! {
        @spawn_paddle_1(&window)
    });

    commands.spawn_scene(bsn! {
        @spawn_paddle_2(&window)
    });

    commands.spawn_scene(bsn! {
        @spawn_ball()
    });

    commands.spawn_scene(bsn! {
        @spawn_bottom_wall(&window)
    });
    commands.spawn_scene(bsn! {
        @spawn_top_wall(&window)
    });
}
