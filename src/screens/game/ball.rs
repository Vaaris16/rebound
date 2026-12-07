use std::time::Duration;

use avian2d::prelude::*;
use bevy::prelude::*;

#[derive(Component, FromTemplate)]
pub struct Ball;

#[derive(Component)]
pub struct Immune {
    immune_timer: Timer,
    blink_timer: Timer,
}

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

pub fn set_ball_immune(commands: &mut Commands, ball: &Entity) {
    commands.entity(*ball).insert(Immune {
        immune_timer: Timer::new(Duration::from_secs(1), TimerMode::Repeating),
        blink_timer: Timer::new(Duration::from_secs_f32(0.1), TimerMode::Repeating),
    });
}

pub fn fade_ball_immune(
    time: Res<Time>,
    mut ball: Single<(&mut Sprite, Entity, &mut Immune), With<Immune>>,
    mut commands: Commands,
) {
    ball.2.immune_timer.tick(time.delta());
    ball.2.blink_timer.tick(time.delta());

    let alpha = ball.0.color.alpha();

    if ball.2.blink_timer.just_finished() {
        if alpha > 0.5 {
            ball.0.color.set_alpha(0.15);
        } else {
            ball.0.color.set_alpha(1.0);
        }
    }
    if ball.2.immune_timer.just_finished() {
        commands.entity(ball.1).remove::<Immune>();
    }
}
