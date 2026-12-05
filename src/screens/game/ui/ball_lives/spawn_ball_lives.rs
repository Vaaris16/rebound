use bevy::prelude::*;

use crate::GameState;

#[derive(Resource)]
pub struct BallLives(pub i32);

impl Default for BallLives {
    fn default() -> Self {
        Self(3)
    }
}

#[derive(Component, FromTemplate)]
pub struct BallLivesUi;

#[derive(Component, FromTemplate)]
pub struct BallLifeIndicator {
    index: i32,
}

pub fn spawn_ball_lives(mut commands: Commands) {
    commands.spawn_scene(bsn! {
        BallLivesUi
        Node {
            position_type: PositionType::Absolute,
            top: px(20),
            right: px(30),
            column_gap: px(15),
            flex_direction: FlexDirection::Row,
        }

        Children [
            ImageNode {
                image: "ball.png"
            }
            BallLifeIndicator { index: 1 }
            Node {
                width: px(40),
                height: px(40),
            }
            --
            ImageNode {
               image: "ball.png"
            }
            BallLifeIndicator { index: 2 }
            Node {
                width: px(40),
                height: px(40),
            }
            --
            ImageNode {
                image: "ball.png"
            }
            BallLifeIndicator { index: 3 }
            Node {
                width: px(40),
                height: px(40),
            }
        ]
    });
}

pub fn decrement_ball_lives(
    ball_lives: &mut BallLives,
    life_indicators: Query<(Entity, &BallLifeIndicator)>,
    commands: &mut Commands,
    game_state: &mut NextState<GameState>,
) {
    ball_lives.0 -= 1;

    if ball_lives.0 <= 0 {
        game_state.set(GameState::Retry);
    }

    for (entity, indicator) in &life_indicators {
        if indicator.index > ball_lives.0 {
            commands.entity(entity).despawn();
        }
    }
}
