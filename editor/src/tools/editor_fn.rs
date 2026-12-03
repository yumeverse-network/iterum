use iterum_engine::core::scene::scene_manager;
use crate::Engine;

pub fn open_scene(engine: &mut Engine) {
    let file = rfd::FileDialog::new()
        .set_directory(".") // Change this to project path in the future
        .set_title("Select a scene")
        .add_filter("Scenes", &["ron"])
        .pick_file();
    
    if let Some(path) = file {
        if let Some(p) = path.to_str() {
            scene_manager::load(engine, p).unwrap();
        }
    }
}