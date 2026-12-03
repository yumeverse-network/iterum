use bevy_ecs::world::World;

use crate::{
    core::scene::{ComponentType, PhysicsType, Scene},
    d3::physics::{Physics as Physics3D, PhysicsWorld as PhysicsWorld3D, Shape as Shape3D},
    d2::physics::{Physics as Physics2D, PhysicsWorld as PhysicsWorld2D, Shape as Shape2D},
    mesh::Mesh,
    nodes::Name
};

pub fn load_scene_2d(
    scene: &Scene,
    world: &mut World,
    physics: &mut PhysicsWorld2D,
) -> Result<(), String> {
    for object in &scene.objects {
        if !object.enabled { // Replace later
            continue;
        }
    
        let Some(transform) = &object.transform2d else {
            continue;
        };

        let mesh = object.components.iter().find_map(|component| {
            match (&component.r#type, component.path.as_str()) {
                (ComponentType::Mesh, "default/cube") => {
                    Some(Mesh::cube_2d())
                }
                _ => None,
            }
        });

        let name = Name(object.name.clone());

        let body = if object.collidable {
            match object.physics {
                PhysicsType::Static => Some(Physics2D::fixed(Shape2D::CUBE)),
                PhysicsType::Dynamic => Some(Physics2D::dynamic(Shape2D::CUBE)),
                PhysicsType::None => None,
            }
        } else {
            None
        };

        if let Some(mesh) = mesh {
            physics.spawn(
                world,
                name,
                transform.clone(),
                mesh,
                body,
            );
        } else {
            world.spawn((
                name,
                transform.clone()
            ));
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
        if !object.enabled { // Replace later
            continue;
        }
    
        let Some(transform) = &object.transform3d else {
            continue;
        };

        let mesh = object.components.iter().find_map(|component| {
            match (&component.r#type, component.path.as_str()) {
                (ComponentType::Mesh, "default/cube") => {
                    Some(Mesh::cube())
                }
                _ => None,
            }
        });

        let name = Name(object.name.clone());

        let body = if object.collidable {
            match object.physics {
                PhysicsType::Static => Some(Physics3D::fixed(Shape3D::CUBE)),
                PhysicsType::Dynamic => Some(Physics3D::dynamic(Shape3D::CUBE)),
                PhysicsType::None => None,
            }
        } else {
            None
        };

        if let Some(mesh) = mesh {
            physics.spawn(
                world,
                name,
                transform.clone(),
                mesh,
                body,
            );
        } else {
            world.spawn((
                name,
                transform.clone()
            ));
        }
    
        // TODO: script loading, model loading, prefab loading
    }

    Ok(())
}