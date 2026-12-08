use crate::{
    GameState,
    screens::game::{
        ball::{Ball, Immune, set_ball_immune},
        enemies::enemies_plugin::Enemy,
        game_plugin::GameSet,
        ui::ball_lives::spawn_ball_lives::{BallLifeIndicator, BallLives, decrement_ball_lives},
    },
};
use avian2d::prelude::*;
use bevy::prelude::*;

pub struct CollisionPlugin;

impl Plugin for CollisionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, ball_enemy_collision.in_set(GameSet));
    }
}

fn ball_enemy_collision(
    ball: Query<(), With<Ball>>,
    ball_immune: Single<(Entity, Has<Immune>), With<Ball>>,
    mut ball_lives: ResMut<BallLives>,
    enemies: Query<Entity, With<Enemy>>,
    life_indicators: Query<(Entity, &BallLifeIndicator)>,
    mut collision_events: MessageReader<CollisionStart>,
    mut commands: Commands,
    mut game_state: ResMut<NextState<GameState>>,
) {
    for events in collision_events.read() {
        let e1 = events.collider1;
        let e2 = events.collider2;

        if (enemies.contains(e1) && ball.contains(e2))
            || (enemies.contains(e2) && ball.contains(e1)) && !ball_immune.1
        {
            decrement_ball_lives(
                &mut ball_lives,
                life_indicators,
                &mut commands,
                &mut game_state,
            );
            set_ball_immune(&mut commands, &ball_immune.0);
        }
    }
}
