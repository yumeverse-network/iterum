use bevy_ecs::component::Component;

pub mod d3;

#[derive(Component)]
pub struct Name(pub String);