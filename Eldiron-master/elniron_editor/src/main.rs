mod app;
mod state;
mod theme;
mod ui;

use app::ElnironEditorApp;

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Elniron Engine Editor")
            .with_inner_size([1680.0, 960.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Elniron Engine Editor",
        native_options,
        Box::new(|cc| Box::new(ElnironEditorApp::new(cc))),
    )
}
