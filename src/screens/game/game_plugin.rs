use std::f32::consts::PI;

use bevy::prelude::*;

use crate::GameState;

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Game), spawn_game)
            .add_systems(Update, move_paddles);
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
}

#[derive(Component, FromTemplate)]
struct Paddle1;

#[derive(Component, FromTemplate)]
struct Paddle2;

fn spawn_paddle_1(window: &Window) -> impl Scene {
    let width = window.width() * 0.045;
    let height = window.height() * 0.4;
    let paddle_x = window.width() / 2. - 75.;
    bsn! {
        Sprite {
            image: "paddle.png",
            custom_size: Vec2::new(width, height),
        }
        Transform::from_xyz(paddle_x, 0., 0.)
        Paddle1
    }
}

fn spawn_paddle_2(window: &Window) -> impl Scene {
    let width = window.width() * 0.045;
    let height = window.height() * 0.4;
    let paddle_x = -window.width() / 2. + 75.;
    bsn! {
        Sprite {
            image: "paddle.png",
            custom_size: Vec2::new(width, height),
        }
        Transform::from_xyz(paddle_x, 0., 0.)
        Paddle2
    }
}

fn move_paddles(
    time: Res<Time>,
    paddle_1: Query<(&mut Transform, &Sprite), (With<Paddle1>, Without<Paddle2>)>,
    paddle_2: Query<(&mut Transform, &Sprite), (With<Paddle2>, Without<Paddle1>)>,
    window: Single<&Window>,
) {
    for (mut paddle, paddle_sprite) in paddle_1 {
        paddle.translation.y = (time.elapsed_secs() * 1.5).sin()
            * (window.height() / 2. - paddle_sprite.custom_size.unwrap().y / 2. - 20.)
    }

    for (mut paddle, paddle_sprite) in paddle_2 {
        paddle.translation.y = (time.elapsed_secs() * 1.5 + PI).sin()
            * (window.height() / 2. - paddle_sprite.custom_size.unwrap().y / 2. - 20.)
    }
}
