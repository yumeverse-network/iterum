use glam::DVec2;

use crate::editor_camera::EditorCamera2D;

pub struct Camera {
    pub position: DVec2,
    pub rotation: f32,
    pub zoom: f32,
    pub near: f32,
    pub far: f32,
}

impl Camera {
    pub fn new() -> Self {
        Self {
            position: DVec2::ZERO,
            rotation: 0.0,
            zoom: 1.0,
            near: -1.0,
            far: 1.0,
        }
    }

    pub fn follow(&mut self, target: &EditorCamera2D) {
        self.position = target.position;
    }

    pub fn rotate(&mut self, angle: f32) {
        self.rotation += angle;
    }
}
