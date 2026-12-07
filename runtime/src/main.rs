use std::sync::Arc;

use iterum_engine::{
    Engine, core::{scene::{SceneType, scene_manager}, window::Win}, d2::render::renderer::Renderer as Renderer2D, d3::render::renderer::Renderer as Renderer3D,
};
use winit::{
    event_loop::{ControlFlow, EventLoop},
    platform::pump_events::PumpStatus,
};

enum Renderer {
    TwoD(Renderer2D),
    ThreeD(Renderer3D),
}

fn main() {
    let scene_path = ".test/scene2d.ron";
    let scene = iterum_engine::core::scene::load_scene_file(scene_path).unwrap();
    let is_2d = matches!(scene.r#type, SceneType::D2);

    let mut engine = Engine::new(is_2d);
    engine.init();
    scene_manager::load(&mut engine, scene_path).unwrap();

    let mut event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut window_manager = Win::new();
    window_manager.update(&mut event_loop);

    let Some(window) = window_manager.window.as_ref() else {
        return;
    };

    let mut renderer = if is_2d {
        let mut renderer = Renderer2D::new();

        if let Err(error) =
            pollster::block_on(renderer.init(Arc::clone(window), event_loop.owned_display_handle()))
        {
            eprintln!("renderer initialization failed: {error:#}");
            return;
        }

        Renderer::TwoD(renderer)
    } else {
        let mut renderer = Renderer3D::new();

        if let Err(error) =
            pollster::block_on(renderer.init(Arc::clone(window), event_loop.owned_display_handle()))
        {
            eprintln!("renderer initialization failed: {error:#}");
            return;
        }

        Renderer::ThreeD(renderer)
    };

    while engine.is_running() {
        if let PumpStatus::Exit(_) = window_manager.update(&mut event_loop) {
            break;
        }

        if window_manager.resized {
            let size = window_manager.window.as_ref().unwrap().inner_size();
            match &mut renderer {
                Renderer::TwoD(r) => r.resize(size.width, size.height),
                Renderer::ThreeD(r) => r.resize(size.width, size.height),
            }
            window_manager.resized = false;
        }

        engine.update_delta();
        engine.update();
        let size = window_manager.window.as_ref().unwrap().inner_size();
        match &mut renderer {
            Renderer::TwoD(r) => r.set_viewport_size([size.width, size.height]),
            Renderer::ThreeD(r) => r.set_viewport_size([size.width, size.height]),
        }
        match &mut renderer {
            Renderer::TwoD(r) => r.render_scene(&mut engine, None),
            Renderer::ThreeD(r) => r.render_scene(&mut engine, None),
        }

        let surface_frame = match &renderer {
            Renderer::TwoD(r) => r.surface().get_current_texture(),
            Renderer::ThreeD(r) => r.surface().get_current_texture(),
        };
        let frame = match surface_frame {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Lost | wgpu::CurrentSurfaceTexture::Outdated => {
                match &mut renderer {
                    Renderer::TwoD(r) => r.resize(size.width, size.height),
                    Renderer::ThreeD(r) => r.resize(size.width, size.height),
                }
                continue;
            }
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                continue;
            }
            wgpu::CurrentSurfaceTexture::Validation => break,
        };
        match &mut renderer {
            Renderer::TwoD(r) => r.present_viewport(frame),
            Renderer::ThreeD(r) => r.present_viewport(frame),
        }
        engine.limit_fps();
    }
}
