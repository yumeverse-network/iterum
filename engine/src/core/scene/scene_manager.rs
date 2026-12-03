use crate::{
    Camera, Engine, PhysicsWorld, core::scene::{self, SceneType, scene_loader}, d2::{camera::Camera as Camera2D, physics::PhysicsWorld as PhysicsWorld2D}, d3::{camera::Camera as Camera3D, physics::PhysicsWorld as PhysicsWorld3D},
};

pub fn load(engine: &mut Engine, path: &str) -> Result<(), String> {
    unload(engine);

    let scene = scene::load_scene_file(path)
        .map_err(|e| e.to_string())?;

    match scene.r#type {
        SceneType::D2 => {
            let mut physics = PhysicsWorld2D::new();

            scene_loader::load_scene_2d(
                &scene,
                &mut engine.world,
                &mut physics,
            )?;

            engine.physics_world = crate::PhysicsWorld::TwoD(physics);
        }
        SceneType::D3 => {
            let mut physics = PhysicsWorld3D::new();

            scene_loader::load_scene_3d(
                &scene,
                &mut engine.world,
                &mut physics,
            )?;

            engine.physics_world = crate::PhysicsWorld::ThreeD(physics);
        }
    }

    engine.logger
        .log_system(&format!("{} actors present", engine.world.entities().len()));

    Ok(())
}

pub fn unload(engine: &mut Engine) {
    engine.world.clear_entities();

    engine.physics_world = match &engine.physics_world {
        PhysicsWorld::TwoD(_) => PhysicsWorld::TwoD(PhysicsWorld2D::new()),
        PhysicsWorld::ThreeD(_) => PhysicsWorld::ThreeD(PhysicsWorld3D::new()),
    };

    engine.physics_accumulator = 0.0;
    engine._on_update = None;
    engine._on_fixed_update = None;

    engine.camera = match &engine.camera {
        Camera::TwoD(_) => Camera::TwoD(Camera2D::new()),
        Camera::ThreeD(_) => Camera::ThreeD(Camera3D::new()),
    }
}