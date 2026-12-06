use bevy::prelude::*;

use crate::screens::game::{enemies::enemies_plugin::EnemyNumber, ui::score::spawn_score::Score};

pub fn increase_enemy_count(score: Res<Score>, mut enemy_count: ResMut<EnemyNumber>) {
    if score.0 >= 10 {
        enemy_count.0 = 3
    } else if score.0 >= 20 {
        enemy_count.0 = 6
    } else if score.0 >= 35 {
        enemy_count.0 = 8
    } else if score.0 >= 50 {
        enemy_count.0 = 10
    }
}
