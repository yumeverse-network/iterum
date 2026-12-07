use bevy_ecs::world::World;

use crate::{
    core::scene::{ComponentType, PhysicsSettings, PhysicsShape, PhysicsType, Scene},
    d2::physics::{Physics as Physics2D, PhysicsWorld as PhysicsWorld2D, Shape as Shape2D},
    d3::physics::{Physics as Physics3D, PhysicsWorld as PhysicsWorld3D, Shape as Shape3D},
    mesh::Mesh,
    nodes::Name,
};

pub fn load_scene_2d(
    scene: &Scene,
    world: &mut World,
    physics: &mut PhysicsWorld2D,
) -> Result<(), String> {
    for object in &scene.objects {
        if !object.enabled {
            // Replace later
            continue;
        }

        let Some(transform) = &object.transform2d else {
            continue;
        };

        let mesh = object.components.iter().find_map(|component| {
            match (&component.r#type, component.path.as_str()) {
                (ComponentType::Mesh, "default/cube") => Some(Mesh::cube_2d()),
                (ComponentType::Mesh, "default/triangle") => Some(Mesh::triangle_2d()),
                (ComponentType::Mesh, "default/circle") => {
                    let settings = component.settings.as_ref();

                    Some(Mesh::circle_2d(
                        settings.and_then(|s| s.segments).unwrap_or(32),
                        settings.and_then(|s| s.radius).unwrap_or(1.0),
                    ))
                }
                (ComponentType::Mesh, "default/capsule") => {
                    let settings = component.settings.as_ref();

                    Some(Mesh::capsule_2d(
                        settings.and_then(|s| s.segments).unwrap_or(32),
                        settings.and_then(|s| s.radius).unwrap_or(1.0),
                        settings.and_then(|s| s.height).unwrap_or(2.0),
                    ))
                }
                _ => None,
            }
        });

        let name = Name(object.name.clone());

        let shape = get_shape_2d(object.physics_settings.as_ref());
        let body = if object.collidable {
            match object.physics {
                PhysicsType::Static => Some(Physics2D::fixed(shape)),
                PhysicsType::Dynamic => Some(Physics2D::dynamic(shape)),
                PhysicsType::None => None,
            }
        } else {
            None
        };

        if let Some(mesh) = mesh {
            physics.spawn(world, name, transform.clone(), mesh, body);
        } else {
            world.spawn((name, transform.clone()));
        }

        // TODO: script loading, model loading, prefab loading
    }

    Ok(())
}


pub fn load_scene_3d(
    scene: &Scene,
    world: &mut World,
    physics: &mut PhysicsWorld3D,
) -> Result<(), String> {
    for object in &scene.objects {
        if !object.enabled {
            continue;
        }

        let Some(transform) = &object.transform3d else {
            continue;
        };

        let mesh = object.components.iter().find_map(|component| {
            let settings = component.settings.as_ref();

            match (&component.r#type, component.path.as_str()) {
                (ComponentType::Mesh, "default/cube") => Some(Mesh::cube()),
                (ComponentType::Mesh, "default/icosphere") => {
                    Some(Mesh::icosphere(
                        settings.and_then(|s| s.segments).unwrap_or(16),
                    ))
                }
                (ComponentType::Mesh, "default/plane") => Some(Mesh::plane()),
                (ComponentType::Mesh, "default/triangle") => Some(Mesh::triangle()),
                (ComponentType::Mesh, "default/circle") => Some(Mesh::circle(
                    settings.and_then(|s| s.segments).unwrap_or(32),
                    settings.and_then(|s| s.radius).unwrap_or(1.0),
                )),
                (ComponentType::Mesh, "default/cylinder") => Some(Mesh::cylinder(
                    settings.and_then(|s| s.segments).unwrap_or(32) as i32,
                    settings.and_then(|s| s.radius).unwrap_or(1.0),
                    settings.and_then(|s| s.height).unwrap_or(1.0),
                )),
                (ComponentType::Mesh, "default/tube") => Some(Mesh::tube(
                    settings.and_then(|s| s.segments).unwrap_or(32) as i32,
                    settings.and_then(|s| s.radius).unwrap_or(1.0),
                    settings.and_then(|s| s.height).unwrap_or(1.0),
                    0.2,
                )),
                (ComponentType::Mesh, "default/disc") => Some(Mesh::disc(
                    settings.and_then(|s| s.segments).unwrap_or(32) as i32,
                    settings.and_then(|s| s.radius).unwrap_or(1.0),
                )),
                (ComponentType::Mesh, "default/cone") => Some(Mesh::cone(
                    settings.and_then(|s| s.segments).unwrap_or(32) as i32,
                    settings.and_then(|s| s.radius).unwrap_or(1.0),
                )),
                (ComponentType::Mesh, "default/prism") => {
                    Some(Mesh::prism(settings.and_then(|s| s.radius).unwrap_or(1.0)))
                }
                (ComponentType::Mesh, "default/pyramid") => Some(Mesh::pyramid()),
                (ComponentType::Mesh, "default/uv_sphere") => Some(Mesh::uv_sphere(
                    settings.and_then(|s| s.segments).unwrap_or(16) as i32,
                    settings.and_then(|s| s.height).unwrap_or(16.0) as i32,
                    settings.and_then(|s| s.radius).unwrap_or(1.0),
                )),
                (ComponentType::Mesh, "default/hemisphere") => Some(Mesh::hemisphere(
                    settings.and_then(|s| s.segments).unwrap_or(16) as i32,
                    settings.and_then(|s| s.height).unwrap_or(16.0) as i32,
                    settings.and_then(|s| s.radius).unwrap_or(1.0),
                )),
                (ComponentType::Mesh, "default/capsule") => Some(Mesh::capsule(
                    settings.and_then(|s| s.segments).unwrap_or(16) as i32,
                    settings.and_then(|s| s.height).unwrap_or(16.0) as i32,
                    settings.and_then(|s| s.radius).unwrap_or(1.0),
                    settings.and_then(|s| s.height).unwrap_or(2.0),
                )),
                _ => None,
            }
        });

        let name = Name(object.name.clone());

        let shape = get_shape_3d(object.physics_settings.as_ref());

        let body = if object.collidable {
            match object.physics {
                PhysicsType::Static => Some(Physics3D::fixed(shape)),
                PhysicsType::Dynamic => Some(Physics3D::dynamic(shape)),
                PhysicsType::None => None,
            }
        } else {
            None
        };

        if let Some(mesh) = mesh {
            physics.spawn(world, name, transform.clone(), mesh, body);
        } else {
            world.spawn((name, transform.clone()));
        }
    }

    Ok(())
}

pub fn get_shape_2d(settings: Option<&PhysicsSettings>) -> Shape2D {
    let Some(settings) = settings else {
        return Shape2D::CUBE;
    };

    match settings.shape {
        PhysicsShape::Cube => Shape2D::CUBE,
        PhysicsShape::Sphere => Shape2D::SPHERE,

        PhysicsShape::Capsule => Shape2D::Capsule {
            radius: settings.radius,
            height: settings.height,
        },

        _ => Shape2D::CUBE,
    }
}


pub fn get_shape_3d(settings: Option<&PhysicsSettings>) -> Shape3D {
    let Some(settings) = settings else {
        return Shape3D::CUBE;
    };

    match settings.shape {
        PhysicsShape::Cube => Shape3D::CUBE,
        PhysicsShape::Sphere => Shape3D::SPHERE,
        PhysicsShape::Capsule => Shape3D::Capsule {
            radius: settings.radius,
            height: settings.height,
        },
        PhysicsShape::Cylinder => Shape3D::Cylinder {
            radius: settings.radius,
            half_depth: settings.height / 2.0,
        },
        PhysicsShape::Cone => Shape3D::Cone {
            radius: settings.radius,
        },
        PhysicsShape::ConvexHull => Shape3D::ConvexHull,
        PhysicsShape::Mesh => Shape3D::CUBE,
    }
}
