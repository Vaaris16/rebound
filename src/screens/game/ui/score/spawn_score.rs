use std::time::Duration;

use bevy::{prelude::*, text::FontSourceTemplate};

use crate::core::game_fonts::fonts::GameFonts;

#[derive(Component, FromTemplate)]
pub struct ScoreUi;

pub fn spawn_score(mut commands: Commands) {
    commands.spawn_scene(bsn! {
        Node {
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            padding: UiRect::all(px(10)),
        }
        ScoreUi
        Children [
            @spawn_score_text()
        ]
    });
}

#[derive(Component, FromTemplate)]
pub struct ScoreText;

#[derive(Resource)]
pub struct Score(pub i32);

#[derive(Resource)]
pub struct ScoreTimer(Timer);

impl Default for ScoreTimer {
    fn default() -> Self {
        Self(Timer::new(Duration::from_secs(2), TimerMode::Repeating))
    }
}

impl Default for Score {
    fn default() -> Self {
        Self(0)
    }
}

fn spawn_score_text() -> impl Scene {
    let score_text_font = GameFonts::PressStart2P.path();

    bsn! {
        Text("0")
        TextFont {
            font: FontSourceTemplate::Handle(score_text_font),
            font_size: px(75),
        }
        TextColor(Color::WHITE)
        ScoreText
    }
}

pub fn update_score(
    time: Res<Time>,
    mut score_timer: ResMut<ScoreTimer>,
    mut score_text: Single<&mut Text, With<ScoreText>>,
    mut score: ResMut<Score>,
) {
    score_timer.0.tick(time.delta());
    if score_timer.0.just_finished() {
        score.0 += 1;
    }
    let score_formated = format!("{}", score.0);
    score_text.0 = score_formated;
}
