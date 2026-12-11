#![windows_subsystem = "windows"]
//! Icon Generator: themed icons, an editor, pixel painting, and PNG / ICO export.

mod app;
mod export;
mod gen;
mod material;
mod model;
mod motifs;
mod render;

use eframe::egui;
use std::path::PathBuf;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let shot = args
        .iter()
        .position(|a| a == "--screenshot")
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from);

    // Developer aid: `--sheet <file.png>` saves every motif in colour and one-colour style, then exits.
    if let Some(path) = args.iter().position(|a| a == "--sheet").and_then(|i| args.get(i + 1)) {
        let bytes = app::contact_sheet();
        let _ = std::fs::write(path, bytes);
        return Ok(());
    }
    // Developer aids for the Material Icons data.
    if let Some(path) = args.iter().position(|a| a == "--font-info").and_then(|i| args.get(i + 1)) {
        let _ = std::fs::write(path, material::font_info());
        return Ok(());
    }
    if let Some(i) = args.iter().position(|a| a == "--import-icon-meta") {
        if let (Some(json), Some(out)) = (args.get(i + 1), args.get(i + 2)) {
            let msg = match material::import_meta(json, out) {
                Ok(m) => m,
                Err(e) => format!("failed: {e}"),
            };
            let _ = std::fs::write(format!("{out}.log"), msg);
        }
        return Ok(());
    }
    // Developer aid: `--samples <folder>` writes a sample PNG and ICO, then exits.
    if let Some(dir) = args.iter().position(|a| a == "--samples").and_then(|i| args.get(i + 1)) {
        let dir = PathBuf::from(dir);
        let _ = std::fs::create_dir_all(&dir);
        let mut rng = fastrand::Rng::with_seed(3);
        let spec = gen::random_icon(&mut rng, model::Theme::Animals, 0);
        let _ = export::write_png(&dir.join("sample-256.png"), &spec, 256);
        let _ = export::write_ico(&dir.join("sample.ico"), &spec, &[16, 24, 32, 48, 64, 128, 256]);
        return Ok(());
    }
    let start_tab =args.iter().position(|a| a == "--tab").and_then(|i| args.get(i + 1)).cloned();

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Icon Generator")
        .with_inner_size([1380.0, 880.0])
        .with_min_inner_size([1100.0, 720.0])
        .with_icon(app::window_icon());
    if shot.is_some() {
        // A check run: open quietly, never take focus, and stay behind other windows on Windows.
        viewport = viewport.with_active(false);
        #[cfg(target_os = "windows")]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }

    #[allow(unused_mut)]
    let mut options = eframe::NativeOptions { viewport, ..Default::default() };

    #[cfg(target_os = "macos")]
    if shot.is_some() {
        options.event_loop_builder = Some(Box::new(|builder| {
            use winit::platform::macos::EventLoopBuilderExtMacOS;
            builder.with_activate_ignoring_other_apps(false);
        }));
    }

    eframe::run_native(
        "Icon Generator",
        options,
        Box::new(move |cc| {
            let mut a = app::IconApp::new(cc, shot);
            if let Some(t) = start_tab {
                a.open_tab(&t);
            }
            Ok(Box::new(a))
        }),
    )
}
