use bevy::{
    prelude::*,
    text::FontSourceTemplate,
    ui_widgets::{Activate, Button},
};

use crate::{
    GameState, core::game_fonts::fonts::GameFonts, screens::game::ui::score::spawn_score::Score,
};

pub struct RetryPlugin;

impl Plugin for RetryPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Retry), spawn_retry_screen)
            .add_systems(OnExit(GameState::Retry), clean_up_retry);
    }
}

#[derive(Component, FromTemplate)]
struct RetryScreen;

fn spawn_retry_screen(mut commands: Commands, score: Res<Score>) {
    commands.spawn_scene(bsn! {
        Node {
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }
        Children [
            @spawn_modal_window(&score)
        ]
    });
}

fn spawn_modal_window(score: &Score) -> impl Scene {
    bsn! {
        Node {
            padding: UiRect::all(px(30)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            flex_direction: FlexDirection::Column,
            border: UiRect::all(px(1)),
            row_gap: px(15)
        }
        RetryScreen
        BorderColor::all(Color::WHITE)
        Children [
            @game_over()
            --
            @final_score(&score)
            --
            @restart_button()
        ]
    }
}

fn game_over() -> impl Scene {
    let game_over_font = GameFonts::PressStart2P.path();
    bsn! {
        Text("GAME OVER")
        TextFont {
            font: FontSourceTemplate::Handle(game_over_font),
            font_size: px(30)
        }
        TextColor(Color::WHITE)
    }
}

fn final_score(score: &Score) -> impl Scene {
    let final_score = format!("{}", score.0);
    let final_score_font = GameFonts::PressStart2P.path();
    bsn! {
        Text(final_score)
        TextFont {
            font: FontSourceTemplate::Handle(final_score_font),
            font_size: px(35)
        }
        TextColor(Color::WHITE)
    }
}

fn restart_button() -> impl Scene {
    let retry_text_font = GameFonts::PressStart2P.path();
    bsn! {
        Button
        Node {
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(1)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center
            padding: UiRect {top: px(10), bottom: px(10), right: px(25), left: px(25)},
        }
        BorderColor::all(Color::WHITE)
        on(|_activate: On<Activate>, mut next_state: ResMut<NextState<GameState>>| {
            next_state.set(GameState::SplashScreen);
        })
        Children [
            Text("Retry")
            TextFont {
                font: FontSourceTemplate::Handle(retry_text_font),
                font_size: px(15)
            }
            TextColor(Color::WHITE)
        ]
    }
}

fn clean_up_retry(mut commands: Commands, retry_screen: Single<Entity, With<RetryScreen>>) {
    commands.entity(*retry_screen).despawn();
}
