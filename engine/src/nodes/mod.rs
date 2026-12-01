use bevy_ecs::component::Component;

pub mod d3;
pub mod d2;
pub mod shared;

#[derive(Component)]
pub struct Name(pub String);