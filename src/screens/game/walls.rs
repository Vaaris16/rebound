use avian2d::prelude::*;
use bevy::prelude::*;

#[derive(Component, FromTemplate)]
pub struct Wall;

pub fn spawn_top_wall(window: &Window) -> impl Scene {
    let w_width = window.width();
    let w_height = window.height() / 2.;
    bsn! {
        Collider::rectangle(w_width, 10.)
        RigidBody::Static
        Transform::from_xyz(0., w_height, 10.)
        Wall
    }
}

pub fn spawn_bottom_wall(window: &Window) -> impl Scene {
    let w_width = window.width();
    let w_height = window.height() / 2.;
    bsn! {
        Collider::rectangle(w_width, 10.)
        RigidBody::Static
        Transform::from_xyz(0., -w_height, 10.)
        Wall
    }
}

pub fn resize_walls(window: Single<&Window>, walls: Query<&mut Collider, With<Wall>>) {
    let width = window.width() / 2.;
    for mut wall in walls {
        *wall = Collider::rectangle(width, 10.);
    }
}
