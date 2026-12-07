//use iterum_engine::audio::test::AudioEngine;
use iterum_engine::core::scene::{SceneType, scene_manager};
pub use iterum_engine::*;

pub mod theme;
pub mod tools;
pub mod ui;

use std::sync::Arc;

use crate::d3::render::renderer::Renderer as Renderer3D;
use crate::theme::apply;
use crate::{d2::render::renderer::Renderer as Renderer2D, tools::editor_fn::open_scene};

use crate::core::window::UiEvent;

use glam::{DQuat, DVec3};
use mimalloc::MiMalloc;
use winit::{event_loop::EventLoop, platform::pump_events::PumpStatus};

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

use crate::{
    core::window::Win,
    input::{Action, Binding, Key, MouseButton},
};

enum Renderer {
    TwoD(Renderer2D),
    ThreeD(Renderer3D),
}

impl Renderer {
    fn resize(&mut self, width: u32, height: u32) {
        match self {
            Self::TwoD(r) => r.resize(width, height),
            Self::ThreeD(r) => r.resize(width, height),
        }
    }

    fn set_viewport_size(&mut self, size: [u32; 2]) {
        match self {
            Self::TwoD(r) => r.set_viewport_size(size),
            Self::ThreeD(r) => r.set_viewport_size(size),
        }
    }

    fn render_scene(&mut self, engine: &mut Engine, selected: Option<bevy_ecs::entity::Entity>) {
        match self {
            Self::TwoD(r) => r.render_scene(engine, selected),
            Self::ThreeD(r) => r.render_scene(engine, selected),
        }
    }

    fn surface(&self) -> &wgpu::Surface<'static> {
        match self {
            Self::TwoD(r) => r.surface(),
            Self::ThreeD(r) => r.surface(),
        }
    }

    fn device(&self) -> &wgpu::Device {
        match self {
            Self::TwoD(r) => r.device(),
            Self::ThreeD(r) => r.device(),
        }
    }

    fn queue(&self) -> &wgpu::Queue {
        match self {
            Self::TwoD(r) => r.queue(),
            Self::ThreeD(r) => r.queue(),
        }
    }

    fn viewport_view(&self) -> &wgpu::TextureView {
        match self {
            Self::TwoD(r) => r.viewport_view(),
            Self::ThreeD(r) => r.viewport_view(),
        }
    }

    fn viewport_tex_id(&self) -> imgui::TextureId {
        match self {
            Self::TwoD(r) => r.viewport_tex_id(),
            Self::ThreeD(r) => r.viewport_tex_id(),
        }
    }

    fn surface_format(&self) -> wgpu::TextureFormat {
        match self {
            Self::TwoD(r) => r.surface_config().format,
            Self::ThreeD(r) => r.surface_config().format,
        }
    }

    fn present(&self, frame: wgpu::SurfaceTexture) {
        self.queue().present(frame);
    }

    fn is_2d(&self) -> bool {
        matches!(self, Self::TwoD(_))
    }
}

fn create_renderer(
    is_2d: bool,
    window: Arc<winit::window::Window>,
    display: winit::event_loop::OwnedDisplayHandle,
) -> Result<Renderer, Box<dyn std::error::Error>> {
    if is_2d {
        let mut renderer = Renderer2D::new();
        pollster::block_on(renderer.init(window, display))?;
        Ok(Renderer::TwoD(renderer))
    } else {
        let mut renderer = Renderer3D::new();
        pollster::block_on(renderer.init(window, display))?;
        Ok(Renderer::ThreeD(renderer))
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let scene_path = ".test/scene2d.ron";
    let scene = iterum_engine::core::scene::load_scene_file(scene_path).unwrap();
    let is_2d = matches!(scene.r#type, SceneType::D2);

    // Audio test thing
    //let mut audio = AudioEngine::new()?;
    //audio.play("engine/src/core/assets/audio/untitled.mp3")?;

    let mut engine = Engine::new(is_2d);
    let mut assets = asset_manager::AssetManager::new();
    let logger = core::console::Console::new();
    let math = emath::EMath::new();
    let mut fps = fps::FpsCounter::new();
    let mut event_loop = EventLoop::new().unwrap();
    let mut winman = Win::new();

    winman.update(&mut event_loop);

    let Some(window) = winman.window.as_ref() else {
        return Ok(());
    };

    let mut renderer = if is_2d {
        let mut r = Renderer2D::new();

        if let Err(error) =
            pollster::block_on(r.init(Arc::clone(window), event_loop.owned_display_handle()))
        {
            eprintln!("renderer initialization failed: {error:#}");
            return Ok(());
        }

        Renderer::TwoD(r)
    } else {
        let mut r = Renderer3D::new();

        if let Err(error) =
            pollster::block_on(r.init(Arc::clone(window), event_loop.owned_display_handle()))
        {
            eprintln!("renderer initialization failed: {error:#}");
            return Ok(());
        }

        Renderer::ThreeD(r)
    };

    let mut editor_camera = editor_camera::EditorCamera3D::new();
    let mut eui = ui::editor::EditorUi::new();

    event_loop.set_control_flow(winit::event_loop::ControlFlow::Poll);

    engine.init();
    scene_manager::load(&mut engine, scene_path).unwrap();
    engine.init();

    logger.log("Helloooo");

    logger.break_line();

    logger.log_error("Boop");
    logger.log_system("Bap");
    logger.log_warning("Boom");

    logger.break_line();

    logger.log(math.normalize(43.21, 0));
    logger.log(math.to_str(21));

    logger.break_line();

    assets._mount_iia("hi.iia");

    logger.break_line();

    // engine img stuff to be added, but examples for later use
    static EXAMPLE_IMG: &[u8] = include_bytes!("../../engine/src/core/assets/textures/paper.png");
    let (_w, _h, _pixels) = engine.load_image(EXAMPLE_IMG);

    let mut imgui = imgui::Context::create();
    apply(&mut imgui);
    imgui.fonts().add_font(&[imgui::FontSource::TtfData {
        data: include_bytes!("../../engine/src/core/assets/fonts/inter/Inter-Regular.ttf"),
        size_pixels: 14.0,
        config: Some(imgui::FontConfig {
            oversample_h: 3,
            oversample_v: 2,
            ..Default::default()
        }),
    }]);
    imgui.set_ini_filename(None);

    let mut ui_renderer = ui::wgpu_renderer::UiRenderer::new(
        renderer.device(),
        renderer.queue(),
        renderer.surface_format(),
        &mut imgui,
        renderer.viewport_view(),
    );
    eui.viewport_tex_id = Some(renderer.viewport_tex_id());

    // INPUT ACTIONS
    winman
        .input
        .actions
        .bind("mv_forward", Action::new(vec![Binding::Key(Key::W)]));

    winman
        .input
        .actions
        .bind("mv_backward", Action::new(vec![Binding::Key(Key::S)]));

    winman
        .input
        .actions
        .bind("mv_left", Action::new(vec![Binding::Key(Key::A)]));

    winman
        .input
        .actions
        .bind("mv_right", Action::new(vec![Binding::Key(Key::D)]));

    winman
        .input
        .actions
        .bind("mv_up", Action::new(vec![Binding::Key(Key::E)]));

    winman
        .input
        .actions
        .bind("mv_down", Action::new(vec![Binding::Key(Key::Q)]));

    winman
        .input
        .actions
        .bind("speedup", Action::new(vec![Binding::Key(Key::Shift)]));

    let mut drag_start: Option<[f32; 2]> = None;

    while engine.is_running() {
        winman.begin_frame();

        if let PumpStatus::Exit(_) = winman.update(&mut event_loop) {
            engine.quit();
            break;
        }

        // WINDOW / INPUT EVENTS
        if winman.resized {
            let size = winman.window.as_ref().unwrap().inner_size();
            renderer.resize(size.width, size.height);
            winman.resized = false;
        }

        {
            let io = imgui.io_mut();

            for ev in winman.ui_events.drain(..) {
                match ev {
                    UiEvent::MousePos(p) => io.add_mouse_pos_event(p),
                    UiEvent::MouseButton(b, down) => io.add_mouse_button_event(b, down),
                    UiEvent::Wheel(w) => io.add_mouse_wheel_event(w),
                    UiEvent::Key(k, down) => io.add_key_event(k, down),
                    UiEvent::Char(c) => io.add_input_character(c),
                    UiEvent::Mods {
                        ctrl,
                        shift,
                        alt,
                        sup,
                    } => {
                        io.add_key_event(imgui::Key::ModCtrl, ctrl);
                        io.add_key_event(imgui::Key::ModShift, shift);
                        io.add_key_event(imgui::Key::ModAlt, alt);
                        io.add_key_event(imgui::Key::ModSuper, sup);
                    }
                }
            }
        }

        // INPUT
        let speed;
        let mut dx = 0.0;
        let mut dz = 0.0;
        let mut dy = 0.0;

        if winman.input.is_action_pressed("speedup") {
            speed = 2.0e10; // 9.46e17 is max speed tested
        } else {
            speed = 10.0;
        }

        let [mdx, mdy] = winman.input.mouse_delta();

        let m_sens = if is_2d { 0.04 } else { 0.02 };

        if eui.hovering_viewport
            && winman
                .input
                .is_mouse_button_just_pressed(MouseButton::Right)
        {
            drag_start = winman.last_mouse_pos;
            winman.set_relative_mouse_mode(true);
        }

        if eui.hovering_viewport {
            if let Camera::TwoD(camera) = &mut engine.camera {
                let min_zoom = 1.0 / 128.0;
                let max_zoom = 1.0 * 128.0;
                let zoom_sens = 0.128;

                let scroll = winman.scroll_delta[1];

                if scroll != 0.0 {
                    let factor = (scroll * zoom_sens).exp();
                    camera.zoom = (camera.zoom * factor).clamp(min_zoom, max_zoom);
                }
            }
        }

        if eui.hovering_viewport && winman.input.is_mouse_button_pressed(MouseButton::Right) {
            match &mut engine.camera {
                Camera::ThreeD(camera) => {
                    camera.rotate(-mdx * m_sens, -mdy * m_sens);

                    if winman.input.is_action_pressed("mv_forward") {
                        dz = -speed;
                    }

                    if winman.input.is_action_pressed("mv_backward") {
                        dz = speed;
                    }

                    if winman.input.is_action_pressed("mv_left") {
                        dx = -speed;
                    }

                    if winman.input.is_action_pressed("mv_right") {
                        dx = speed;
                    }

                    if winman.input.is_action_pressed("mv_up") {
                        dy = speed;
                    }

                    if winman.input.is_action_pressed("mv_down") {
                        dy = -speed;
                    }
                }

                Camera::TwoD(camera) => {
                    camera.position.x -= (mdx as f64 * m_sens as f64) / camera.zoom as f64;
                    camera.position.y += (mdy as f64 * m_sens as f64) / camera.zoom as f64;
                }
            }
        }
        if winman
            .input
            .is_mouse_button_just_released(MouseButton::Right)
        {
            winman.set_relative_mouse_mode(false);

            if let Some([sx, sy]) = drag_start {
                winman.warp_mouse(sx, sy);
            }
            drag_start = None;
        }

        let q = match &engine.camera {
            Camera::ThreeD(camera) => camera.rotation,
            Camera::TwoD(_) => glam::Quat::IDENTITY,
        };
        let q = DQuat::from_xyzw(q.x as f64, q.y as f64, q.z as f64, q.w as f64);

        let mv_dir: DVec3 = q * DVec3::new(dx, dy, dz);
        editor_camera.velocity = mv_dir;

        let dt = engine.get_delta();

        editor_camera.update(dt);
        if let Camera::ThreeD(camera) = &mut engine.camera {
            camera.follow(&editor_camera);
        }
        engine.update();

        let window = winman.window.as_ref().unwrap();
        let ext = d3::render::renderer::logical_extent(window);

        let io = imgui.io_mut();
        io.display_size = [ext[0] as f32, ext[1] as f32];
        let framebuffer_scale = window.scale_factor() as f32;
        io.display_framebuffer_scale = [framebuffer_scale, framebuffer_scale];
        io.update_delta_time(std::time::Duration::from_secs_f32((dt as f32).max(0.0001)));

        let ui = imgui.new_frame();
        let mut open_requested = eui.draw(&ui, &mut engine, &fps);
        {
            #[cfg(target_os = "macos")]
            let mod_key = ui.io().key_super;

            #[cfg(not(target_os = "macos"))]
            let mod_key = ui.io().key_ctrl;

            // Open a scene
            if mod_key && ui.is_key_pressed_no_repeat(imgui::Key::O) {
                open_requested = true;
            }

            // Close current scene
            if mod_key && ui.is_key_pressed_no_repeat(imgui::Key::W) {
                scene_manager::unload(&mut engine);
            }
        }

        renderer.set_viewport_size([
            (eui.viewport_size[0] as f32 * framebuffer_scale).round() as u32,
            (eui.viewport_size[1] as f32 * framebuffer_scale).round() as u32,
        ]);
        let draw_data = imgui.render();

        renderer.render_scene(&mut engine, eui.selection.selected);
        let size = window.inner_size();
        let frame = match renderer.surface().get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,

            wgpu::CurrentSurfaceTexture::Lost | wgpu::CurrentSurfaceTexture::Outdated => {
                renderer.resize(size.width, size.height);
                continue;
            }

            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                continue;
            }

            wgpu::CurrentSurfaceTexture::Validation => {
                engine.quit();
                break;
            }
        };
        let surface_view = frame.texture.create_view(&Default::default());

        ui_renderer.update_viewport(renderer.device(), renderer.viewport_view());

        ui_renderer.render(
            renderer.device(),
            renderer.queue(),
            draw_data,
            &surface_view,
            [size.width, size.height],
        );

        renderer.present(frame);

        if open_requested {
            if let Some(path) = open_scene() {
                if let Some(path) = path.to_str() {
                    if let Ok(scene) = iterum_engine::core::scene::load_scene_file(path) {
                        let is_2d = matches!(scene.r#type, SceneType::D2);
        
                        if scene_manager::load(&mut engine, path).is_ok()
                            && is_2d != renderer.is_2d()
                        {
                            renderer = create_renderer(
                                is_2d,
                                Arc::clone(winman.window.as_ref().unwrap()),
                                event_loop.owned_display_handle(),
                            )?;
        
                            ui_renderer = ui::wgpu_renderer::UiRenderer::new(
                                renderer.device(),
                                renderer.queue(),
                                renderer.surface_format(),
                                &mut imgui,
                                renderer.viewport_view(),
                            );
        
                            eui.viewport_tex_id = Some(renderer.viewport_tex_id());
                        }
                    }
                }
            }
        }

        fps.update();
        engine.limit_fps();
        engine.update_delta();
    }

    Ok(())
}
