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

    physics.spawn(
        world,
        Name("Cube".into()),
        Transform2D {
            position: DVec2::new(10.0, 2.5),
            rotation: 0.0,
            scale: Vec2::ONE,
        },
        Mesh::cube_2d(),
        None,
    );

    physics.spawn(
        world,
        Name("Triangle".into()),
        Transform2D {
            position: DVec2::new(-7.5, 2.5),
            rotation: 0.0,
            scale: Vec2::ONE,
        },
        Mesh::triangle_2d(),
        None,
    );

    physics.spawn(
        world,
        Name("Circle".into()),
        Transform2D {
            position: DVec2::new(7.5, 2.5),
            rotation: 0.0,
            scale: Vec2::ONE,
        },
        Mesh::circle_2d(6, 1.0),
        None,
    );
     
    // Static collider
    physics.spawn(
        world,
        Name("Floor".into()),
        Transform2D {
            position: DVec2::new(0.0, -2.5),
            rotation: 0.0,
            scale: Vec2::new(100.0, 1.0),
        },
        Mesh::cube_2d(),
        Some(Physics::fixed(Shape::CUBE)),
    );

    // Can fall
    physics.spawn(
        world,
        Name("Yet Another Cube".into()),
        Transform2D {
            position: DVec2::new(0.0, 5.0),
            rotation: 0.0,
            scale: Vec2::ONE,
        },
        Mesh::cube_2d(),
        Some(Physics::dynamic(Shape::CUBE)),
    );

    physics.spawn(
        world,
        Name("A top cube".into()),
        Transform2D {
            position: DVec2::new(0.0, 7.5),
            rotation: 45.0,
            scale: Vec2::ONE,
        },
        Mesh::cube_2d(),
        Some(Physics::dynamic(Shape::Cube {
            half_extents: DVec2::ONE
        })),
    );

    physics.spawn(
        world,
        Name("Sphere".into()),
        Transform2D {
            position: DVec2::new(2.5, 8.0),
            rotation: 0.0,
            scale: Vec2::ONE,
        },
        Mesh::circle_2d(9, 1.0),
        Some(Physics::dynamic(Shape::Sphere {
            radius: 1.0
        }).restitution(0.8)),
    );

    physics.spawn(
        world,
        Name("Bean".into()),
        Transform2D {
            position: DVec2::new(-2.5, 5.0),
            rotation: 0.0,
            scale: Vec2::ONE,
        },
        Mesh::capsule_2d(6, 1.0, 2.0),
        Some(Physics::dynamic(Shape::Capsule {
            radius: 1.0,
            height: 2.0,
        })),
    );
}
