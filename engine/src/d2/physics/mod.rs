use crate::nodes::Name;

use bevy_ecs::prelude::{Component, Entity, World};
use glam::DVec2;
use rapier2d_f64::prelude::*;

use crate::mesh::Mesh;
use crate::transform::Transform2D;

pub const FIXED_DT: f64 = 1.0 / 60.0;

#[derive(Clone, Debug)]
pub enum Shape {
    Cube { half_extents: f64 },
    Sphere { radius: f64 },
    Capsule { radius: f64, height: f64 },
}

impl Shape {
    pub const CUBE: Shape = Shape::Cube { half_extents: 1.0 };
    pub const SPHERE: Shape = Shape::Sphere { radius: 1.0 };
    pub const BEAN: Shape = Shape::Capsule { radius: 1.0, height: 2.0 };

    fn build(&self, scale: DVec2, _mesh: &Mesh) -> ColliderBuilder {
        let s = scale.abs();
        match self {
            Shape::Cube { half_extents } => {
                let h = *half_extents * s;
                ColliderBuilder::cuboid(h.x, h.y)
            }
            Shape::Sphere { radius } => ColliderBuilder::ball(radius * s.max_element()),
            Shape::Capsule { radius, height } => {
                ColliderBuilder::capsule_y(
                    height * 0.5 * s.y,
                    radius * s.x.max(s.y)
                )
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct Physics {
    kind: RigidBodyType,
    shape: Shape,
    restitution: f64,
    friction: f64,
    density: f64,
}

impl Physics {
    fn new(kind: RigidBodyType, shape: Shape) -> Self {
        Self { kind, shape, restitution: 0.2, friction: 0.7, density: 1.0 }
    }
    pub fn dynamic(shape: Shape) -> Self { Self::new(RigidBodyType::Dynamic, shape) }
    pub fn fixed(shape: Shape) -> Self { Self::new(RigidBodyType::Fixed, shape) }
    pub fn kinematic(shape: Shape) -> Self {
        Self::new(RigidBodyType::KinematicPositionBased, shape)
    }

    pub fn restitution(mut self, v: f64) -> Self { self.restitution = v; self }
    pub fn friction(mut self, v: f64) -> Self { self.friction = v; self }
    pub fn density(mut self, v: f64) -> Self { self.density = v; self }
}

#[derive(Component, Debug, Clone, Copy)]
pub struct PhysicsBody(pub RigidBodyHandle);

#[derive(Component, Debug, Clone, Copy)]
pub struct PhysicsCollider(pub ColliderHandle);

pub struct PhysicsWorld {
    pub gravity: DVec2,
    pub integration_parameters: IntegrationParameters,
    pub pipeline: PhysicsPipeline,
    pub islands: IslandManager,
    pub broad_phase: DefaultBroadPhase,
    pub narrow_phase: NarrowPhase,
    pub bodies: RigidBodySet,
    pub colliders: ColliderSet,
    pub impulse_joints: ImpulseJointSet,
    pub multibody_joints: MultibodyJointSet,
    pub soft_bodies: SoftBodySet,
    pub ccd_solver: CCDSolver,
}

impl PhysicsWorld {
    pub fn new() -> Self {
        Self {
            gravity: DVec2::new(0.0, -9.81),
            integration_parameters: IntegrationParameters {
                dt: FIXED_DT,
                ..Default::default()
            },
            pipeline: PhysicsPipeline::new(),
            islands: IslandManager::new(),
            broad_phase: DefaultBroadPhase::new(),
            narrow_phase: NarrowPhase::new(),
            bodies: RigidBodySet::new(),
            colliders: ColliderSet::new(),
            impulse_joints: ImpulseJointSet::new(),
            multibody_joints: MultibodyJointSet::new(),
            soft_bodies: SoftBodySet::new(),
            ccd_solver: CCDSolver::new(),
        }
    }

    pub fn step(&mut self) {
        self.pipeline.step(
            self.gravity,
            &self.integration_parameters,
            &mut self.islands,
            &mut self.broad_phase,
            &mut self.narrow_phase,
            &mut self.bodies,
            &mut self.colliders,
            &mut self.impulse_joints,
            &mut self.multibody_joints,
            &mut self.soft_bodies,
            &mut self.ccd_solver,
            &(),
            &(),
        );
    }

    pub fn spawn(
        &mut self,
        world: &mut World,
        name: Name,
        transform: Transform2D,
        mesh: Mesh,
        physics: Option<Physics>,
    ) -> Entity {
        let handles = physics.map(|physics| {
            let angle = transform.rotation as f64;
    
            let body = RigidBodyBuilder::new(physics.kind)
                .translation(transform.position)
                .rotation(angle)
                .build();
    
            let collider = physics
                .shape
                .build(transform.scale.as_dvec2(), &mesh)
                .restitution(physics.restitution)
                .friction(physics.friction)
                .density(physics.density)
                .build();
    
            let body_handle = self.bodies.insert(body);
            let collider_handle =
                self.colliders
                    .insert_with_parent(collider, body_handle, &mut self.bodies);
    
            (body_handle, collider_handle)
        });
    
        // 2. Spawn the entity once.
        let mut e = world.spawn((name, transform, mesh));
    
        // 3. Attach physics components to it if present.
        if let Some((body_handle, collider_handle)) = handles {
            e.insert((PhysicsBody(body_handle), PhysicsCollider(collider_handle)));
        }
    
        e.id()
    }
}

impl Default for PhysicsWorld {
    fn default() -> Self { Self::new() }
}

pub fn sync_transforms(world: &mut World, physics: &PhysicsWorld) {
    let mut query = world.query::<(&PhysicsBody, &mut Transform2D)>();
    for (body_ref, mut transform) in query.iter_mut(world) {
        if let Some(body) = physics.bodies.get(body_ref.0) {
            let t = body.translation();
            transform.position = DVec2::new(t.x, t.y);

            transform.rotation = body.rotation().angle() as f32;
        }
    }
}