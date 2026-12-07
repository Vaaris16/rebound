use bevy::prelude::*;

use crate::{
    GameState,
    screens::game::{
        ball::{Ball, fade_ball_immune, move_ball, spawn_ball},
        collision::collision_plugin::CollisionPlugin,
        enemies::enemies_plugin::{EnemiesPlugin, Enemy},
        increase_difficulty::increase_enemy_count,
        paddles::{Paddle1, Paddle2, move_paddles, resize_paddles, spawn_paddle_1, spawn_paddle_2},
        ui::{
            ball_lives::spawn_ball_lives::{BallLivesUi, end_game},
            score::spawn_score::{Score, ScoreTimer, ScoreUi},
            ui_plugin::UiPlugin,
        },
        walls::{Wall, resize_walls, spawn_bottom_wall, spawn_top_wall},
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
                (
                    move_paddles,
                    move_ball,
                    resize_paddles,
                    end_game,
                    increase_enemy_count,
                    resize_walls,
                    fade_ball_immune,
                )
                    .in_set(GameSet),
            )
            .insert_resource(Score::default())
            .insert_resource(ScoreTimer::default())
            .add_plugins((UiPlugin, EnemiesPlugin, CollisionPlugin))
            .add_systems(OnExit(GameState::Game), clean_up_game);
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

fn clean_up_game(
    mut commands: Commands,
    entities: Query<
        Entity,
        Or<(
            With<Paddle1>,
            With<Paddle2>,
            With<Ball>,
            With<Wall>,
            With<Enemy>,
            With<ScoreUi>,
            With<BallLivesUi>,
        )>,
    >,
) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
}
