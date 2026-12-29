//! Custom egui widgets styled to match Tkinter (`vista` default theme and
//! `rori-dark` clam theme from `Rekonstruksi/interface.py`, `templates.py`,
//! and `themes.py`) pixel-for-pixel: sharp notebook tabs + framed page,
//! unified spinboxes, sharp comboboxes, classic 3D action buttons, Windows
//! LabelFrames, checkboxes, radio buttons, and always-visible scrollbars.

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontFamily, FontId, Layout, Margin, Order, Pos2,
    Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2,
};

pub const ORANGE: Color32 = Color32::from_rgb(0xff, 0x76, 0x24);
pub const ORANGE_HOVER: Color32 = Color32::from_rgb(0xff, 0x9a, 0x57);
pub const BLACK: Color32 = Color32::from_rgb(0x11, 0x11, 0x11);
pub const SURFACE: Color32 = Color32::from_rgb(0x20, 0x20, 0x20);
pub const SURFACE_HOVER: Color32 = Color32::from_rgb(0x42, 0x42, 0x42);
pub const INPUT: Color32 = Color32::from_rgb(0x29, 0x29, 0x29);
pub const WHITE: Color32 = Color32::from_rgb(0xf8, 0xf8, 0xf8);
pub const MUTED: Color32 = Color32::from_rgb(0xa5, 0xa5, 0xa5);
pub const DISABLED_DARK: Color32 = Color32::from_rgb(0x89, 0x89, 0x89);
pub const DISABLED_LIGHT: Color32 = Color32::from_rgb(0xee, 0xee, 0xee);
pub const PANEL_LIGHT: Color32 = Color32::from_rgb(0xf0, 0xf0, 0xf0);
pub const BORDER_DARK: Color32 = Color32::from_rgb(0xb8, 0xb8, 0xb8);
pub const BORDER_DARK_SOFT: Color32 = Color32::from_rgb(0x55, 0x55, 0x55);
pub const BORDER_LIGHT: Color32 = Color32::from_rgb(0xd8, 0xd8, 0xd8);
pub const FIELD_BORDER_LIGHT: Color32 = Color32::from_rgb(0x7a, 0x7a, 0x7a);
pub const WIN_BLUE: Color32 = Color32::from_rgb(0x00, 0x67, 0xc0);

pub fn bold_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

pub fn reg_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub struct BtnStyle {
    pub fill: Color32,
    pub hover_fill: Color32,
    pub fg: Color32,
    pub disabled_fg: Color32,
    pub bold: bool,
    pub dark: bool,
}

/// Classic Tkinter `tk.Button` with sharp corners and 3D raised bevel.
pub fn tk_action_button(ui: &mut Ui, text: &str, style: BtnStyle, enabled: bool) -> bool {
    let font = if style.bold {
        bold_font(12.5)
    } else {
        reg_font(12.5)
    };
    let galley = ui.painter().layout_no_wrap(
        text.to_string(),
        font,
        if enabled { style.fg } else { style.disabled_fg },
    );
    let desired = Vec2::new((galley.size().x + 22.0).max(68.0), 30.0);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(desired, sense);
    let p = ui.painter();

    let bg = if enabled && (resp.hovered() || resp.is_pointer_button_down_on()) {
        style.hover_fill
    } else {
        style.fill
    };
    p.rect_filled(rect, CornerRadius::ZERO, bg);

    if style.dark {
        let border = if style.fill == ORANGE {
            Color32::from_rgb(0xd4, 0x62, 0x1e)
        } else {
            Color32::from_rgb(0x6e, 0x6e, 0x6e)
        };
        p.rect_stroke(
            rect,
            CornerRadius::ZERO,
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
    } else {
        // Classic Windows/Tk RAISED 2px bevel
        let hi = Color32::from_rgba_unmultiplied(255, 255, 255, 110);
        let lo = Color32::from_rgb(0x22, 0x22, 0x22);
        let pressed = enabled && resp.is_pointer_button_down_on();
        let (tl, br) = if pressed { (lo, hi) } else { (hi, lo) };
        p.line_segment([rect.left_top(), rect.right_top()], Stroke::new(1.5, tl));
        p.line_segment([rect.left_top(), rect.left_bottom()], Stroke::new(1.5, tl));
        p.line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            Stroke::new(1.5, br),
        );
        p.line_segment(
            [rect.right_top(), rect.right_bottom()],
            Stroke::new(1.5, br),
        );
    }

    let text_pos = rect.center() - galley.size() * 0.5;
    p.galley(text_pos, galley, Color32::TRANSPARENT);
    enabled && resp.clicked()
}

/// Standard `ttk.Button` matching `rori-dark` (dark surface, orange hover) and Windows `vista`.
pub fn ttk_button(
    ui: &mut Ui,
    text: &str,
    dark: bool,
    width: Option<f32>,
    left_align_dark: bool,
) -> bool {
    let font = reg_font(12.5);
    let galley_probe = ui
        .painter()
        .layout_no_wrap(text.to_string(), font.clone(), WHITE);
    let w = width.unwrap_or_else(|| (galley_probe.size().x + 22.0).max(58.0));
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::click());
    let p = ui.painter();
    let hovered = resp.hovered();

    let (bg, fg, border, radius) = if dark {
        if hovered {
            (ORANGE, BLACK, ORANGE, CornerRadius::ZERO)
        } else {
            (
                SURFACE,
                WHITE,
                Color32::from_rgb(0x3a, 0x3a, 0x3a),
                CornerRadius::ZERO,
            )
        }
    } else if hovered {
        (
            Color32::from_rgb(0xe5, 0xf1, 0xfb),
            Color32::BLACK,
            Color32::from_rgb(0x00, 0x78, 0xd7),
            CornerRadius::same(2),
        )
    } else {
        (
            Color32::from_rgb(0xfd, 0xfd, 0xfd),
            Color32::BLACK,
            Color32::from_rgb(0xad, 0xad, 0xad),
            CornerRadius::same(2),
        )
    };

    p.rect_filled(rect, radius, bg);
    p.rect_stroke(rect, radius, Stroke::new(1.0, border), StrokeKind::Inside);

    let galley = p.layout_no_wrap(text.to_string(), font, fg);
    let pos = if dark && left_align_dark {
        Pos2::new(rect.left() + 8.0, rect.center().y - galley.size().y * 0.5)
    } else {
        rect.center() - galley.size() * 0.5
    };
    p.galley(pos, galley, Color32::TRANSPARENT);
    resp.clicked()
}

/// Draw the 3 connected `ttk.Notebook` tabs and return the active tab index.
pub fn notebook_tabs(ui: &mut Ui, labels: &[&str], active: usize, dark: bool) -> usize {
    let mut selected = active;
    let tab_h = 28.0;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for (i, &label) in labels.iter().enumerate() {
            let is_sel = i == active;
            let font = reg_font(12.5);
            let probe = ui
                .painter()
                .layout_no_wrap(label.to_string(), font.clone(), WHITE);
            let w = (probe.size().x + 28.0).max(94.0);
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, tab_h), Sense::click());
            if resp.clicked() {
                selected = i;
            }
            let p = ui.painter();
            let draw_rect = if is_sel {
                rect
            } else {
                Rect::from_min_max(Pos2::new(rect.left(), rect.top() + 2.0), rect.max)
            };

            let (bg, fg, border) = if dark {
                if is_sel {
                    (ORANGE, BLACK, BORDER_DARK)
                } else if resp.hovered() {
                    (Color32::from_rgb(0x3b, 0x3b, 0x3b), WHITE, BORDER_DARK)
                } else {
                    (SURFACE, WHITE, BORDER_DARK)
                }
            } else if is_sel {
                (Color32::WHITE, Color32::BLACK, BORDER_LIGHT)
            } else {
                (PANEL_LIGHT, Color32::BLACK, BORDER_LIGHT)
            };

            p.rect_filled(draw_rect, CornerRadius::ZERO, bg);
            let st = Stroke::new(1.0, border);
            // Top, left, right borders (no bottom border on selected tab so it merges with pane)
            p.line_segment([draw_rect.left_top(), draw_rect.right_top()], st);
            p.line_segment([draw_rect.left_top(), draw_rect.left_bottom()], st);
            p.line_segment([draw_rect.right_top(), draw_rect.right_bottom()], st);
            if !is_sel {
                p.line_segment([draw_rect.left_bottom(), draw_rect.right_bottom()], st);
            }

            let galley = p.layout_no_wrap(label.to_string(), font, fg);
            p.galley(
                draw_rect.center() - galley.size() * 0.5,
                galley,
                Color32::TRANSPARENT,
            );
        }
    });
    selected
}

/// Framed `ttk.Notebook` body pane connecting seamlessly beneath the tabs.
pub fn notebook_pane(ui: &mut Ui, dark: bool, add_contents: impl FnOnce(&mut Ui)) {
    let border = if dark { BORDER_DARK } else { BORDER_LIGHT };
    let fill = if dark { BLACK } else { PANEL_LIGHT };
    egui::Frame::NONE
        .fill(fill)
        .stroke(Stroke::new(1.0, border))
        .inner_margin(Margin::same(8))
        .show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            add_contents(ui);
        });
}

/// Sharp readonly `ttk.Combobox` matching `rori-dark` (orange arrow) and Windows `vista`.
pub fn tk_combobox(
    ui: &mut Ui,
    id_salt: &str,
    width: f32,
    selected: &str,
    items: &[String],
    dark: bool,
) -> Option<String> {
    let id = ui.make_persistent_id(id_salt);
    let open_id = id.with("open");
    let mut is_open = ui.data_mut(|d| d.get_temp::<bool>(open_id).unwrap_or(false));

    let height = 24.0;
    let arrow_w = 18.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width.max(60.0), height), Sense::click());
    if resp.clicked() {
        is_open = !is_open;
    }

    let p = ui.painter();
    let (field_bg, text_fg, border_col, arrow_bg, arrow_col) = if dark {
        (INPUT, WHITE, BORDER_DARK, SURFACE, ORANGE)
    } else {
        (
            Color32::WHITE,
            Color32::BLACK,
            FIELD_BORDER_LIGHT,
            Color32::WHITE,
            Color32::from_rgb(0x44, 0x44, 0x44),
        )
    };

    p.rect_filled(rect, CornerRadius::ZERO, field_bg);
    let arrow_rect = Rect::from_min_max(Pos2::new(rect.right() - arrow_w, rect.top()), rect.max);
    p.rect_filled(arrow_rect, CornerRadius::ZERO, arrow_bg);

    p.rect_stroke(
        rect,
        CornerRadius::ZERO,
        Stroke::new(1.0, border_col),
        StrokeKind::Inside,
    );
    if dark {
        p.line_segment(
            [arrow_rect.left_top(), arrow_rect.left_bottom()],
            Stroke::new(1.0, border_col),
        );
    }

    // Selected text clipped inside the field portion
    let text_rect = Rect::from_min_max(
        Pos2::new(rect.left() + 5.0, rect.top()),
        Pos2::new(arrow_rect.left() - 3.0, rect.bottom()),
    );
    let clipped = ui.painter().with_clip_rect(text_rect);
    clipped.text(
        Pos2::new(text_rect.left(), text_rect.center().y),
        Align2::LEFT_CENTER,
        selected,
        reg_font(12.5),
        text_fg,
    );

    // Arrow triangle or chevron
    let c = arrow_rect.center();
    if dark {
        p.add(egui::Shape::convex_polygon(
            vec![
                Pos2::new(c.x - 4.0, c.y - 2.0),
                Pos2::new(c.x + 4.0, c.y - 2.0),
                Pos2::new(c.x, c.y + 3.0),
            ],
            arrow_col,
            Stroke::NONE,
        ));
    } else {
        let st = Stroke::new(1.2, arrow_col);
        p.line_segment(
            [Pos2::new(c.x - 4.0, c.y - 2.0), Pos2::new(c.x, c.y + 2.5)],
            st,
        );
        p.line_segment(
            [Pos2::new(c.x, c.y + 2.5), Pos2::new(c.x + 4.0, c.y - 2.0)],
            st,
        );
    }

    let mut picked: Option<String> = None;
    if is_open {
        let area_resp = egui::Area::new(id.with("popup"))
            .order(Order::Foreground)
            .fixed_pos(Pos2::new(rect.left(), rect.bottom()))
            .show(ui.ctx(), |ui| {
                egui::Frame::NONE
                    .fill(field_bg)
                    .stroke(Stroke::new(1.0, border_col))
                    .show(ui, |ui| {
                        ui.set_width(rect.width());
                        egui::ScrollArea::vertical()
                            .max_height(180.0)
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing.y = 0.0;
                                if items.is_empty() {
                                    ui.add_space(4.0);
                                }
                                for item in items {
                                    let (ir, iresp) = ui.allocate_exact_size(
                                        Vec2::new(rect.width(), 22.0),
                                        Sense::click(),
                                    );
                                    let is_cur = item == selected;
                                    let (ibg, ifg) = if iresp.hovered() || is_cur {
                                        if dark {
                                            (ORANGE, BLACK)
                                        } else {
                                            (Color32::from_rgb(0x00, 0x78, 0xd7), Color32::WHITE)
                                        }
                                    } else {
                                        (field_bg, text_fg)
                                    };
                                    ui.painter().rect_filled(ir, CornerRadius::ZERO, ibg);
                                    ui.painter().text(
                                        Pos2::new(ir.left() + 5.0, ir.center().y),
                                        Align2::LEFT_CENTER,
                                        item,
                                        reg_font(12.5),
                                        ifg,
                                    );
                                    if iresp.clicked() {
                                        picked = Some(item.clone());
                                        is_open = false;
                                    }
                                }
                            });
                    });
            });

        // Close popup if clicked outside both combobox and popup
        if ui.input(|i| i.pointer.any_click())
            && let Some(pos) = ui.input(|i| i.pointer.interact_pos())
            && !rect.contains(pos)
            && !area_resp.response.rect.contains(pos)
        {
            is_open = false;
        }
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            is_open = false;
        }
    }

    ui.data_mut(|d| d.insert_temp(open_id, is_open));
    picked
}

/// Unified sharp `ttk.Spinbox`: text field + stacked compact ▲/▼ inside one border.
pub fn tk_spinbox(
    ui: &mut Ui,
    value: &mut String,
    min: f64,
    max: f64,
    inc: f64,
    width: f32,
    dark: bool,
) -> bool {
    let total_h = 24.0;
    let arrow_w = 16.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, total_h), Sense::hover());

    let (field_bg, border_col, btn_bg, arrow_col) = if dark {
        (INPUT, BORDER_DARK, SURFACE, ORANGE)
    } else {
        (
            Color32::WHITE,
            FIELD_BORDER_LIGHT,
            Color32::from_rgb(0xf0, 0xf0, 0xf0),
            Color32::BLACK,
        )
    };

    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::ZERO, field_bg);

    let edit_rect = Rect::from_min_max(
        Pos2::new(rect.left() + 2.0, rect.top() + 2.0),
        Pos2::new(rect.right() - arrow_w - 1.0, rect.bottom() - 2.0),
    );
    let mut changed = false;
    {
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(edit_rect));
        let r = child.add_sized(
            edit_rect.size(),
            egui::TextEdit::singleline(value)
                .frame(egui::Frame::NONE)
                .font(reg_font(12.5))
                .align(Align2::LEFT_CENTER),
        );
        if r.changed() {
            changed = true;
        }
    }

    let up_rect = Rect::from_min_max(
        Pos2::new(rect.right() - arrow_w, rect.top()),
        Pos2::new(rect.right(), rect.center().y),
    );
    let dn_rect = Rect::from_min_max(Pos2::new(rect.right() - arrow_w, rect.center().y), rect.max);

    let up_resp = ui.interact(
        up_rect,
        ui.scope_id()
            .with(("spin_up", rect.left() as i32, rect.top() as i32)),
        Sense::click(),
    );
    let dn_resp = ui.interact(
        dn_rect,
        ui.scope_id()
            .with(("spin_dn", rect.left() as i32, rect.top() as i32)),
        Sense::click(),
    );

    let p = ui.painter();
    for (r, is_up, hovered) in [
        (up_rect, true, up_resp.hovered()),
        (dn_rect, false, dn_resp.hovered()),
    ] {
        let bg = if hovered {
            if dark {
                SURFACE_HOVER
            } else {
                Color32::from_rgb(0xe0, 0xe0, 0xe0)
            }
        } else {
            btn_bg
        };
        p.rect_filled(r, CornerRadius::ZERO, bg);
        p.rect_stroke(
            r,
            CornerRadius::ZERO,
            Stroke::new(1.0, border_col),
            StrokeKind::Inside,
        );
        let c = r.center();
        let pts = if is_up {
            vec![
                Pos2::new(c.x - 3.5, c.y + 2.0),
                Pos2::new(c.x + 3.5, c.y + 2.0),
                Pos2::new(c.x, c.y - 2.0),
            ]
        } else {
            vec![
                Pos2::new(c.x - 3.5, c.y - 2.0),
                Pos2::new(c.x + 3.5, c.y - 2.0),
                Pos2::new(c.x, c.y + 2.0),
            ]
        };
        p.add(egui::Shape::convex_polygon(pts, arrow_col, Stroke::NONE));
    }

    p.rect_stroke(
        rect,
        CornerRadius::ZERO,
        Stroke::new(1.0, border_col),
        StrokeKind::Inside,
    );

    let step = if up_resp.clicked() {
        inc
    } else if dn_resp.clicked() {
        -inc
    } else {
        0.0
    };
    if step != 0.0 {
        let cur = value.trim().parse::<f64>().unwrap_or(min);
        let next = (cur + step).clamp(min, max);
        *value = format_number(next, inc);
        changed = true;
    }
    changed
}

fn format_number(v: f64, inc: f64) -> String {
    if inc.fract() == 0.0 {
        return format!("{}", v as i64);
    }
    let s = format!("{:.6}", v);
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Sharp singleline `ttk.Entry`.
pub fn tk_entry(ui: &mut Ui, value: &mut String, width: f32, dark: bool) {
    let height = 24.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width.max(40.0), height), Sense::hover());
    let (bg, border) = if dark {
        (INPUT, BORDER_DARK)
    } else {
        (Color32::WHITE, FIELD_BORDER_LIGHT)
    };
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::ZERO, bg);
    let inner = rect.shrink2(Vec2::new(5.0, 2.0));
    {
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner));
        child.add_sized(
            inner.size(),
            egui::TextEdit::singleline(value)
                .frame(egui::Frame::NONE)
                .font(reg_font(12.5))
                .align(Align2::LEFT_CENTER),
        );
    }
    ui.painter().rect_stroke(
        rect,
        CornerRadius::ZERO,
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
}

/// Sharp multiline `ScrolledText` with an always-visible classic right scrollbar strip.
pub fn tk_scrolled_text(
    ui: &mut Ui,
    id_salt: &str,
    text: &mut String,
    height: f32,
    dark: bool,
    bordered: bool,
    pad: Vec2,
) {
    let total_w = ui.available_width().max(80.0);
    let h = height.max(48.0);
    let sb_w = 16.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(total_w, h), Sense::hover());

    let bg = if dark { INPUT } else { Color32::WHITE };
    let border = if dark {
        BORDER_DARK_SOFT
    } else {
        Color32::from_rgb(0xb0, 0xb0, 0xb0)
    };

    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::ZERO, bg);

    // Always-visible classic scrollbar track on the right edge (matching Tk ScrolledText)
    let sb_rect = Rect::from_min_max(Pos2::new(rect.right() - sb_w, rect.top()), rect.max);
    p.rect_filled(
        sb_rect,
        CornerRadius::ZERO,
        Color32::from_rgb(0xf0, 0xf0, 0xf0),
    );
    let tri_col = Color32::from_rgb(0x88, 0x88, 0x88);
    let top_c = Pos2::new(sb_rect.center().x, sb_rect.top() + 9.0);
    let bot_c = Pos2::new(sb_rect.center().x, sb_rect.bottom() - 9.0);
    p.add(egui::Shape::convex_polygon(
        vec![
            Pos2::new(top_c.x - 4.0, top_c.y + 2.5),
            Pos2::new(top_c.x + 4.0, top_c.y + 2.5),
            Pos2::new(top_c.x, top_c.y - 2.5),
        ],
        tri_col,
        Stroke::NONE,
    ));
    p.add(egui::Shape::convex_polygon(
        vec![
            Pos2::new(bot_c.x - 4.0, bot_c.y - 2.5),
            Pos2::new(bot_c.x + 4.0, bot_c.y - 2.5),
            Pos2::new(bot_c.x, bot_c.y + 2.5),
        ],
        tri_col,
        Stroke::NONE,
    ));

    let text_rect = Rect::from_min_max(
        Pos2::new(rect.left() + pad.x, rect.top() + pad.y),
        Pos2::new(sb_rect.left() - pad.x.min(4.0), rect.bottom() - pad.y),
    );
    {
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(text_rect));
        egui::ScrollArea::vertical()
            .id_salt(id_salt)
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(&mut child, |ui| {
                ui.add_sized(
                    text_rect.size(),
                    egui::TextEdit::multiline(text)
                        .frame(egui::Frame::NONE)
                        .font(reg_font(13.0)),
                );
            });
    }

    if bordered {
        ui.painter().rect_stroke(
            rect,
            CornerRadius::ZERO,
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
    }
}

/// Classic `ttk.Checkbutton` matching `rori-dark` clam (`[x]`) and Windows `vista` blue check.
pub fn tk_checkbox(ui: &mut Ui, checked: &mut bool, label: &str, dark: bool) {
    let font = reg_font(12.5);
    let fg = if dark { WHITE } else { Color32::BLACK };
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, fg);
    let box_sz = if dark { 12.0 } else { 14.0 };
    let gap = if dark { 5.0 } else { 6.0 };
    let desired = Vec2::new(
        box_sz + gap + galley.size().x,
        galley.size().y.max(box_sz) + 2.0,
    );
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    if resp.clicked() {
        *checked = !*checked;
    }

    let p = ui.painter();
    let box_rect = Rect::from_min_size(
        Pos2::new(rect.left(), rect.center().y - box_sz * 0.5),
        Vec2::splat(box_sz),
    );

    if dark {
        if *checked {
            p.rect_filled(box_rect, CornerRadius::ZERO, Color32::WHITE);
            let st = Stroke::new(1.8, Color32::BLACK);
            let b = box_rect.shrink(2.5);
            p.line_segment([b.left_top(), b.right_bottom()], st);
            p.line_segment([b.right_top(), b.left_bottom()], st);
        } else {
            p.rect_filled(box_rect, CornerRadius::ZERO, INPUT);
            p.rect_stroke(
                box_rect,
                CornerRadius::ZERO,
                Stroke::new(1.0, BORDER_DARK),
                StrokeKind::Inside,
            );
        }
    } else if *checked {
        p.rect_filled(box_rect, CornerRadius::same(2), WIN_BLUE);
        let st = Stroke::new(1.8, Color32::WHITE);
        let c = box_rect.center();
        p.line_segment(
            [Pos2::new(c.x - 3.5, c.y), Pos2::new(c.x - 1.0, c.y + 3.0)],
            st,
        );
        p.line_segment(
            [
                Pos2::new(c.x - 1.0, c.y + 3.0),
                Pos2::new(c.x + 4.0, c.y - 3.0),
            ],
            st,
        );
    } else {
        p.rect_filled(box_rect, CornerRadius::same(2), Color32::WHITE);
        p.rect_stroke(
            box_rect,
            CornerRadius::same(2),
            Stroke::new(1.0, FIELD_BORDER_LIGHT),
            StrokeKind::Inside,
        );
    }

    p.galley(
        Pos2::new(
            box_rect.right() + gap,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        Color32::TRANSPARENT,
    );
}

/// Classic `ttk.Radiobutton` matching `rori-dark` clam and Windows `vista`.
pub fn tk_radio(ui: &mut Ui, selected: bool, label: &str, dark: bool) -> bool {
    let font = reg_font(12.5);
    let fg = if dark { WHITE } else { Color32::BLACK };
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, fg);
    let r = if dark { 5.5 } else { 6.5 };
    let gap = if dark { 5.0 } else { 6.0 };
    let desired = Vec2::new(
        r * 2.0 + gap + galley.size().x,
        galley.size().y.max(r * 2.0) + 2.0,
    );
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    let p = ui.painter();
    let center = Pos2::new(rect.left() + r, rect.center().y);

    if dark {
        p.circle_filled(center, r, Color32::WHITE);
        if selected {
            p.circle_filled(center, 2.5, Color32::BLACK);
        }
    } else if selected {
        p.circle_filled(center, r, WIN_BLUE);
        p.circle_filled(center, 2.8, Color32::WHITE);
    } else {
        p.circle_filled(center, r, Color32::WHITE);
        p.circle_stroke(center, r, Stroke::new(1.0, FIELD_BORDER_LIGHT));
    }

    p.galley(
        Pos2::new(
            rect.left() + r * 2.0 + gap,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        Color32::TRANSPARENT,
    );
    resp.clicked()
}

/// Classic `ttk.LabelFrame` (GroupBox): in Default mode draws a sharp border with
/// the title breaking the top border line; in Dark mode matches `rori-dark` (`clam`)
/// orange title over black background.
pub fn tk_label_frame(
    ui: &mut Ui,
    title: &str,
    dark: bool,
    min_height: f32,
    add_contents: impl FnOnce(&mut Ui),
) {
    let heading_col = if dark { ORANGE } else { Color32::BLACK };
    let width = ui.available_width();
    if dark {
        ui.vertical(|ui| {
            ui.set_width(width);
            ui.label(RichText::new(title).color(heading_col).size(12.5));
            ui.add_space(4.0);
            let inner = egui::Frame::NONE
                .inner_margin(Margin {
                    left: 4,
                    right: 4,
                    top: 0,
                    bottom: 6,
                })
                .show(ui, |ui| {
                    ui.set_min_width((width - 8.0).max(40.0));
                    if min_height > 0.0 {
                        ui.set_min_height(min_height);
                    }
                    add_contents(ui);
                });
            let _ = inner;
        });
    } else {
        // Reserve top half-line so title sits cleanly on the top border line
        let title_galley =
            ui.painter()
                .layout_no_wrap(title.to_string(), reg_font(12.5), heading_col);
        let top_offset = 7.0;
        let start_pos = ui.cursor().min;

        let resp = ui.allocate_ui_with_layout(
            Vec2::new(width, min_height.max(10.0)),
            Layout::top_down(Align::LEFT),
            |ui| {
                ui.add_space(top_offset + 10.0);
                egui::Frame::NONE
                    .inner_margin(Margin {
                        left: 9,
                        right: 9,
                        top: 0,
                        bottom: 8,
                    })
                    .show(ui, |ui| {
                        ui.set_width((width - 18.0).max(40.0));
                        if min_height > 0.0 {
                            ui.set_min_height((min_height - top_offset - 18.0).max(0.0));
                        }
                        add_contents(ui);
                    });
            },
        );

        let box_rect = Rect::from_min_max(
            Pos2::new(start_pos.x, start_pos.y + top_offset),
            Pos2::new(
                start_pos.x + width,
                resp.response.rect.bottom().max(start_pos.y + min_height),
            ),
        );
        let p = ui.painter();
        p.rect_stroke(
            box_rect,
            CornerRadius::ZERO,
            Stroke::new(1.0, BORDER_LIGHT),
            StrokeKind::Inside,
        );
        let title_rect = Rect::from_min_size(
            Pos2::new(box_rect.left() + 7.0, start_pos.y),
            Vec2::new(title_galley.size().x + 4.0, title_galley.size().y),
        );
        p.rect_filled(title_rect, CornerRadius::ZERO, PANEL_LIGHT);
        p.galley(
            Pos2::new(title_rect.left() + 2.0, title_rect.top()),
            title_galley,
            Color32::TRANSPARENT,
        );
    }
}
