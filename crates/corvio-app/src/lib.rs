//! Corvio, for learning and playing songs, and Corvio DJ, for mixing them. Two
//! programs with the same library and the same sound; see `src/bin`.

mod app;
mod controls;
mod film;
mod fonts;
mod hud;
#[cfg(windows)]
mod install;
mod keys;
#[cfg(test)]
mod look;
mod mascot;
#[cfg(windows)]
mod one;
mod parts;
mod people;
mod playing;
mod practice;
mod scene;
mod settings;
mod shape;
mod shared;
mod snap;
mod theme;
mod visual;
mod widgets;

/// OpenGL is not used on Windows: a driver was found that waits for the screen
/// in steps of 15 ms, so that it shows every third picture.
fn graphics() -> eframe::egui_wgpu::WgpuConfiguration {
    use eframe::{egui_wgpu as gpu, wgpu};
    let mut new = gpu::WgpuSetupCreateNew::default();
    if cfg!(windows) {
        new.instance_descriptor.backends = wgpu::Backends::DX12;
    }
    new.power_preference = wgpu::PowerPreference::LowPower;
    gpu::WgpuConfiguration {
        wgpu_setup: gpu::WgpuSetup::CreateNew(new),
        ..Default::default()
    }
}

/// What a program is called: its window, its line in the Start menu, its file.
pub(crate) fn name(dj: bool) -> &'static str {
    if dj {
        "Corvio DJ"
    } else {
        "Corvio"
    }
}

/// Start Corvio, or Corvio DJ.
pub fn run(dj: bool) -> Result<(), Box<dyn std::error::Error>> {
    // "Open with", or a file dropped on the exe.
    let song = std::env::args_os().nth(1).map(std::path::PathBuf::from);
    // Started by a copy that is just ending, for someone else.
    let again = std::env::var_os(app::AGAIN).is_some();
    #[cfg(windows)]
    let Some(bell) = one::first(name(dj), &app::own_data_dir(), song.as_deref(), again) else {
        return Ok(());
    };
    let icon: &[u8] = if dj {
        include_bytes!("../../../apps/corvio-dj/icon.png")
    } else {
        include_bytes!("../../../apps/corvio/icon.png")
    };
    let icon = eframe::icon_data::from_png_bytes(icon).expect("the icon is built in");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(name(dj))
            .with_icon(icon)
            .with_inner_size([1200.0, 760.0])
            .with_min_inner_size([860.0, 540.0])
            .with_maximized(true),
        wgpu_options: graphics(),
        ..Default::default()
    };
    let done = eframe::run_native(
        name(dj),
        options,
        Box::new(move |cc| {
            let mut app = app::App::new(cc, dj);
            #[cfg(windows)]
            {
                let ctx = cc.egui_ctx.clone();
                app.called = Some(bell.listen(move || ctx.request_repaint()));
            }
            if let Some(path) = song {
                app.open_song(path);
            } else if !dj {
                app.reopen_last();
            }
            Ok(Box::new(shared::Shared::new(app)))
        }),
    );
    // By now everything of the last person is saved and closed.
    if app::CHANGED.load(std::sync::atomic::Ordering::Relaxed) {
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::process::Command::new(exe).env(app::AGAIN, "1").spawn();
        }
    }
    Ok(done?)
}
