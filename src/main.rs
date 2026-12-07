use avian2d::PhysicsPlugins;
use bevy::{asset::AssetMetaCheck, prelude::*, window::WindowMode};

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
            DefaultPlugins
                .set(AssetPlugin {
                    meta_check: AssetMetaCheck::Never,
                    ..Default::default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        mode: WindowMode::BorderlessFullscreen(MonitorSelection::Current),
                        ..Default::default()
                    }),
                    ..Default::default()
                }),
            CorePlugin,
            ScreensPlugin,
            PhysicsPlugins::default(),
        ))
        .init_state::<GameState>()
        .run();
}
