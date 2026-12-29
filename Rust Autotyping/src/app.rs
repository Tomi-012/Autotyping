//! egui front end. Layout, labels, colours and widgets mirror `Rekonstruksi`
//! (`interface.py`, `templates.py` and `themes.py`) 1-to-1 across all 3 tabs
//! and both themes (`Oranye Hitam` and `Default`).

use crate::engine::{self, Abort, Host, Method};
use crate::store::{self, Items, Store, ThemeMode};
use crate::widgets::{
    self, BLACK, BtnStyle, DISABLED_DARK, DISABLED_LIGHT, INPUT, MUTED, ORANGE, ORANGE_HOVER,
    PANEL_LIGHT, SURFACE, SURFACE_HOVER, WHITE, bold_font, reg_font,
};
use eframe::egui::{self, Color32, Margin, RichText, Stroke, SystemTheme, Vec2};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

fn lock_unpoison<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Clone)]
struct Vars {
    delay: String,
    speed: String,
    batch_size: String,
    batch_delay: String,
    method: String,
}

struct Shared {
    is_typing: AtomicBool,
    start_enabled: AtomicBool,
    status: Mutex<String>,
    vars: Mutex<Vars>,
    ctx: egui::Context,
}

struct GuiHost {
    shared: Arc<Shared>,
}

impl Host for GuiHost {
    fn is_typing(&self) -> bool {
        self.shared.is_typing.load(Ordering::SeqCst)
    }
    fn set_typing(&mut self, typing: bool) {
        self.shared.is_typing.store(typing, Ordering::SeqCst);
    }
    fn status(&mut self, text: &str) {
        *lock_unpoison(&self.shared.status) = text.to_string();
        self.shared.ctx.request_repaint();
    }
    fn buttons_idle(&mut self) {
        self.shared.start_enabled.store(true, Ordering::SeqCst);
        self.shared.ctx.request_repaint();
    }
    fn sleep(&mut self, secs: f64) -> Result<(), Abort> {
        if !secs.is_finite() || secs < 0.0 {
            return Err(Abort);
        }
        std::thread::sleep(std::time::Duration::from_secs_f64(secs));
        Ok(())
    }
    fn pyautogui_write(&mut self, text: &str) -> Result<(), Abort> {
        crate::input::pyautogui_write(text)
    }
    fn keyboard_write(&mut self, text: &str) -> Result<(), Abort> {
        crate::input::keyboard_write(text)
    }
    fn var_delay(&self) -> Result<i64, Abort> {
        engine::parse_int_var(&lock_unpoison(&self.shared.vars).delay)
    }
    fn var_speed(&self) -> Result<f64, Abort> {
        engine::parse_double_var(&lock_unpoison(&self.shared.vars).speed)
    }
    fn var_batch_size(&self) -> Result<i64, Abort> {
        engine::parse_int_var(&lock_unpoison(&self.shared.vars).batch_size)
    }
    fn var_batch_delay(&self) -> Result<f64, Abort> {
        engine::parse_double_var(&lock_unpoison(&self.shared.vars).batch_delay)
    }
    fn var_method(&self) -> String {
        lock_unpoison(&self.shared.vars).method.clone()
    }
}

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Typing,
    Settings,
    Template,
}

impl Tab {
    fn index(self) -> usize {
        match self {
            Tab::Typing => 0,
            Tab::Settings => 1,
            Tab::Template => 2,
        }
    }
    fn from_index(i: usize) -> Tab {
        match i {
            1 => Tab::Settings,
            2 => Tab::Template,
            _ => Tab::Typing,
        }
    }
}

const METHODS: [(&str, Method); 3] = [
    ("Karakter (lambat tapi stabil)", Method::Char),
    ("Batch (cepat, sedikit buffer)", Method::Batch),
    ("Keyboard API (sangat cepat)", Method::Keyboard),
];

pub struct App {
    shared: Arc<Shared>,
    tab: Tab,
    text_input: String,
    always_on_top: bool,
    applied_on_top: Option<bool>,
    store: Store,
    quick_name: String,
    selected_name: String,
    name: String,
    tpl_text: String,
    theme: ThemeMode,
    theme_path: PathBuf,
    applied_theme: Option<ThemeMode>,
    startup_error: Option<String>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> App {
        install_fonts(&cc.egui_ctx);
        let store = Store::open(store::default_templates_path());
        let theme_path = store::default_theme_path();
        let startup_error = store.load_error.as_ref().map(|e| {
            format!(
                "Data template tidak diubah. Periksa file berikut:\n{}\n\n{}",
                store.path.display(),
                e
            )
        });
        let shared = Arc::new(Shared {
            is_typing: AtomicBool::new(false),
            start_enabled: AtomicBool::new(true),
            status: Mutex::new("Siap Untuk Mengetik".into()),
            vars: Mutex::new(Vars {
                delay: "3".into(),
                speed: "0.001".into(),
                batch_size: "20".into(),
                batch_delay: "0.005".into(),
                method: "batch".into(),
            }),
            ctx: cc.egui_ctx.clone(),
        });
        let mut app = App {
            shared,
            tab: Tab::Typing,
            text_input: String::new(),
            always_on_top: true,
            applied_on_top: None,
            quick_name: String::new(),
            selected_name: String::new(),
            name: String::new(),
            tpl_text: String::new(),
            theme: store::read_theme(&theme_path),
            theme_path,
            applied_theme: None,
            store,
            startup_error,
        };
        app.refresh(None);
        app
    }

    fn set_status(&self, text: &str) {
        *lock_unpoison(&self.shared.status) = text.to_string();
    }

    fn refresh(&mut self, selected: Option<&str>) {
        let names = self.store.names();
        match selected {
            Some(s) if self.store.items.contains_key(s) => {
                self.quick_name = s.to_string();
                self.selected_name = s.to_string();
            }
            _ => {
                self.quick_name = names.first().cloned().unwrap_or_default();
                self.selected_name.clear();
            }
        }
    }

    fn warn(&self, title: &str, msg: &str) {
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Warning)
            .set_title(title)
            .set_description(msg)
            .set_buttons(rfd::MessageButtons::Ok)
            .show();
    }

    fn error(&self, title: &str, msg: &str) {
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title(title)
            .set_description(msg)
            .set_buttons(rfd::MessageButtons::Ok)
            .show();
    }

    fn show_text(&mut self, text: &str) {
        self.text_input = text.to_string();
        self.tab = Tab::Typing;
        self.set_status("Template ditampilkan di Bot Typing");
    }

    fn apply_template(&mut self) {
        let name = self.quick_name.clone();
        match self.store.get(&name).map(str::to_string) {
            Some(t) => self.show_text(&t),
            None => self.warn("Template", "Pilih atau buat template terlebih dahulu."),
        }
    }

    fn apply_editor_template(&mut self) {
        if engine::py_strip(&self.tpl_text).is_empty() {
            self.warn("Template", "Isi teks template terlebih dahulu.");
            return;
        }
        let t = self.tpl_text.clone();
        self.show_text(&t);
    }

    fn select_template(&mut self) {
        let name = self.selected_name.clone();
        if let Some(t) = self.store.get(&name).map(str::to_string) {
            self.name = name.clone();
            self.tpl_text = t;
            self.quick_name = name;
        }
    }

    fn new_template(&mut self) {
        self.selected_name.clear();
        self.name.clear();
        self.tpl_text.clear();
    }

    fn save_template(&mut self) {
        let name = engine::py_strip(&self.name).to_string();
        let content = self.tpl_text.clone();
        if name.is_empty() || engine::py_strip(&content).is_empty() {
            self.warn("Template", "Isi nama dan teks template terlebih dahulu.");
            return;
        }
        let mut updated: Items = self.store.items.clone();
        updated.insert(name.clone(), Value::String(content));
        if let Err(e) = self.store.persist(updated) {
            self.error("Gagal menyimpan template", &e);
            return;
        }
        self.refresh(Some(&name));
        self.set_status("Template disimpan");
    }

    fn delete_template(&mut self) {
        let name = self.selected_name.clone();
        if !self.store.items.contains_key(&name) {
            self.warn("Template", "Pilih template yang ingin dihapus.");
            return;
        }
        let yes = rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Info)
            .set_title("Hapus template")
            .set_description(format!("Hapus template \"{name}\"?"))
            .set_buttons(rfd::MessageButtons::YesNo)
            .show()
            == rfd::MessageDialogResult::Yes;
        if !yes {
            return;
        }
        let mut updated: Items = self.store.items.clone();
        updated.shift_remove(&name);
        if let Err(e) = self.store.persist(updated) {
            self.error("Gagal menghapus template", &e);
            return;
        }
        self.new_template();
        self.refresh(None);
        self.set_status("Template dihapus");
    }

    fn start_typing(&mut self) {
        // Tk's Text.get("1.0", END) always carries one trailing newline.
        let contents = format!("{}\n", self.text_input);
        let mut host = GuiHost {
            shared: self.shared.clone(),
        };
        if !engine::begin(&mut host, &contents) {
            return;
        }
        self.shared.start_enabled.store(false, Ordering::SeqCst);
        std::thread::spawn(move || {
            let mut host = host;
            let _ = engine::perform_typing(&mut host, &contents);
        });
    }

    fn stop_typing(&mut self) {
        let mut host = GuiHost {
            shared: self.shared.clone(),
        };
        engine::stop_typing(&mut host);
    }

    fn change_theme(&mut self, mode: ThemeMode) {
        self.theme = mode;
        if store::write_theme(&self.theme_path, mode).is_err() {
            self.set_status("Tema aktif, tetapi pilihan tidak dapat disimpan");
        }
    }

    fn apply_visuals(&mut self, ctx: &egui::Context) {
        if self.applied_theme == Some(self.theme) {
            return;
        }
        self.applied_theme = Some(self.theme);
        // Tkinter uses the standard Windows light titlebar in both themes.
        ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(SystemTheme::Light));
        let mut v = if self.theme == ThemeMode::Dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        if self.theme == ThemeMode::Dark {
            v.panel_fill = BLACK;
            v.window_fill = BLACK;
            v.extreme_bg_color = INPUT;
            v.override_text_color = Some(WHITE);
            v.weak_text_color = Some(MUTED);
            v.selection.bg_fill = ORANGE;
            v.selection.stroke = Stroke::new(1.0, BLACK);
            v.text_cursor.stroke = Stroke::new(1.5, ORANGE);
        } else {
            v.panel_fill = PANEL_LIGHT;
            v.window_fill = PANEL_LIGHT;
            v.extreme_bg_color = Color32::WHITE;
            v.override_text_color = Some(Color32::BLACK);
        }
        ctx.set_visuals(v);
    }

    fn dark(&self) -> bool {
        self.theme == ThemeMode::Dark
    }
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let mut changed = false;
    if let Ok(bytes) = std::fs::read("C:\\Windows\\Fonts\\segoeui.ttf") {
        fonts
            .font_data
            .insert("segoe".into(), Arc::new(egui::FontData::from_owned(bytes)));
        fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, "segoe".into());
        changed = true;
    }
    let bold_family = egui::FontFamily::Name("bold".into());
    if let Ok(bytes) = std::fs::read("C:\\Windows\\Fonts\\segoeuib.ttf") {
        fonts.font_data.insert(
            "segoe_bold".into(),
            Arc::new(egui::FontData::from_owned(bytes)),
        );
        let mut chain = vec!["segoe_bold".to_string()];
        if let Some(prop) = fonts.families.get(&egui::FontFamily::Proportional) {
            chain.extend(prop.iter().cloned());
        }
        fonts.families.insert(bold_family, chain);
        changed = true;
    } else if let Some(prop) = fonts.families.get(&egui::FontFamily::Proportional).cloned() {
        fonts.families.insert(bold_family, prop);
        changed = true;
    }
    if changed {
        ctx.set_fonts(fonts);
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.apply_visuals(&ctx);
        if self.applied_on_top != Some(self.always_on_top) {
            self.applied_on_top = Some(self.always_on_top);
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(if self.always_on_top {
                egui::WindowLevel::AlwaysOnTop
            } else {
                egui::WindowLevel::Normal
            }));
        }
        if let Some(msg) = self.startup_error.take() {
            self.error("Template tidak dapat dibaca", &msg);
        }

        let dark = self.dark();
        let bg = if dark { BLACK } else { PANEL_LIGHT };
        let fg = if dark { WHITE } else { Color32::BLACK };
        let typing = self.shared.is_typing.load(Ordering::SeqCst);
        let start_enabled = self.shared.start_enabled.load(Ordering::SeqCst);
        let status = lock_unpoison(&self.shared.status).clone();

        // Outer shell matches `ttk.Frame(root, padding=(10, 8, 10, 6))`
        let shell_frame = egui::Frame::NONE.fill(bg).inner_margin(Margin {
            left: 10,
            right: 10,
            top: 8,
            bottom: 6,
        });

        egui::CentralPanel::default()
            .frame(shell_frame)
            .show(ui, |ui| {
                // Status label packed at bottom (`padding=(1, 4, 0, 0)`)
                egui::Panel::bottom("status")
                    .frame(egui::Frame::NONE.fill(bg).inner_margin(Margin {
                        left: 1,
                        top: 6,
                        right: 0,
                        bottom: 0,
                    }))
                    .show_separator_line(false)
                    .show(ui, |ui| {
                        ui.label(RichText::new(status).font(reg_font(12.5)).color(fg));
                    });

                // Notebook fills remaining space above the status label
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE.fill(bg))
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        let next = widgets::notebook_tabs(
                            ui,
                            &["Bot Typing", "Pengaturan", "Template"],
                            self.tab.index(),
                            dark,
                        );
                        self.tab = Tab::from_index(next);
                        widgets::notebook_pane(ui, dark, |ui| match self.tab {
                            Tab::Typing => self.typing_tab(ui, start_enabled),
                            Tab::Settings => self.settings_tab(ui),
                            Tab::Template => self.template_tab(ui),
                        });
                    });
            });

        if typing || !start_enabled {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }
}

impl App {
    fn typing_tab(&mut self, ui: &mut egui::Ui, start_enabled: bool) {
        let dark = self.dark();
        let bg = if dark { BLACK } else { PANEL_LIGHT };
        let fg = if dark { WHITE } else { Color32::BLACK };

        // Bottom controls (quick template row + action buttons + countdown)
        egui::Panel::bottom("typing_controls")
            .frame(egui::Frame::NONE.fill(bg))
            .show_separator_line(false)
            .show(ui, |ui| {
                ui.add_space(7.0);
                // Quick template row
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.label(RichText::new("Template:").font(reg_font(12.5)).color(fg));
                    let names = self.store.names();
                    let btn_w = 82.0;
                    let combo_w = (ui.available_width() - btn_w - 6.0).max(100.0);
                    if let Some(picked) = widgets::tk_combobox(
                        ui,
                        "quick_tpl",
                        combo_w,
                        &self.quick_name,
                        &names,
                        dark,
                    ) {
                        self.quick_name = picked;
                    }
                    if widgets::ttk_button(ui, "Tampilkan", dark, Some(btn_w), false) {
                        self.apply_template();
                    }
                });

                ui.add_space(7.0);
                // Action buttons + Selalu di atas
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 7.0;
                    let start_style = if dark {
                        BtnStyle {
                            fill: ORANGE,
                            hover_fill: ORANGE_HOVER,
                            fg: BLACK,
                            disabled_fg: DISABLED_DARK,
                            bold: true,
                            dark,
                        }
                    } else {
                        BtnStyle {
                            fill: Color32::from_rgb(0x4c, 0xaf, 0x50),
                            hover_fill: Color32::from_rgb(0x43, 0xa0, 0x47),
                            fg: Color32::WHITE,
                            disabled_fg: DISABLED_LIGHT,
                            bold: true,
                            dark,
                        }
                    };
                    if widgets::tk_action_button(ui, "Mulai Mengetik", start_style, start_enabled) {
                        self.start_typing();
                    }

                    let stop_style = if dark {
                        BtnStyle {
                            fill: SURFACE,
                            hover_fill: SURFACE_HOVER,
                            fg: WHITE,
                            disabled_fg: DISABLED_DARK,
                            bold: false,
                            dark,
                        }
                    } else {
                        BtnStyle {
                            fill: Color32::from_rgb(0xf4, 0x43, 0x36),
                            hover_fill: Color32::from_rgb(0xe5, 0x39, 0x35),
                            fg: Color32::WHITE,
                            disabled_fg: DISABLED_LIGHT,
                            bold: false,
                            dark,
                        }
                    };
                    if widgets::tk_action_button(ui, "Berhenti", stop_style, !start_enabled) {
                        self.stop_typing();
                    }

                    let clear_style = if dark {
                        BtnStyle {
                            fill: SURFACE,
                            hover_fill: SURFACE_HOVER,
                            fg: WHITE,
                            disabled_fg: DISABLED_DARK,
                            bold: false,
                            dark,
                        }
                    } else {
                        BtnStyle {
                            fill: Color32::from_rgb(0x21, 0x96, 0xf3),
                            hover_fill: Color32::from_rgb(0x1e, 0x88, 0xe5),
                            fg: Color32::WHITE,
                            disabled_fg: DISABLED_LIGHT,
                            bold: false,
                            dark,
                        }
                    };
                    if widgets::tk_action_button(ui, "Bersihkan", clear_style, true) {
                        self.text_input.clear();
                        self.set_status("Teks Dibersihkan");
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        widgets::tk_checkbox(ui, &mut self.always_on_top, "Selalu di atas", dark);
                    });
                });

                ui.add_space(6.0);
                // Countdown row
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    ui.label(
                        RichText::new("Mulai setelah")
                            .font(reg_font(12.5))
                            .color(fg),
                    );
                    let mut v = lock_unpoison(&self.shared.vars).delay.clone();
                    if widgets::tk_spinbox(ui, &mut v, 1.0, 10.0, 1.0, 48.0, dark) {
                        lock_unpoison(&self.shared.vars).delay = v;
                    }
                    ui.label(RichText::new("detik").font(reg_font(12.5)).color(fg));
                });
            });

        // Main editor fills remaining height
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(bg))
            .show(ui, |ui| {
                ui.label(
                    RichText::new("Masukkan Teks Untuk Diketik:")
                        .font(bold_font(14.5))
                        .color(fg),
                );
                ui.add_space(6.0);
                let h = ui.available_height();
                widgets::tk_scrolled_text(
                    ui,
                    "main_editor",
                    &mut self.text_input,
                    h,
                    dark,
                    false,
                    Vec2::new(10.0, 9.0),
                );
            });
    }

    fn settings_tab(&mut self, ui: &mut egui::Ui) {
        let dark = self.dark();
        let fg = if dark { WHITE } else { Color32::BLACK };
        let method_labels: Vec<String> = METHODS.iter().map(|(l, _)| (*l).to_string()).collect();

        widgets::tk_label_frame(ui, "Metode pengetikan", dark, 0.0, |ui| {
            let cur = Method::from_value(&lock_unpoison(&self.shared.vars).method)
                .unwrap_or(Method::Batch);
            let cur_label = METHODS
                .iter()
                .find(|(_, m)| *m == cur)
                .map(|(l, _)| *l)
                .unwrap_or("");
            let w = ui.available_width();
            if let Some(picked) =
                widgets::tk_combobox(ui, "method_select", w, cur_label, &method_labels, dark)
                && let Some((_, m)) = METHODS.iter().find(|(l, _)| *l == picked)
            {
                lock_unpoison(&self.shared.vars).method = m.value().to_string();
            }
        });

        ui.add_space(8.0);
        let col_gap = 10.0;
        let col_w = ((ui.available_width() - col_gap) * 0.5).max(120.0);
        let group_h = if dark { 112.0 } else { 126.0 };

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = col_gap;
            ui.allocate_ui(Vec2::new(col_w, group_h), |ui| {
                widgets::tk_label_frame(ui, "Karakter", dark, group_h, |ui| {
                    ui.label(
                        RichText::new("Delay per karakter (detik)")
                            .font(reg_font(12.5))
                            .color(fg),
                    );
                    ui.add_space(5.0);
                    let mut v = lock_unpoison(&self.shared.vars).speed.clone();
                    if widgets::tk_spinbox(ui, &mut v, 0.0001, 0.1, 0.001, 108.0, dark) {
                        lock_unpoison(&self.shared.vars).speed = v;
                    }
                });
            });
            ui.allocate_ui(Vec2::new(col_w, group_h), |ui| {
                widgets::tk_label_frame(ui, "Batch", dark, group_h, |ui| {
                    ui.label(
                        RichText::new("Ukuran batch (karakter)")
                            .font(reg_font(12.5))
                            .color(fg),
                    );
                    ui.add_space(5.0);
                    let mut v = lock_unpoison(&self.shared.vars).batch_size.clone();
                    if widgets::tk_spinbox(ui, &mut v, 5.0, 50.0, 1.0, 108.0, dark) {
                        lock_unpoison(&self.shared.vars).batch_size = v;
                    }
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new("Delay antar batch (detik)")
                            .font(reg_font(12.5))
                            .color(fg),
                    );
                    ui.add_space(4.0);
                    let mut v = lock_unpoison(&self.shared.vars).batch_delay.clone();
                    if widgets::tk_spinbox(ui, &mut v, 0.001, 0.1, 0.001, 108.0, dark) {
                        lock_unpoison(&self.shared.vars).batch_delay = v;
                    }
                });
            });
        });

        ui.add_space(8.0);
        widgets::tk_label_frame(ui, "Tema", dark, 0.0, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 14.0;
                if widgets::tk_radio(ui, self.theme == ThemeMode::Dark, "Oranye Hitam", dark)
                    && self.theme != ThemeMode::Dark
                {
                    self.change_theme(ThemeMode::Dark);
                }
                if widgets::tk_radio(ui, self.theme == ThemeMode::Default, "Default", dark)
                    && self.theme != ThemeMode::Default
                {
                    self.change_theme(ThemeMode::Default);
                }
            });
        });
    }

    fn template_tab(&mut self, ui: &mut egui::Ui) {
        let dark = self.dark();
        let bg = if dark { BLACK } else { PANEL_LIGHT };
        let fg = if dark { WHITE } else { Color32::BLACK };

        egui::Panel::bottom("template_actions")
            .frame(egui::Frame::NONE.fill(bg))
            .show_separator_line(false)
            .show(ui, |ui| {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    let bw = if dark { None } else { Some(88.0) };
                    if widgets::ttk_button(ui, "Baru", dark, bw, false) {
                        self.new_template();
                    }
                    if widgets::ttk_button(ui, "Simpan", dark, bw, false) {
                        self.save_template();
                    }
                    if widgets::ttk_button(ui, "Hapus", dark, bw, false) {
                        self.delete_template();
                    }
                });
                ui.add_space(5.0);
                let full_w = ui.available_width();
                if widgets::ttk_button(ui, "Tampilkan di Bot Typing", dark, Some(full_w), true) {
                    self.apply_editor_template();
                }
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(bg))
            .show(ui, |ui| {
                ui.label(
                    RichText::new("Pilih template tersimpan:")
                        .font(reg_font(12.5))
                        .color(fg),
                );
                ui.add_space(3.0);
                let names = self.store.names();
                let full_w = ui.available_width();
                if let Some(picked) = widgets::tk_combobox(
                    ui,
                    "tpl_select",
                    full_w,
                    &self.selected_name,
                    &names,
                    dark,
                ) {
                    self.selected_name = picked;
                    self.select_template();
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    ui.label(RichText::new("Nama:").font(reg_font(12.5)).color(fg));
                    let w = ui.available_width();
                    widgets::tk_entry(ui, &mut self.name, w, dark);
                });
                ui.add_space(6.0);
                let h = ui.available_height();
                widgets::tk_scrolled_text(
                    ui,
                    "tpl_editor",
                    &mut self.tpl_text,
                    h,
                    dark,
                    true,
                    Vec2::new(6.0, 5.0),
                );
            });
    }
}
