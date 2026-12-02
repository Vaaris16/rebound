use crate::GameState;
use avian2d::prelude::*;
use bevy::prelude::*;
use std::f32::consts::PI;

#[derive(Component, FromTemplate)]
pub struct Paddle1;

#[derive(Component, FromTemplate)]
pub struct Paddle2;

fn return_paddle_dimensions(window: &Window) -> (f32, f32) {
    let width = window.width() * 0.045;
    let height = window.height() * 0.4;
    (width, height)
}

pub fn spawn_paddle_1(window: &Window) -> impl Scene {
    let (width, height) = return_paddle_dimensions(&window);
    let paddle_x = window.width() / 2. - 75.;
    bsn! {
        Sprite {
            image: "paddle.png",
            custom_size: Vec2::new(width, height),
        }
        Collider::rectangle(width, height)
        RigidBody::Static
        Transform::from_xyz(paddle_x, 0., 0.)
        Paddle1
    }
}

pub fn spawn_paddle_2(window: &Window) -> impl Scene {
    let (width, height) = return_paddle_dimensions(&window);
    let paddle_x = -window.width() / 2. + 75.;
    bsn! {
        Sprite {
            image: "paddle.png",
            custom_size: Vec2::new(width, height),
        }
        Collider::rectangle(width, height)
        RigidBody::Static
        Transform::from_xyz(paddle_x, 0., 0.)
        Paddle2
    }
}

pub fn move_paddles(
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

pub fn resize_paddles(
    window: Single<&Window>,
    mut paddles: Query<
        (&mut Sprite, &mut Collider, &mut Transform),
        Or<(With<Paddle1>, With<Paddle2>)>,
    >,
) {
    let (width, height) = return_paddle_dimensions(&window);

    for (mut sprite, mut collider, mut transform) in &mut paddles {
        sprite.custom_size = Some(Vec2::new(width, height));
        *collider = Collider::rectangle(width, height);
        if transform.translation.x > 0. {
            transform.translation.x = window.width() / 2. - 75.;
        } else {
            transform.translation.x = -window.width() / 2. + 75.;
        }
    }
}
