//! Desktop shell for the science simulation platform.

#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented
    )
)]

mod app;
mod audio;
mod home;
mod simulation;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_min_inner_size([900.0, 620.0])
            .with_title("科学模拟平台"),
        ..Default::default()
    };
    eframe::run_native(
        "科学模拟平台",
        options,
        Box::new(|cc| Ok(Box::new(app::ScienceApp::new(cc)))),
    )
}
