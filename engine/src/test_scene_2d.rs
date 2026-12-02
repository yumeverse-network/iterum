use bevy_ecs::prelude::*;
use glam::{DVec2, Vec2, Vec3};

use crate::mesh::Mesh;
use crate::nodes::Name;
use crate::d2::physics::{Physics, PhysicsWorld, Shape};
use crate::nodes::shared::sky::GlobalSky;
use crate::transform::Transform2D;

pub fn spawn(world: &mut World, physics: &mut PhysicsWorld) {
    world.spawn((
        Name("Sky".into()),
        GlobalSky {
            sky_top: Vec3::new(0.02, 0.08, 0.22),
            sky_bottom: Vec3::new(0.45, 0.65, 0.95),
        },
    ));

    world.spawn((
        Name("Cube".into()),
        Transform2D {
            position: DVec2::new(0.0, 0.0),
            rotation: 0.0,
            scale: Vec2::ONE,
        },
        Mesh::cube_2d(),
    ));

    world.spawn((
        Name("Triangle".into()),
        Transform2D {
            position: DVec2::new(0.0, 2.5),
            rotation: 0.0,
            scale: Vec2::ONE,
        },
        Mesh::triangle_2d(),
    ));

    world.spawn((
        Name("Circle".into()),
        Transform2D {
            position: DVec2::new(2.5, 2.5),
            rotation: 0.0,
            scale: Vec2::ONE,
        },
        Mesh::circle_2d(6, 1.0),
    ));

    world.spawn((
        Name("Capsule".into()),
        Transform2D {
            position: DVec2::new(-2.5, 1.0),
            rotation: 0.0,
            scale: Vec2::ONE,
        },
        Mesh::capsule_2d(6, 6.0, 1.0),
    ));

    //
    // PHYSICS
    //
    physics.spawn(
        world,
        Name("Another Cube".into()),
        Transform2D {
            position: DVec2::new(0.0, -2.5),
            rotation: 0.0,
            scale: Vec2::new(100.0, 1.0),
        },
        Mesh::cube(),
        Physics::fixed(Shape::CUBE),
    );

    physics.spawn(
        world,
        Name("Yet Another Cube".into()),
        Transform2D {
            position: DVec2::new(0.0, 3.0),
            rotation: 0.0,
            scale: Vec2::ONE,
        },
        Mesh::cube(),
        Physics::dynamic(Shape::CUBE),
    );

    physics.spawn(
        world,
        Name("Sphere".into()),
        Transform2D {
            position: DVec2::new(2.5, 8.0),
            rotation: 0.0,
            scale: Vec2::ONE,
        },
        Mesh::icosphere(3),
        Physics::dynamic(Shape::SPHERE).restitution(0.8),
    );

    physics.spawn(
        world,
        Name("Capsuleee".into()),
        Transform2D {
            position: DVec2::new(-2.5, 5.0),
            rotation: 0.0,
            scale: Vec2::ONE,
        },
        Mesh::capsule(6, 6, 1.0, 2.0),
        Physics::dynamic(Shape::Capsule {
            radius: 1.0,
            height: 2.0,
        }),
    );
}
