use bevy::{prelude::*, text::FontSourceTemplate};

use crate::{GameState, core::game_fonts::fonts::GameFonts};

pub struct SplashScreenPlugin;

#[derive(SystemSet, Clone, Debug, Hash, PartialEq, Eq)]
pub struct SplashScreenSet;

impl Plugin for SplashScreenPlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(
            Update,
            SplashScreenSet.run_if(in_state(GameState::SplashScreen)),
        );
        app.add_systems(OnEnter(GameState::SplashScreen), spawn_splash_screen)
            .add_systems(Update, check_key_press.in_set(SplashScreenSet))
            .add_systems(OnExit(GameState::SplashScreen), cleanup_splash_screen);
    }
}

#[derive(Component, FromTemplate)]
struct SplashScreen;

fn spawn_splash_screen(mut commands: Commands) {
    commands.spawn_scene(bsn! {
        Node {
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
        }
        SplashScreen
        Children [
            @paddle()
            --
            Node {
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: px(5)
            }
            Children [
                @splash_title()
                --
                @start_text()
            ]
            --
            @paddle()
            --
            @spawn_controls_text()
        ]
    });
}

fn splash_title() -> impl Scene {
    let splash_title_font = GameFonts::PressStart2P.path();

    bsn! {
        Text("REBOUND")
        TextFont {
            font: FontSourceTemplate::Handle(splash_title_font),
            font_size: px(100),
        }
        TextColor(Color::WHITE)
    }
}

fn start_text() -> impl Scene {
    let start_text_font = GameFonts::PressStart2P.path();

    bsn! {
        Text("PRESS TO START")
        TextFont {
            font: FontSourceTemplate::Handle(start_text_font),
            font_size: px(20),
        }
        TextColor(Color::WHITE)

    }
}

fn paddle() -> impl Scene {
    bsn! {
        Node {
            width: percent(7.5),
            height: percent(30),
        }
        ImageNode {
            image: "paddle.png"
        }
    }
}

fn spawn_controls_text() -> impl Scene {
    let controls_font = GameFonts::PressStart2P.path();
    bsn! {
        Node {
            position_type: PositionType::Absolute,
            bottom: px(50),
            left: px(0),
            right: px(0),
            width: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }
        Children [
            Text("USE ARROW KEYS (← ↑ ↓ →) TO MOVE")
                TextFont {
                    font: FontSourceTemplate::Handle(controls_font),
                    font_size: px(25),
                }
        TextColor(Color::WHITE)
        ]
    }
}

fn check_key_press(keys: Res<ButtonInput<KeyCode>>, mut next_state: ResMut<NextState<GameState>>) {
    if keys.get_just_pressed().next().is_some() {
        next_state.set(GameState::Game);
    }
}

fn cleanup_splash_screen(
    splash_screen: Single<Entity, With<SplashScreen>>,
    mut commands: Commands,
) {
    commands.entity(*splash_screen).despawn();
}
