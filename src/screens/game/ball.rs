use avian2d::prelude::*;
use bevy::prelude::*;

#[derive(Component, FromTemplate)]
pub struct Ball;

pub fn spawn_ball() -> impl Scene {
    bsn! {
        Sprite {
            image: "ball.png",
            custom_size: Vec2::splat(40.)
        }
        Transform
        RigidBody::Dynamic
        Collider::circle(20.)
        Restitution::new(2.5)
        GravityScale(30.)
        LinearVelocity(Vec2::new(325., -325.))
        SweptCcd::default()
        Ball
    }
}

pub fn move_ball(
    mut ball: Single<&mut LinearVelocity, With<Ball>>,
    keyboard: Res<ButtonInput<KeyCode>>,
) {
    if keyboard.pressed(KeyCode::ArrowUp) {
        ball.y = 500.0;
    }

    if keyboard.pressed(KeyCode::ArrowDown) {
        ball.y = -500.0;
    }

    if keyboard.pressed(KeyCode::ArrowLeft) {
        ball.x = -500.0;
    }

    if keyboard.pressed(KeyCode::ArrowRight) {
        ball.x = 500.0;
    }
}
