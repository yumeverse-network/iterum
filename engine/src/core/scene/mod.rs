pub mod scene_loader;
pub mod scene_manager;

use serde::Deserialize;
use uuid::Uuid;

use crate::transform::Transform2D;
use crate::transform::Transform3D;

#[derive(Deserialize)]
pub struct Scene {
    pub id: Option<Uuid>,
    pub name: String,
    pub r#type: SceneType,
    pub engine_version: String,
    pub objects: Vec<SceneObject>,
}

#[derive(Deserialize)]
pub struct SceneObject {
    #[serde(default)]
    pub id: Option<Uuid>,

    #[serde(default)]
    pub parent_id: Option<Uuid>,
    
    pub enabled: bool,
    pub name: String,

    #[serde(default)]
    pub transform2d: Option<Transform2D>,

    #[serde(default)]
    pub transform3d: Option<Transform3D>,
    
    pub physics: PhysicsType,
    pub collidable: bool,

    #[serde(default)]
    pub components: Vec<SceneComponent>,
}

#[derive(Deserialize)]
pub enum SceneType {
    D2,
    D3,
}

#[derive(Deserialize)]
pub enum PhysicsType {
    Static,
    Dynamic,
    None,
}

#[derive(Deserialize)]
pub struct SceneComponent {
    pub r#type: ComponentType,

    #[serde(default)]
    pub path: String,
}

#[derive(Deserialize)]
pub enum ComponentType {
    Mesh,
    Model,
    Script,
    Prefab,
    Sky,
}

pub fn load_scene_file(path: &str) -> Result<Scene, Box<dyn std::error::Error>> {
    let data = std::fs::read_to_string(path)?;
    let scene: Scene = ron::from_str(&data)?;
    
    Ok(scene)
}
