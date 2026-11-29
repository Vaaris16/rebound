use bevy::prelude::*;

pub fn set_bg_color(mut clear_color: ResMut<ClearColor>) {
    clear_color.0 = Color::BLACK;
}
