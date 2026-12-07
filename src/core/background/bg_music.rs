use bevy::prelude::*;

pub fn bg_music(mut commands: Commands) {
    commands.spawn_scene(bsn! {
        AudioPlayer("background_music.mp3")
        PlaybackSettings::LOOP
    });
}
