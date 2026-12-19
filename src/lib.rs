//! ILYAN IDE — a high-performance, pure-Rust IDE for Android and desktop.
//!
//! Create projects, edit code with syntax highlighting, search, format
//! and run/build Java, Rust and Web projects. The Android APK is a thin
//! Gradle shell around this native library (see `android/`).

pub mod app;
pub mod highlight;
pub mod icons;
pub mod project;
pub mod runner;

use std::path::PathBuf;

/// Desktop entry point (`cargo run`).
pub fn run_desktop() {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([720.0, 480.0])
            .with_title("ILYAN IDE"),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "ILYAN IDE",
        options,
        Box::new(|cc| Ok(Box::new(app::IlyanApp::new(cc, None, None)))),
    );
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    let data_dir: Option<PathBuf> = app
        .internal_data_path()
        .or_else(|| app.external_data_path());
    let handle = app.clone();
    let options = eframe::NativeOptions {
        android_app: Some(app),
        viewport: eframe::egui::ViewportBuilder::default().with_title("ILYAN IDE"),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "ILYAN IDE",
        options,
        Box::new(move |cc| Ok(Box::new(app::IlyanApp::new(cc, data_dir, Some(handle))))),
    );
}
