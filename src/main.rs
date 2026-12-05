mod app;
mod scanner;

use app::CleanyApp;

fn main() -> eframe::Result<()> {
    let window_options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default().with_inner_size([720.0, 650.0]),
        ..Default::default()
    };

    eframe::run_native(
        "CleanyClean",
        window_options,
        Box::new(|_creation_context| Ok(Box::new(CleanyApp::default()))),
    )
}
