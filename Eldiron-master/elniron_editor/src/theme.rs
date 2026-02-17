use eframe::egui;

pub fn apply_elni_dark_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = egui::Color32::from_rgb(18, 18, 20);
    visuals.window_fill = egui::Color32::from_rgb(22, 22, 26);
    visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(28, 28, 34);
    visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(34, 34, 42);
    visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(46, 46, 58);
    visuals.widgets.active.bg_fill = egui::Color32::from_rgb(58, 58, 72);
    visuals.selection.bg_fill = egui::Color32::from_rgb(44, 108, 198);
    visuals.selection.stroke = egui::Stroke::new(1.0, egui::Color32::WHITE);
    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.window_margin = egui::Margin::same(8.0);
    style.visuals.window_rounding = egui::Rounding::same(4.0);
    style.visuals.menu_rounding = egui::Rounding::same(4.0);
    ctx.set_style(style);
}
