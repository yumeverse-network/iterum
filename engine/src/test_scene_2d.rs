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
    
    // Spawn planet
    world.spawn((
        Name("Planet".into()),
        Transform2D {
            position: DVec2::new(0.0, 0.0),
            rotation: 0.0,
            scale: Vec2::splat(0.5),
        },
        Mesh::icosphere(3), // 9
    ));

    world.spawn((
        Name("Cube".into()),
        Transform2D {
            position: DVec2::new(0.0, 0.0),
            rotation: 0.0,
            scale: Vec2::ONE,
        },
        Mesh::cube(),
    ));

    world.spawn((
        Name("Icosphere".into()),
        Transform2D {
            position: DVec2::new(2.5, 0.0),
            rotation: 0.0,
            scale: Vec2::ONE,
        },
        Mesh::icosphere(3),
    ));

    world.spawn((
        Name("Plane".into()),
        Transform2D {
            position: DVec2::new(5.0, 0.0),
            rotation: 0.0,
            scale: Vec2::ONE,
        },
        Mesh::plane(),
    ));

    world.spawn((
        Name("Triangle".into()),
        Transform2D {
            position: DVec2::new(0.0, 2.5),
            rotation: 0.0,
            scale: Vec2::ONE,
        },
        Mesh::triangle(),
    ));

    world.spawn((
        Name("Circle".into()),
        Transform2D {
            position: DVec2::new(2.5, 2.5),
            rotation: 0.0,
            scale: Vec2::ONE,
        },
        Mesh::circle(6, 1.0),
    ));

    world.spawn((
        Name("Cylinder".into()),
        Transform2D {
            position: DVec2::new(5.0, 2.5),
            rotation: 0.0,
            scale: Vec2::ONE,
        },
        Mesh::cylinder(6, 1.0, 1.0),
    ));

    world.spawn((
        Name("Tube".into()),
        Transform2D {
            position: DVec2::new(0.0, 5.0),
            rotation: 0.0,
            scale: Vec2::ONE,
        },
        Mesh::tube(6, 1.0, 1.0, 0.2),
    ));

    world.spawn((
        Name("Disc".into()),
        Transform2D {
            position: DVec2::new(2.5, 5.0),
            rotation: 0.0,
            scale: Vec2::ONE,
        },
        Mesh::disc(6, 1.0),
    ));

    world.spawn((
        Name("Cone".into()),
        Transform2D {
            position: DVec2::new(5.0, 5.0),
            rotation: 0.0,
            scale: Vec2::ONE,
        },
        Mesh::cone(6, 1.0),
    ));

    world.spawn((
        Name("Prism".into()),
        Transform2D {
            position: DVec2::new(0.0, 7.5),
            rotation: 0.0,
            scale: Vec2::ONE,
        },
        Mesh::prism(1.0),
    ));

    world.spawn((
        Name("Pyramid".into()),
        Transform2D {
            position: DVec2::new(2.5, 7.5),
            rotation: 0.0,
            scale: Vec2::ONE,
        },
        Mesh::pyramid(),
    ));

    world.spawn((
        Name("UV Sphere".into()),
        Transform2D {
            position: DVec2::new(5.0, 7.5),
            rotation: 0.0,
            scale: Vec2::ONE,
        },
        Mesh::uv_sphere(6, 6, 1.0),
    ));

    world.spawn((
        Name("Hemisphere".into()),
        Transform2D {
            position: DVec2::new(0.0, 10.0),
            rotation: 0.0,
            scale: Vec2::ONE,
        },
        Mesh::hemisphere(6, 6, 1.0),
    ));

    world.spawn((
        Name("Capsule".into()),
        Transform2D {
            position: DVec2::new(-2.5, 1.0),
            rotation: 0.0,
            scale: Vec2::ONE,
        },
        Mesh::capsule(6, 6, 1.0, 2.0),
    ));

    world.spawn((
        Name("Another Cube".into()),
        Transform2D {
            position: DVec2::new(0.0, -2.5),
            rotation: 0.0,
            scale: Vec2::new(100.0, 1.0),
        },
        Mesh::cube(),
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
