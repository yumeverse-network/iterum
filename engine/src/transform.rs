use bevy_ecs::prelude::*;
use glam::{DVec3, DVec2, Vec3, Vec2, Quat};
use serde::{Deserialize, Serialize};

#[derive(Component, Clone, Serialize, Deserialize)]
pub struct Transform3D {
    pub position: DVec3,
    pub rotation: Quat,
    pub scale: Vec3,
}

#[derive(Component, Clone, Serialize, Deserialize)]
pub struct Transform2D {
    pub position: DVec2,
    pub rotation: f32,
    pub scale: Vec2,
}

pub trait WorldPosition3DExt {
    fn relative_to(self, origin: glam::DVec3) -> glam::DVec3;
    fn camera_relative_f32(self, camera_position: glam::DVec3) -> glam::Vec3;
}

impl WorldPosition3DExt for glam::DVec3 {
    fn relative_to(self, origin: glam::DVec3) -> glam::DVec3 {
        self - origin
    }

    fn camera_relative_f32(self, camera_position: glam::DVec3) -> glam::Vec3 {
        self.relative_to(camera_position).as_vec3()
    }
}

pub trait WorldPosition2DExt {
    fn relative_to(self, origin: glam::DVec2) -> glam::DVec2;
    fn camera_relative_f32(self, camera_position: glam::DVec2) -> glam::Vec2;
}

impl WorldPosition2DExt for glam::DVec2 {
    fn relative_to(self, origin: glam::DVec2) -> glam::DVec2 {
        self - origin
    }

    fn camera_relative_f32(self, camera_position: glam::DVec2) -> glam::Vec2 {
        self.relative_to(camera_position).as_vec2()
    }
}
