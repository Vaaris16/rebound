use avian2d::{
    collision::{
        collider::{Collider, Sensor},
        collision_events::CollisionEventsEnabled,
    },
    dynamics::rigid_body::RigidBody,
};
use bevy::prelude::*;
use rand::RngExt;

use crate::screens::game::game_plugin::GameSet;

#[derive(Resource)]
pub struct EnemyNumber(pub usize);

impl Default for EnemyNumber {
    fn default() -> Self {
        Self(2)
    }
}

pub struct EnemiesPlugin;

impl Plugin for EnemiesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (manage_enemies, move_enemies, despawn_enemies).in_set(GameSet),
        )
        .insert_resource(EnemyNumber::default());
    }
}

#[derive(Component, Default, Clone, Copy)]
pub struct Enemy {
    pos: Vec3,
    vel: f32,
}

impl Enemy {
    fn new(window: &Window) -> Self {
        Self {
            pos: Enemy::rand_pos(window),
            vel: Enemy::rand_vel(),
        }
    }

    fn rand_pos(window: &Window) -> Vec3 {
        let mut rng = rand::rng();
        Vec3::new(
            rng.random_range(-window.width() / 2.0..window.width() / 2.),
            window.height() / 2.,
            10.,
        )
    }

    fn rand_vel() -> f32 {
        let mut rng = rand::rng();
        rng.random_range(1.0..5.)
    }
}

fn manage_enemies(
    mut commands: Commands,
    window: Single<&Window>,
    enemies: Query<(), With<Enemy>>,
    enemy_num: Res<EnemyNumber>,
) {
    if enemies.count() <= enemy_num.0 {
        spawn_enemy(&mut commands, &window);
    }
}

fn spawn_enemy(commands: &mut Commands, window: &Window) {
    let enemy = Enemy::new(window);
    commands.spawn_scene(bsn! {
        Sprite {
            image: "enemy.png",
            custom_size: Vec2::splat(25.)
        }
        enemy
        Transform::from_xyz(enemy.pos.x, enemy.pos.y, enemy.pos.z)
        RigidBody::Kinematic
        Collider::triangle(
            Vec2::new(0., 12.5),
            Vec2::new(-12.5, -12.5),
            Vec2::new(12.5, -12.5),
        )
        Sensor
        CollisionEventsEnabled
    });
}

fn move_enemies(enemies: Query<(&mut Transform, &Enemy), With<Enemy>>) {
    for (mut enemy_trans, enemy) in enemies {
        enemy_trans.translation.y -= enemy.vel;
    }
}

fn despawn_enemies(
    mut commands: Commands,
    window: Single<&Window>,
    enemies: Query<(Entity, &Transform), With<Enemy>>,
) {
    for (enemy_entity, enemy_transform) in enemies {
        if enemy_transform.translation.y <= -window.height() / 2. {
            commands.entity(enemy_entity).despawn();
        }
    }
}
