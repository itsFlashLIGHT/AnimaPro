#![cfg_attr(all(target_os = "windows", not(test)), windows_subsystem = "windows")]

mod animation;
mod app;
mod diagnostics;
mod export;
mod model;
mod recovery;
mod scene;
mod storage;
mod timeline;
mod ui_style;

use animation::state_at;
use model::{Asset, AssetContent, DrawingElement, Project, Shape, Transform};
#[cfg(test)]
use model::{Pose, SceneObject};

fn main() -> eframe::Result<()> {
    let result = run();
    #[cfg(target_os = "windows")]
    if let Err(error) = &result {
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("Ошибка запуска AnimaPro")
            .set_description(format!(
                "Не удалось запустить AnimaPro. Если ошибка связана с графикой, обновите драйвер видеокарты или попробуйте запустить программу на компьютере напрямую.\n\n{error}"
            ))
            .show();
    }
    result
}

fn run() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 760.0])
            .with_min_inner_size([1024.0, 640.0])
            .with_icon(eframe::egui::IconData {
                rgba: include_bytes!("../assets/icon.rgba").to_vec(),
                width: 64,
                height: 64,
            }),
        ..Default::default()
    };

    #[cfg(target_os = "windows")]
    {
        let result = run_window(options.clone());
        match result {
            Err(
                error @ (eframe::Error::Glutin(_)
                | eframe::Error::NoGlutinConfigs(..)
                | eframe::Error::OpenGL(_)),
            ) => {
                eprintln!("OpenGL initialization failed: {error}");
                let mut setup = eframe::egui_wgpu::WgpuSetupCreateNew::default();
                setup.instance_descriptor.backends = eframe::wgpu::Backends::DX12;
                let mut options = options;
                options.renderer = eframe::Renderer::Wgpu;
                options.wgpu_options.wgpu_setup = setup.into();
                run_window(options)
            }
            result => result,
        }
    }

    #[cfg(not(target_os = "windows"))]
    run_window(options)
}

fn run_window(options: eframe::NativeOptions) -> eframe::Result<()> {
    eframe::run_native(
        "AnimaPro",
        options,
        Box::new(|cc| {
            ui_style::install(&cc.egui_ctx);
            Ok(Box::new(app::AnimaApp::default()))
        }),
    )
}
