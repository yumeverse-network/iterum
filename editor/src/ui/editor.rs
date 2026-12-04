use bevy_ecs::entity::Entity;
use glam::{DVec2, DVec3, Quat, Vec2, Vec3};
use iterum_engine::Camera;
use iterum_engine::core::scene::scene_manager;
use iterum_engine::transform::{Transform2D, Transform3D};
use iterum_engine::PhysicsWorld;
use iterum_engine::d2::physics::PhysicsBody;

use crate::Engine;
use crate::console::console_lines;
use crate::fps::FpsCounter;
use crate::player::Player3D;
use crate::tools::editor_fn::open_scene;
use crate::tools::selection::EditorSelection;

pub struct EditorUi {
    pub selection: EditorSelection,
    pub show_demo: bool,
    pub show_right: bool,
    pub show_bottom: bool,
    pub show_left: bool,
    pub show_viewport: bool,
    pub show_shelf: bool,
    pub viewport_size: [u32; 2],
    pub viewport_tex_id: Option<imgui::TextureId>,
    pub hovering_viewport: bool,
    pub editor_mode: i32,
    pub camera_fov: f32,
    pub camera_near: f32,
    pub camera_far: f32,
    pub move_speed: f32,
    pub fast_speed: f32,
}

impl EditorUi {
    pub fn new() -> Self {
        Self {
            selection: EditorSelection::default(),
            show_demo: false,
            show_right: true,
            show_bottom: true,
            show_left: true,
            show_viewport: true,
            show_shelf: true,
            hovering_viewport: false,
            viewport_size: [1280, 720],
            viewport_tex_id: None,
            editor_mode: 0,
            camera_fov: 70.0,
            camera_near: 0.1,
            camera_far: 1.0e12,
            move_speed: 10.0,
            fast_speed: 2.0e10,
        }
    }

    pub fn draw(
        &mut self,
        ui: &imgui::Ui,
        engine: &mut Engine,
        player: &mut Player3D,
        fps: &FpsCounter,
    ) {
        let display_size = ui.io().display_size;
        let menu_h = ui.frame_height();
        let shelf_h = display_size[1] * 0.05;
        let content_top = menu_h + shelf_h;
        let content_bottom = display_size[1];
        let content_h = content_bottom - content_top;

        let shelf_pos = [0.0, menu_h];
        let shelf_size = [display_size[0], shelf_h];
        let menu_bar_height = content_top;

        let mut ui_flags = imgui::WindowFlags::NO_MOVE;
        ui_flags |= imgui::WindowFlags::NO_RESIZE;
        ui_flags |= imgui::WindowFlags::NO_COLLAPSE;
        ui_flags |= imgui::WindowFlags::NO_TITLE_BAR;
        ui_flags |= imgui::WindowFlags::NO_BRING_TO_FRONT_ON_FOCUS;
        ui_flags |= imgui::WindowFlags::NO_SAVED_SETTINGS;

        if self.show_demo {
            ui.show_demo_window(&mut self.show_demo);
        }

        if self.show_shelf {
            let screen_width = ui.io().display_size[0];
            let total_width = 80.0 + 8.0 + 80.0 + 8.0 + 150.0;
            let start_x = (screen_width - total_width) / 2.0;

            ui.window("Shelf")
                .position([0.0, shelf_pos[1]], imgui::Condition::Always)
                .size([screen_width, shelf_size[1]], imgui::Condition::Always)
                .opened(&mut self.show_shelf)
                .flags(ui_flags)
                .build(|| {
                    let y = ui.cursor_pos()[1];

                    ui.same_line();
                    ui.radio_button("Selection", &mut self.editor_mode, 0);
                    ui.same_line();
                    ui.radio_button("Move", &mut self.editor_mode, 1);
                    ui.same_line();
                    ui.radio_button("Rotate", &mut self.editor_mode, 2);
                    ui.same_line();
                    ui.radio_button("Scale", &mut self.editor_mode, 3);

                    ui.set_cursor_pos([start_x, y]);
                    if ui.button_with_size("Play", [80.0, 0.0]) {
                        println!("Play");
                    }

                    ui.set_cursor_pos([start_x + 88.0, y]);
                    if ui.button_with_size("Pause", [80.0, 0.0]) {
                        println!("Pause");
                    }

                    ui.set_cursor_pos([start_x + 176.0, y]);
                    if ui.button_with_size("Advance Frame", [150.0, 0.0]) {
                        println!("Shoot...");
                    }
                });
        }

        if self.show_viewport {
            let size = [display_size[0] * 0.6, content_h * 0.7];
            let position = [display_size[0] * 0.2, menu_bar_height];

            ui.window("Viewport")
                .position(position, imgui::Condition::Always)
                .size(size, imgui::Condition::Always)
                .opened(&mut self.show_viewport)
                .flags(ui_flags)
                .build(|| {
                    self.hovering_viewport = false;

                    if let Some(_tab_bar) = ui.tab_bar("Tabs") {
                        if let Some(_tab1) = ui.tab_item("Scene") {
                            if let Some(tex) = self.viewport_tex_id {
                                let avail = ui.content_region_avail();
                                self.viewport_size =
                                    [avail[0].max(1.0) as u32, avail[1].max(1.0) as u32];
                                imgui::Image::new(tex, avail).build(ui);

                                self.hovering_viewport = ui.is_window_hovered();
                            }
                        }
                        if let Some(_tab2) = ui.tab_item("Game") {
                            ui.text("Camera inactive.");
                        }
                    }
                });
        }

        if self.show_right {
            let size = [display_size[0] * 0.2, content_h];
            let position = [display_size[0] - size[0], menu_bar_height];

            ui.window("Right")
                .position(position, imgui::Condition::Always)
                .size(size, imgui::Condition::Always)
                .opened(&mut self.show_right)
                .flags(ui_flags)
                .build(|| {
                    if let Some(_tab_bar) = ui.tab_bar("Tabs") {
                        if let Some(_tab1) = ui.tab_item("Inspector") {    
                            if let Camera::ThreeD(_) = &mut engine.camera {
                                if let Some(entity) = self.selection.selected {
                                    let mut new_pos = None;
                                    let mut new_rot = None;
                                    
                                    if let Some(mut transform) =
                                        engine.world.get_mut::<Transform3D>(entity)
                                    {
                                        // Position
                                        let mut position = transform.position.as_vec3().to_array();
                                        if ui.input_float3("Position", &mut position).build() {
                                            transform.position = DVec3::new(
                                                position[0] as f64,
                                                position[1] as f64,
                                                position[2] as f64,
                                            );
                                            new_pos = Some(transform.position);
                                        }

                                        // Scale
                                        let mut scale = transform.scale.to_array();
                                        if ui.input_float3("Scale", &mut scale).build() {
                                            transform.scale = Vec3::from_array(scale);
                                        }

                                        // Rotation
                                        let (yaw, pitch, roll) = transform.rotation.to_euler(glam::EulerRot::YXZ);
                                        let mut degrees = [pitch.to_degrees(), yaw.to_degrees(), roll.to_degrees()];
                                        if ui.input_float3("Rotation", &mut degrees).build() {
                                            transform.rotation = Quat::from_euler(
                                                glam::EulerRot::YXZ,
                                                degrees[1].to_radians(),
                                                degrees[0].to_radians(),
                                                degrees[2].to_radians(),
                                            );
                                            new_rot = Some(transform.rotation);
                                        }
                                    }
                                }
                            }
                            if let Camera::TwoD(_) = &engine.camera {
                                if let Some(entity) = self.selection.selected {
                                    if let Some(current) =
                                        engine.world.get_mut::<Transform2D>(entity)
                                    {
                                        let mut edited = current.clone();
                                        drop(current);

                                        let mut changed = false;
                                        
                                        // Position
                                        let mut position = edited.position.as_vec2().to_array();
                                        if ui.input_float2("Position", &mut position).build() {
                                            edited.position = DVec2::new(
                                                position[0] as f64,
                                                position[1] as f64
                                            );
                                            changed = true
                                        }

                                        // Scale
                                        let mut scale = edited.scale.to_array();
                                        if ui.input_float2("Scale", &mut scale).build() {
                                            edited.scale = Vec2::from_array(scale);
                                            changed = true;
                                        }

                                        // Rotation
                                        let mut degrees = edited.rotation.to_degrees();
                                        if ui.input_float("Rotation", &mut degrees).build() {
                                            edited.rotation = degrees.to_radians();
                                            changed = true;
                                        }

                                        // Apply transform
                                        if changed {
                                            engine.set_transform2d(entity, edited);
                                        }
                                    }
                                }
                            };

                            /*let mut p = [
                                player.position.x as f32,
                                player.position.y as f32,
                                player.position.z as f32,
                            ];
                            if ui.input_float3("Position", &mut p).build() {
                                player.position.x = p[0] as f64;
                                player.position.y = p[1] as f64;
                                player.position.z = p[2] as f64;
                            }
                            ui.slider_config("Speed", 1.0, 1.0e6)
                                .build(&mut self.move_speed);
                            ui.slider_config("Fast speed", 1.0, 1.0e12)
                                .build(&mut self.fast_speed);
                            if ui.button("Reset") {
                                player.position = glam::DVec3::ZERO;
                            }*/
                        }
                        if let Some(_tab2) = ui.tab_item("Something") {
                            ui.text("Nothing");
                        }
                    }
                });
        }

        if self.show_left {
            let size = [display_size[0] * 0.2, content_h * 0.7];
            let position = [0.0, menu_bar_height];

            ui.window("Left")
                .position(position, imgui::Condition::Always)
                .size(size, imgui::Condition::Always)
                .opened(&mut self.show_left)
                .flags(ui_flags)
                .build(|| {
                    if let Some(_tab_bar) = ui.tab_bar("Tabs") {
                        if let Some(_tab1) = ui.tab_item("Hierarchy") {
                            if ui.button_with_size("Create Object", [80.0, 0.0]) {
                                println!("Create Object");
                            }

                            ui.child_window("Ents").build(|| {
                                let entities: Vec<_> = engine
                                    .world
                                    .query::<(Entity, &crate::nodes::Name)>()
                                    .iter(&engine.world)
                                    .map(|(entity, name)| (entity, name.0.clone()))
                                    .collect();

                                for (entity, name) in entities {
                                    if ui
                                        .selectable_config(&name)
                                        .selected(self.selection.selected == Some(entity))
                                        .build()
                                    {
                                        self.selection.selected = Some(entity);
                                    }
                                }
                            });
                        }
                        if let Some(_tab2) = ui.tab_item("Unknown") {
                            ui.text("Tab 2");
                        }
                    }
                });
        }

        if self.show_bottom {
            let size = [display_size[0] * 0.8, content_h * 0.3];
            let position = [0.0, content_top + content_h * 0.7];

            ui.window("Bottom")
                .position(position, imgui::Condition::Always)
                .size(size, imgui::Condition::Always)
                .opened(&mut self.show_bottom)
                .flags(ui_flags)
                .build(|| {
                    if let Some(_tab_bar) = ui.tab_bar("Tabs") {
                        if let Some(_tab1) = ui.tab_item("Assets") {
                            ui.text("Nothing here.");
                        }
                        if let Some(_tab2) = ui.tab_item("Console") {
                            let lines = console_lines().lock().unwrap();
                            
                            ui.child_window("console").size([0.0, 0.0]).build(|| {
                                for l in lines.iter() {
                                    ui.text_colored(l.color, &l.text);
                                }
                                if ui.scroll_y() >= ui.scroll_max_y() - 1.0 {
                                    ui.set_scroll_here_y();
                                }
                            });
                        }
                        if let Some(_tab3) = ui.tab_item("Performance") {
                            ui.text(format!("FPS:  {:.1}", fps.get_fps()));
                            ui.text(format!("dt:   {:.3} ms", engine.get_delta() * 1000.0));
                            ui.separator();
                            ui.text(format!("RAM: {} MB", engine.get_ram_usage()));
                            #[cfg(not(target_os = "macos"))]
                            {
                                ui.text(format!("VRAM: {} MB", engine.get_vram_usage().unwrap_or(0)));
                            }
                        }
                    }
                });
        }

        if let Some(_bar) = ui.begin_main_menu_bar() {
            if let Some(_menu) = ui.begin_menu("File") {
                if ui.menu_item("New Project") {}
                if ui.menu_item("Open Project") {}
                if ui.menu_item("Close Project") {}

                ui.separator();

                if ui.menu_item_config("Open Scene")
                    .shortcut(if cfg!(target_os = "macos") { "Cmd+O" } else { "Ctrl+O" })
                    .build()
                {
                    open_scene(engine);
                }
                
                if ui.menu_item_config("Save Scene")
                    .build()
                {
                    println!("saved");
                }
                
                if ui.menu_item("Save Scene As...") {}
                
                if ui.menu_item_config("Close Scene")
                    .shortcut(if cfg!(target_os = "macos") { "Cmd+W" } else { "Ctrl+W" })
                    .build()
                {
                    scene_manager::unload(engine);
                }

                ui.separator();

                if ui.menu_item("Exit") { engine.quit(); }
            }
            if let Some(_menu) = ui.begin_menu("Edit") {
                ui.menu_item("Undo");
                ui.menu_item("Redo");
                ui.menu_item("Copy");
                ui.menu_item("Paste");
                ui.menu_item("Cut");
                ui.menu_item("Settings");
            }
            if let Some(_menu) = ui.begin_menu("Help") {
                ui.menu_item("Docs");
            }
            if let Some(_menu) = ui.begin_menu("Test") {
                ui.menu_item_config("Right")
                    .selected(self.show_right)
                    .build()
                    .then(|| self.show_right = !self.show_right);
                ui.menu_item_config("Bottom")
                    .selected(self.show_bottom)
                    .build()
                    .then(|| self.show_bottom = !self.show_bottom);
                ui.menu_item_config("Left")
                    .selected(self.show_left)
                    .build()
                    .then(|| self.show_left = !self.show_left);
                ui.menu_item_config("ImGui Demo")
                    .selected(self.show_demo)
                    .build()
                    .then(|| self.show_demo = !self.show_demo);
            }
        }
    }
}
