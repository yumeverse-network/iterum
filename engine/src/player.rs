use bevy_ecs::prelude::*;
use glam::{DVec3, DVec2, Vec3, Vec2, Quat};

#[derive(Component)]
pub struct Player3D {
    pub position: DVec3,
    pub velocity: DVec3,
    pub _size: Vec3,
    pub _rotation: Quat,
}

impl Player3D {
    pub fn new() -> Self {
        Self {
            position: DVec3::ZERO,
            velocity: DVec3::ZERO,
            _size: Vec3::new(32.0, 32.0, 32.0),
            _rotation: Quat::IDENTITY,
        }
    }

    pub fn update(&mut self, dt: f64) {
        self.position += self.velocity * dt;
    }
}

#[derive(Component)]
pub struct Player2D {
    pub position: DVec2,
    pub velocity: DVec2,
    pub _size: Vec2,
    pub _rotation: Quat,
}

impl Player2D {
    pub fn new() -> Self {
        Self {
            position: DVec2::ZERO,
            velocity: DVec2::ZERO,
            _size: Vec2::new(32.0, 32.0),
            _rotation: Quat::IDENTITY,
        }
    }

    pub fn update(&mut self, dt: f64) {
        self.position += self.velocity * dt;
    }
}
