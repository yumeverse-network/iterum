use bevy_ecs::prelude::*;
use glam::{DVec2, DVec3, Quat, Vec2, Vec3};

#[derive(Component)]
pub struct EditorCamera3D {
    pub position: DVec3,
    pub velocity: DVec3,
    pub _size: Vec3,
    pub _rotation: Quat,
}

impl EditorCamera3D {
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
pub struct EditorCamera2D {
    pub position: DVec2,
    pub velocity: DVec2,
    pub _size: Vec2,
    pub _rotation: Quat,
}

impl EditorCamera2D {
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
