#![windows_subsystem = "windows"]

use autotyping_mas_rori::app::App;

fn main() -> eframe::Result {
    let icon = image::load_from_memory(include_bytes!("../Logo Mas Rori.ico"))
        .ok()
        .map(|i| {
            let rgba = i.to_rgba8();
            let (w, h) = rgba.dimensions();
            eframe::egui::IconData {
                rgba: rgba.into_raw(),
                width: w,
                height: h,
            }
        });
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("Auto Typing By Mas Rori")
        .with_inner_size([560.0, 500.0])
        .with_min_inner_size([480.0, 420.0])
        .with_always_on_top();
    if let Some(i) = icon {
        viewport = viewport.with_icon(i);
    }
    eframe::run_native(
        "Auto Typing By Mas Rori",
        eframe::NativeOptions {
            viewport,
            ..Default::default()
        },
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
