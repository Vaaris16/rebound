use avian2d::{PhysicsPlugins, debug_render::PhysicsDebugPlugin};
use bevy::prelude::*;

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
        .add_plugins((DefaultPlugins, CorePlugin, ScreensPlugin))
        .add_plugins((PhysicsPlugins::default(), PhysicsDebugPlugin::default()))
        .init_state::<GameState>()
        .run();
}
