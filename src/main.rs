use avian2d::{PhysicsPlugins, debug_render::PhysicsDebugPlugin};
use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};

use crate::{core::core_plugin::CorePlugin, screens::screens_plugin::ScreensPlugin};

mod core;
mod screens;

#[derive(States, Debug, Clone, Hash, Default, PartialEq, Eq)]
pub enum GameState {
    #[default]
    SplashScreen,
    Game,
    Retry,
}

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            CorePlugin,
            ScreensPlugin,
            PhysicsPlugins::default(),
        ))
        .add_systems(Update, screenshot_on_spacebar)
        .init_state::<GameState>()
        .run();
}

fn screenshot_on_spacebar(
    mut commands: Commands,
    input: Res<ButtonInput<KeyCode>>,
    mut counter: Local<u32>,
) {
    if input.just_pressed(KeyCode::Space) {
        let path = format!("./screenshot-{}.png", *counter);
        *counter += 1;
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
    }
}
