use bevy_ecs::prelude::*;
use glam::{DVec3, Quat, Vec3};

use crate::mesh::Mesh;
use crate::nodes::Name;
use crate::d3::physics::{Physics, PhysicsWorld, Shape};
use crate::nodes::shared::sky::GlobalSky;
use crate::transform::Transform3D;

pub fn spawn(world: &mut World, physics: &mut PhysicsWorld) {
    world.spawn((
        Name("Sky".into()),
        GlobalSky {
            sky_top: Vec3::new(0.02, 0.08, 0.22),
            sky_bottom: Vec3::new(0.45, 0.65, 0.95),
        },
    ));
    /*world.spawn(GlobalSky {
        sky_top: Vec3::ZERO,
        sky_bottom: Vec3::ZERO,
    });*/

    // Spawn planet
    physics.spawn(
        world,
        Name("Planet".into()),
        Transform3D {
            position: DVec3::new(0.0, 0.0, -1.0e9),
            rotation: Quat::IDENTITY,
            scale: Vec3::splat(6.96e8),
        },
        Mesh::icosphere(3),
        None,
    );

    // Spawn star /& sun
    physics.spawn(
        world,
        Name("Star Sphere".into()),
        Transform3D {
            position: DVec3::new(-2.0e9, 1.0e2, -1.0e7),
            rotation: Quat::IDENTITY,
            scale: Vec3::splat(6.96e8),
        },
        Mesh::icosphere(3),
        None,
    );
    physics.spawn(
        world,
        Name("Another Star Sphere".into()),
        Transform3D {
            position: DVec3::new(2.0e9, 1.0e9, 1.0e9),
            rotation: Quat::IDENTITY,
            scale: Vec3::splat(4.0e8),
        },
        Mesh::icosphere(3),
        None,
    );

    physics.spawn(
        world,
        Name("Cube".into()),
        Transform3D {
            position: DVec3::new(0.0, 0.0, -10.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        },
        Mesh::cube(),
        None,
    );

    physics.spawn(
        world,
        Name("Icosphere".into()),
        Transform3D {
            position: DVec3::new(2.5, 0.0, -10.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        },
        Mesh::icosphere(3),
        None,
    );

    physics.spawn(
        world,
        Name("Plane".into()),
        Transform3D {
            position: DVec3::new(5.0, 0.0, -10.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        },
        Mesh::plane(),
        None,
    );

    physics.spawn(
        world,
        Name("Triangle".into()),
        Transform3D {
            position: DVec3::new(0.0, 2.5, -10.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        },
        Mesh::triangle(),
        None,
    );

    physics.spawn(
        world,
        Name("Circle".into()),
        Transform3D {
            position: DVec3::new(2.5, 2.5, -10.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        },
        Mesh::circle(6, 1.0),
        None,
    );

    physics.spawn(
        world,
        Name("Cylinder".into()),
        Transform3D {
            position: DVec3::new(5.0, 2.5, -10.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        },
        Mesh::cylinder(6, 1.0, 1.0),
        None,
    );

    physics.spawn(
        world,
        Name("Tube".into()),
        Transform3D {
            position: DVec3::new(0.0, 5.0, -10.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        },
        Mesh::tube(6, 1.0, 1.0, 0.2),
        None,
    );

    physics.spawn(
        world,
        Name("Disc".into()),
        Transform3D {
            position: DVec3::new(2.5, 5.0, -10.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        },
        Mesh::disc(6, 1.0),
        None,
    );

    physics.spawn(
        world,
        Name("Cone".into()),
        Transform3D {
            position: DVec3::new(5.0, 5.0, -10.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        },
        Mesh::cone(6, 1.0),
        None,
    );

    physics.spawn(
        world,
        Name("Prism".into()),
        Transform3D {
            position: DVec3::new(0.0, 7.5, -10.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        },
        Mesh::prism(1.0),
        None,
    );

    physics.spawn(
        world,
        Name("Pyramid".into()),
        Transform3D {
            position: DVec3::new(2.5, 7.5, -10.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        },
        Mesh::pyramid(),
        None,
    );

    physics.spawn(
        world,
        Name("UV Sphere".into()),
        Transform3D {
            position: DVec3::new(5.0, 7.5, -10.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        },
        Mesh::uv_sphere(6, 6, 1.0),
        None,
    );

    physics.spawn(
        world,
        Name("Hemisphere".into()),
        Transform3D {
            position: DVec3::new(0.0, 10.0, -10.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        },
        Mesh::hemisphere(6, 6, 1.0),
        None,
    );

    physics.spawn(
        world,
        Name("Capsule".into()),
        Transform3D {
            position: DVec3::new(-2.5, 1.0, -10.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        },
        Mesh::capsule(6, 6, 1.0, 2.0),
        None,
    );

    physics.spawn(
        world,
        Name("Another Cube".into()),
        Transform3D {
            position: DVec3::new(0.0, -2.5, 0.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::new(100.0, 1.0, 100.0),
        },
        Mesh::cube(),
        None,
    );

    physics.spawn(
        world,
        Name("Another Cube".into()),
        Transform3D {
            position: DVec3::new(0.0, -2.5, 0.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::new(100.0, 1.0, 100.0),
        },
        Mesh::cube(),
        Some(Physics::fixed(Shape::CUBE)),
    );

    physics.spawn(
        world,
        Name("Yet Another Cube".into()),
        Transform3D {
            position: DVec3::new(0.0, 3.0, -10.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        },
        Mesh::cube(),
        Some(Physics::dynamic(Shape::CUBE)),
    );

    physics.spawn(
        world,
        Name("Sphere".into()),
        Transform3D {
            position: DVec3::new(2.5, 8.0, -10.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        },
        Mesh::icosphere(3),
        Some(Physics::dynamic(Shape::SPHERE).restitution(0.8)),
    );

    physics.spawn(
        world,
        Name("Capsuleee".into()),
        Transform3D {
            position: DVec3::new(-2.5, 5.0, -10.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        },
        Mesh::capsule(6, 6, 1.0, 2.0),
        Some(Physics::dynamic(Shape::Capsule {
            radius: 1.0,
            height: 2.0,
        })),
    );
    physics.spawn(
        world,
        Name("Cone".into()),
        Transform3D {
            position: DVec3::new(5.0, 5.0, -10.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        },
        Mesh::cone(6, 1.0),
        Some(Physics::dynamic(Shape::Cone { radius: 1.0 })),
    );
    physics.spawn(
        world,
        Name("Rolling Cylinder".into()),
        Transform3D {
            position: DVec3::new(5.0, 10.0, -10.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        },
        Mesh::cylinder(6, 1.0, 1.0),
        Some(Physics::dynamic(Shape::Cylinder {
            radius: 1.0,
            half_depth: 1.0,
        })),
    );

    physics.spawn(
        world,
        Name("Convex Hull".into()),
        Transform3D {
            position: DVec3::new(0.0, 8.0, -10.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::splat(0.5),
        },
        Mesh::pyramid(),
        Some(Physics::dynamic(Shape::ConvexHull)),
    );
}
