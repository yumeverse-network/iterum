pub mod asset_manager;
pub mod audio;
pub mod audio_manager;
pub mod core;
pub mod d2;
pub mod d3;
pub mod editor_camera;
pub mod emath;
pub mod fps;
pub mod fs_utils;
pub mod input;
pub mod mesh;
pub mod nodes;
pub mod profiler;
pub mod transform;

pub mod test_scene;
pub mod test_scene_2d;

use crate::d2::camera::Camera as Camera2D;
use crate::d2::physics::PhysicsWorld as PhysicsWorld2D;
use crate::d2::physics::{FIXED_DT as FIXED_DT_2D, sync_transforms as sync_transforms_2d};

use crate::d3::camera::Camera as Camera3D;
use crate::d3::physics::PhysicsWorld as PhysicsWorld3D;
use crate::d3::physics::{FIXED_DT as FIXED_DT_3D, sync_transforms as sync_transforms_3d};

use bevy_ecs::world::World;
use std::time::{Duration, Instant};

pub use crate::core::console::Console;

use glam::{DVec2, DVec3};

pub enum FrameLimit {
    _Unlimited,
    _Capped(u32),
}

pub enum Camera {
    TwoD(Camera2D),
    ThreeD(Camera3D),
}

pub enum PhysicsWorld {
    TwoD(PhysicsWorld2D),
    ThreeD(PhysicsWorld3D),
}

pub struct Engine {
    running: bool,
    pub camera: Camera,
    pub frame_limit: FrameLimit,
    pub delta_time: Duration,
    last_frame: Instant,
    next_frame: Instant,
    pub _on_update: Option<Box<dyn FnMut()>>,
    pub _on_fixed_update: Option<Box<dyn FnMut()>>,
    logger: Console,

    // Profiler
    ram: u64,
    vram: Option<u64>,

    // ECS
    pub world: World,

    // Physics
    pub physics_world: PhysicsWorld,
    physics_accumulator: f64,
}

impl Engine {
    pub fn new(is_2d: bool) -> Self {
        let camera = if is_2d {
            let mut camera = Camera2D::new();
            camera.position = DVec2::new(0.0, 0.0);
            Camera::TwoD(camera)
        } else {
            let mut camera = Camera3D::new();
            camera.position = DVec3::new(2.0, 3.0, 5.0);
            Camera::ThreeD(camera)
        };

        Engine {
            running: true,
            camera,
            world: World::new(),
            frame_limit: FrameLimit::_Capped(60),
            delta_time: Duration::ZERO,
            last_frame: Instant::now(),
            next_frame: Instant::now(),
            _on_update: None,
            _on_fixed_update: None,
            logger: Console::new(),
            physics_world: if is_2d {
                PhysicsWorld::TwoD(PhysicsWorld2D::new())
            } else {
                PhysicsWorld::ThreeD(PhysicsWorld3D::new())
            },
            physics_accumulator: 0.0,
            #[cfg(target_os = "macos")]
            ram: profiler::get_unified_usage().unwrap_or(0),
            #[cfg(target_os = "macos")]
            vram: None,
            #[cfg(not(target_os = "macos"))]
            ram: profiler::get_ram_usage().unwrap(),
            #[cfg(not(target_os = "macos"))]
            vram: profiler::get_vram_usage().unwrap(),
        }
    }

    pub fn init(&self) {
        let ver = option_env!("CARGO_PKG_VERSION").unwrap_or("Unknown");

        self.logger.log_system("-+ Iterum Engine +-");
        self.logger.log_system(format!("Version: {}", ver));
        self.logger.break_line();
    }

    pub fn set_transform2d(
        &mut self,
        entity: bevy_ecs::entity::Entity,
        transform: crate::transform::Transform2D,
    ) {
        if let Some(mut current) = self.world.get_mut::<crate::transform::Transform2D>(entity) {
            *current = transform.clone();
        } else {
            return;
        }

        let Some(body_handle) = self
            .world
            .get::<crate::d2::physics::PhysicsBody>(entity)
            .map(|body| body.0)
        else {
            return;
        };

        if let PhysicsWorld::TwoD(physics) = &mut self.physics_world {
            if let Some(body) = physics.bodies.get_mut(body_handle) {
                body.set_translation(transform.position, true);
                body.set_rotation(
                    rapier2d_f64::math::Rot2::new(transform.rotation as f64),
                    true,
                );
            }
        }
    }
    pub fn set_transform3d(
        &mut self,
        entity: bevy_ecs::entity::Entity,
        transform: crate::transform::Transform3D,
    ) {
        if let Some(mut current) = self.world.get_mut::<crate::transform::Transform3D>(entity) {
            *current = transform.clone();
        } else {
            return;
        }

        let Some(body_handle) = self
            .world
            .get::<crate::d3::physics::PhysicsBody>(entity)
            .map(|body| body.0)
        else {
            return;
        };

        if let PhysicsWorld::ThreeD(physics) = &mut self.physics_world {
            if let Some(body) = physics.bodies.get_mut(body_handle) {
                body.set_translation(transform.position, true);
                body.set_rotation(transform.rotation.as_dquat(), true);
            }
        }
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn quit(&mut self) {
        self.logger.log_system("Exiting...");
        self.running = false;
    }

    pub fn update(&mut self) {
        if let Some(ref mut callback) = self._on_update {
            callback();
        }

        // Once a second update
        let (tx, _) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            loop {
                #[cfg(target_os = "macos")]
                let ram = profiler::get_unified_usage().unwrap_or(0);

                #[cfg(not(target_os = "macos"))]
                let ram = profiler::get_ram_usage().unwrap_or(0);

                #[cfg(not(target_os = "macos"))]
                let vram = profiler::get_vram_usage().ok();

                #[cfg(target_os = "macos")]
                let vram: Option<u64> = None;

                if tx.send((ram, vram)).is_err() {
                    break;
                }

                std::thread::sleep(Duration::from_secs(1));
            }
        });
    }

    fn step_physics(&mut self) {
        const MAX_STEPS: u32 = 5; // avoids the "spiral of death" after a lag spike

        let fixed_dt = match &self.physics_world {
            PhysicsWorld::TwoD(_) => FIXED_DT_2D,
            PhysicsWorld::ThreeD(_) => FIXED_DT_3D,
        };

        self.physics_accumulator += self.get_delta();

        let mut steps = 0;
        while self.physics_accumulator >= fixed_dt && steps < MAX_STEPS {
            if let Some(ref mut callback) = self._on_fixed_update {
                callback();
            }

            match &mut self.physics_world {
                PhysicsWorld::TwoD(physics) => physics.step(),
                PhysicsWorld::ThreeD(physics) => physics.step(),
            }
            self.physics_accumulator -= fixed_dt;
            steps += 1;
        }
        if steps == MAX_STEPS {
            self.physics_accumulator = 0.0;
        }

        match &self.physics_world {
            PhysicsWorld::TwoD(physics) => {
                sync_transforms_2d(&mut self.world, physics);
            }
            PhysicsWorld::ThreeD(physics) => {
                sync_transforms_3d(&mut self.world, physics);
            }
        }
    }

    pub fn _fixed_update(&mut self) {
        if let Some(ref mut callback) = self._on_fixed_update {
            callback();
        }
    }

    pub fn update_delta(&mut self) {
        let now = Instant::now();
        let dt = now - self.last_frame;
        self.delta_time = dt.min(Duration::from_secs_f64(0.1));
        self.last_frame = now;

        self.step_physics();
    }

    pub fn get_delta(&self) -> f64 {
        self.delta_time.as_secs_f64()
    }

    pub fn get_ram_usage(&self) -> u64 {
        self.ram
    }

    pub fn get_vram_usage(&self) -> Option<u64> {
        self.vram
    }

    pub fn limit_fps(&mut self) {
        match self.frame_limit {
            FrameLimit::_Unlimited | FrameLimit::_Capped(0) => {}

            FrameLimit::_Capped(fps) => {
                let frame_duration = Duration::from_secs_f64(1.0 / fps as f64);

                self.next_frame += frame_duration;

                while Instant::now() < self.next_frame {
                    let remaining = self.next_frame - Instant::now();

                    if remaining > Duration::from_millis(2) {
                        std::thread::sleep(remaining - Duration::from_millis(1));
                    } else {
                        std::hint::spin_loop();
                    }
                }

                if Instant::now() > self.next_frame + frame_duration {
                    self.next_frame = Instant::now();
                }
            }
        }
    }

    pub fn load_image(&self, bytes: &[u8]) -> (u32, u32, Vec<u8>) {
        let img = image::load_from_memory(bytes).unwrap().to_rgba8();
        (img.width(), img.height(), img.into_raw())
    }
}
