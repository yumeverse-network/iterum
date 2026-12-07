use std::path::PathBuf;

pub fn open_scene() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_directory(".") // Change to project path in future
        .set_title("Select a scene")
        .add_filter("Scenes", &["ron"])
        .pick_file()
}