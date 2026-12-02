use std::f32::consts::PI;

use bevy::prelude::*;

use crate::{
    GameState,
    screens::game::{
        ball::{move_ball, spawn_ball},
        paddles::{move_paddles, resize_paddles, spawn_paddle_1, spawn_paddle_2},
        walls::{spawn_bottom_wall, spawn_top_wall},
    },
};

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Game), spawn_game)
            .add_systems(Update, (move_paddles, move_ball, resize_paddles));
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
