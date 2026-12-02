use avian2d::prelude::*;
use bevy::prelude::*;

pub fn spawn_top_wall(window: &Window) -> impl Scene {
    let w_width = window.width();
    let w_height = window.height() / 2.;
    println!("done1");
    bsn! {
        Collider::rectangle(w_width, 100.)
        RigidBody::Static
        Transform::from_xyz(0., w_height, 10.)
    }
}

pub fn spawn_bottom_wall(window: &Window) -> impl Scene {
    let w_width = window.width();
    let w_height = window.height() / 2.;
    println!("done2");
    bsn! {
        Collider::rectangle(w_width, 100.)
        RigidBody::Static
        Transform::from_xyz(0., -w_height, 10.)
    }
}
