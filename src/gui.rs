use crate::hid::{KeyboardClient, KeyboardState};
use crate::keymap::{KeyDef, KeyboardLayout};
use crate::protocol::{
    DEFAULT_USERD, LightMode, PRESET_COLORS, PROFILE_COUNT, PollingRate, ProfileConfig, Rgb,
    UserdPreset, parse_userd,
};
use eframe::egui::{
    self, Color32, CornerRadius, FontId, Frame, Margin, Pos2, Rect, Sense, Shape, Stroke,
    StrokeKind, Vec2,
};
use std::time::Duration;

const BG_OUTER: Color32 = Color32::from_rgb(15, 16, 20);
const BG_PANEL: Color32 = Color32::from_rgb(22, 24, 30);
const BG_CARD: Color32 = Color32::from_rgb(28, 31, 38);
const BG_BUTTON: Color32 = Color32::from_rgb(36, 40, 49);
const BORDER_SUBTLE: Color32 = Color32::from_rgb(54, 58, 70);
const ACCENT_RED: Color32 = Color32::from_rgb(214, 34, 46);
const ACCENT_RED_DARK: Color32 = Color32::from_rgb(66, 20, 26);
const TEXT_PRIMARY: Color32 = Color32::from_rgb(236, 239, 246);
const TEXT_MUTED: Color32 = Color32::from_rgb(152, 160, 176);

pub fn run_gui(force_mock: bool) -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1120.0, 720.0])
        .with_min_inner_size([940.0, 620.0])
        .with_app_id("redragon-k551")
        .with_title("K551RGB-1 V2 — Centro de Control (Español LatAm)");
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "redragon-k551",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_visuals(build_dark_carbon_theme());
            Ok(Box::new(K551App::new(force_mock)))
        }),
    )
}

fn build_dark_carbon_theme() -> egui::Visuals {
    let mut v = egui::Visuals::dark();
    v.dark_mode = true;
    v.window_fill = BG_OUTER;
    v.panel_fill = BG_PANEL;
    v.extreme_bg_color = Color32::from_rgb(12, 13, 17);
    v.faint_bg_color = BG_CARD;
    v.widgets.noninteractive.bg_fill = BG_CARD;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);

    v.widgets.inactive.bg_fill = BG_BUTTON;
    v.widgets.inactive.weak_bg_fill = BG_BUTTON;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    v.widgets.inactive.corner_radius = CornerRadius::same(5);

    v.widgets.hovered.bg_fill = Color32::from_rgb(48, 52, 64);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(48, 52, 64);
    v.widgets.hovered.bg_stroke = Stroke::new(1.2_f32, ACCENT_RED);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.widgets.hovered.corner_radius = CornerRadius::same(5);

    v.widgets.active.bg_fill = ACCENT_RED_DARK;
    v.widgets.active.weak_bg_fill = ACCENT_RED_DARK;
    v.widgets.active.bg_stroke = Stroke::new(1.4_f32, ACCENT_RED);
    v.widgets.active.corner_radius = CornerRadius::same(5);

    v.selection.bg_fill = Color32::from_rgb(175, 28, 39);
    v.selection.stroke = Stroke::new(1.0_f32, Color32::from_rgb(245, 110, 120));
    v
}

struct K551App {
    client: KeyboardClient,
    state: KeyboardState,
    layout: KeyboardLayout,
    brush_color: [u8; 3],
    presets: Vec<UserdPreset>,
    status_msg: String,
    connect_error: Option<String>,
    selected_key_idx: Option<usize>,
}

impl K551App {
    fn new(force_mock: bool) -> Self {
        let mut connect_error = None;
        let mut client = if force_mock {
            KeyboardClient::open_mock()
        } else {
            match KeyboardClient::open_real() {
                Ok(c) => c,
                Err(e) => {
                    connect_error = Some(e.to_string());
                    KeyboardClient::open_mock()
                }
            }
        };

        let presets = parse_userd(DEFAULT_USERD);
        let state = match client.read_state() {
            Ok(s) => s,
            Err(e) => {
                connect_error = Some(e.to_string());
                KeyboardState {
                    active_profile: 0,
                    global_raw: [0; 44],
                    profiles: [
                        ProfileConfig::default(),
                        ProfileConfig::default(),
                        ProfileConfig::default(),
                    ],
                    per_key_leds: vec![vec![Rgb::new(0, 0, 0); 128]; PROFILE_COUNT],
                }
            }
        };

        let status_msg = if client.is_mock() {
            "Modo simulación sin hardware (no se detectó teclado con permisos de escritura)"
                .to_string()
        } else {
            format!(
                "Conectado a {} ({:04x}:{:04x}) — Distribución Español Latino (ISO 105)",
                client.spec().name,
                client.spec().vid,
                client.spec().pid
            )
        };

        let mut app = Self {
            client,
            state,
            layout: KeyboardLayout::LatAmIso,
            brush_color: [0, 255, 128],
            presets,
            status_msg,
            connect_error,
            selected_key_idx: None,
        };
        if app.client.is_mock() && !app.presets.is_empty() {
            app.load_preset_into_buffer(0);
        }
        app
    }

    fn reconnect(&mut self) {
        match KeyboardClient::open_real() {
            Ok(mut c) => match c.read_state() {
                Ok(s) => {
                    self.status_msg = format!(
                        "Conectado a {} ({:04x}:{:04x})",
                        c.spec().name,
                        c.spec().vid,
                        c.spec().pid
                    );
                    self.client = c;
                    self.state = s;
                    self.connect_error = None;
                }
                Err(e) => {
                    self.connect_error = Some(e.to_string());
                    self.status_msg = format!("Error al leer el teclado: {e}");
                }
            },
            Err(e) => {
                self.connect_error = Some(e.to_string());
                self.status_msg = format!("Error al reconectar: {e}");
            }
        }
    }

    fn active_profile_mut(&mut self) -> &mut ProfileConfig {
        &mut self.state.profiles[self.state.active_profile]
    }

    fn apply_current_profile(&mut self) {
        let p = self.state.active_profile;
        let cfg = self.state.profiles[p].clone();
        if cfg.mode() == LightMode::CoastalCustom {
            self.apply_per_key_leds();
            return;
        }
        match self.client.write_profile(p, &cfg) {
            Ok(()) => {
                self.status_msg = format!(
                    "Perfil {} aplicado ({}, brillo {}/5, velocidad {}/5)",
                    p + 1,
                    cfg.mode().name(),
                    cfg.brightness(),
                    cfg.speed_ui()
                );
            }
            Err(e) => self.status_msg = format!("Error al aplicar perfil: {e}"),
        }
    }

    fn apply_per_key_leds(&mut self) {
        let p = self.state.active_profile;
        self.state.profiles[p].set_mode(LightMode::CoastalCustom);
        let leds = self.state.per_key_leds[p].clone();
        let cfg = self.state.profiles[p].clone();
        let lit_count = leds.iter().filter(|c| **c != Rgb::new(0, 0, 0)).count();
        match self
            .client
            .write_per_key_leds(p, &leds)
            .and_then(|()| self.client.write_profile(p, &cfg))
        {
            Ok(()) => {
                if lit_count == 0 {
                    self.status_msg = format!(
                        "Modo 20 (Coastal) enviado al Perfil {}, pero todas las teclas están en #000000 (apagadas): pintá teclas o elegí un preajuste.",
                        p + 1
                    );
                } else {
                    self.status_msg = format!(
                        "Mapa RGB por tecla enviado al Perfil {} ({lit_count} teclas encendidas — Modo 20: Coastal)",
                        p + 1
                    );
                }
            }
            Err(e) => self.status_msg = format!("Error al enviar RGB por tecla: {e}"),
        }
    }

    fn load_preset_into_buffer(&mut self, preset_idx: usize) {
        let Some(preset) = self.presets.get(preset_idx) else {
            return;
        };
        let p = self.state.active_profile;
        let buf = &mut self.state.per_key_leds[p];
        buf.fill(Rgb::new(0, 0, 0));
        for (&led_idx, &color) in &preset.leds {
            if led_idx < buf.len() {
                buf[led_idx] = color;
            }
        }
        self.state.profiles[p].set_mode(LightMode::CoastalCustom);
        self.status_msg = format!("Preajuste '{}' cargado en Perfil {}", preset.name, p + 1);
    }
}

impl eframe::App for K551App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let active_p = self.state.active_profile;
        let current_mode = self.state.profiles[active_p].mode();
        if current_mode != LightMode::CoastalCustom && current_mode != LightMode::NormallyOn {
            ctx.request_repaint_after(Duration::from_millis(33));
        }

        // Bottom status + action bar (matching original bottom Apply/Reload strip)
        egui::TopBottomPanel::bottom("bottom_bar")
            .frame(
                Frame::new()
                    .fill(BG_OUTER)
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                    .inner_margin(Margin::symmetric(14, 8)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.colored_label(TEXT_MUTED, &self.status_msg);
                    if let Some(err) = &self.connect_error {
                        ui.separator();
                        ui.colored_label(Color32::from_rgb(240, 110, 100), err);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let apply_btn = egui::Button::new(
                            egui::RichText::new("  Aplicar al teclado  ")
                                .strong()
                                .color(Color32::WHITE),
                        )
                        .fill(ACCENT_RED)
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 110, 120)))
                        .min_size(Vec2::new(150.0, 30.0));
                        if ui.add(apply_btn).clicked() {
                            self.apply_current_profile();
                        }

                        if ui
                            .add(egui::Button::new("Recargar").min_size(Vec2::new(92.0, 30.0)))
                            .clicked()
                        {
                            self.reconnect();
                        }
                    });
                });
            });

        // Left sidebar (original MITRA left wing aesthetic, WITHOUT Redragon logo)
        egui::SidePanel::left("left_wing")
            .resizable(false)
            .exact_width(240.0)
            .frame(
                Frame::new()
                    .fill(BG_OUTER)
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                    .inner_margin(Margin::same(12)),
            )
            .show(ctx, |ui| {
                // Clean device identity header (no Redragon logo)
                Frame::new()
                    .fill(BG_PANEL)
                    .stroke(Stroke::new(1.0_f32, ACCENT_RED_DARK))
                    .corner_radius(8.0)
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (badge_rect, _) =
                                ui.allocate_exact_size(Vec2::new(10.0, 32.0), Sense::hover());
                            ui.painter().rect_filled(badge_rect, 3.0, ACCENT_RED);
                            ui.add_space(4.0);
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new("K551RGB-1 V2")
                                        .size(17.0)
                                        .strong()
                                        .color(TEXT_PRIMARY),
                                );
                                ui.label(
                                    egui::RichText::new("TECLADO MECÁNICO · LATAM")
                                        .size(10.5)
                                        .color(TEXT_MUTED),
                                );
                            });
                        });
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            let (dot, txt, col) = if self.client.is_mock() {
                                ("● SIMULADO", "Sin hardware", Color32::from_rgb(235, 170, 50))
                            } else {
                                ("● CONECTADO", "USB HID", Color32::from_rgb(75, 215, 120))
                            };
                            ui.colored_label(col, dot).on_hover_text(txt);
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.small_button("Reconectar").clicked() {
                                        self.reconnect();
                                    }
                                },
                            );
                        });
                    });

                ui.add_space(12.0);
                ui.label(
                    egui::RichText::new("PERFILES DE HARDWARE")
                        .size(11.0)
                        .strong()
                        .color(TEXT_MUTED),
                );
                ui.add_space(4.0);

                for p in 0..PROFILE_COUNT {
                    let selected = self.state.active_profile == p;
                    let fill = if selected { ACCENT_RED_DARK } else { BG_CARD };
                    let stroke_col = if selected { ACCENT_RED } else { BORDER_SUBTLE };
                    let mode_label = self.state.profiles[p].mode().name();
                    let short_mode = mode_label
                        .split(" (")
                        .next()
                        .unwrap_or(mode_label);

                    let btn_resp = Frame::new()
                        .fill(fill)
                        .stroke(Stroke::new(if selected { 1.4 } else { 1.0_f32 }, stroke_col))
                        .corner_radius(6.0)
                        .inner_margin(Margin::symmetric(10, 7))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let (bar, _) = ui.allocate_exact_size(
                                    Vec2::new(4.0, 24.0),
                                    Sense::hover(),
                                );
                                ui.painter().rect_filled(
                                    bar,
                                    2.0,
                                    if selected { ACCENT_RED } else { BORDER_SUBTLE },
                                );
                                ui.add_space(4.0);
                                ui.vertical(|ui| {
                                    ui.label(
                                        egui::RichText::new(format!("Perfil {}", p + 1))
                                            .strong()
                                            .color(if selected {
                                                Color32::WHITE
                                            } else {
                                                TEXT_PRIMARY
                                            }),
                                    );
                                    ui.label(
                                        egui::RichText::new(short_mode)
                                            .size(10.5)
                                            .color(TEXT_MUTED),
                                    );
                                });
                            });
                        })
                        .response
                        .interact(Sense::click());

                    if btn_resp.clicked() {
                        self.state.active_profile = p;
                        if let Err(e) = self.client.set_active_profile(p) {
                            self.status_msg = format!("Error al cambiar perfil: {e}");
                        } else {
                            self.status_msg = format!("Perfil activo en teclado: {}", p + 1);
                        }
                    }
                    ui.add_space(4.0);
                }

                ui.add_space(10.0);
                ui.label(
                    egui::RichText::new("AJUSTES DEL SISTEMA")
                        .size(11.0)
                        .strong()
                        .color(TEXT_MUTED),
                );
                ui.add_space(4.0);

                Frame::new()
                    .fill(BG_CARD)
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                    .corner_radius(6.0)
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        let mut win_lock = self.state.profiles[active_p].win_lock();
                        if ui
                            .checkbox(&mut win_lock, "Bloquear tecla Windows")
                            .changed()
                        {
                            self.active_profile_mut().set_win_lock(win_lock);
                        }

                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new("Tasa de sondeo USB:")
                                .size(11.5)
                                .color(TEXT_MUTED),
                        );
                        let mut rate = self.state.profiles[active_p].polling_rate();
                        ui.horizontal(|ui| {
                            for &r in PollingRate::ALL {
                                if ui
                                    .selectable_value(&mut rate, r, format!("{}Hz", r.hz()))
                                    .changed()
                                {
                                    self.active_profile_mut().set_polling_rate(rate);
                                }
                            }
                        });

                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new("Distribución física:")
                                .size(11.5)
                                .color(TEXT_MUTED),
                        );
                        egui::ComboBox::from_id_salt("layout_combo")
                            .width(ui.available_width())
                            .selected_text(self.layout.name())
                            .show_ui(ui, |ui| {
                                for &lay in KeyboardLayout::ALL {
                                    if ui
                                        .selectable_value(&mut self.layout, lay, lay.name())
                                        .changed()
                                    {
                                        self.selected_key_idx = None;
                                    }
                                }
                            });
                    });

                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new("Restaurar valores de fábrica")
                                .min_size(Vec2::new(ui.available_width(), 30.0)),
                        )
                        .clicked()
                    {
                        self.state.profiles[active_p] = ProfileConfig::default();
                        self.apply_current_profile();
                    }
                });
            });

        // Main right workspace: Keyboard Deck on top + Original-style Control Box below
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG_PANEL).inner_margin(Margin::same(12)))
            .show(ctx, |ui| {
                let total_h = ui.available_height();
                let kb_section_h = (total_h * 0.56).clamp(245.0, 385.0);

                // 1. Top Keyboard Deck
                Frame::new()
                    .fill(Color32::from_rgb(16, 18, 22))
                    .stroke(Stroke::new(1.2_f32, BORDER_SUBTLE))
                    .corner_radius(10.0)
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        let p = self.state.active_profile;
                        let keys = self.layout.keys();
                        let win_lock = self.state.profiles[p].win_lock();

                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!("{} — ", self.layout.name()))
                                    .strong()
                                    .color(TEXT_PRIMARY),
                            );
                            ui.label(
                                egui::RichText::new(self.state.profiles[p].mode().name())
                                    .color(Color32::from_rgb(240, 120, 128)),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if let Some(kidx) = self.selected_key_idx {
                                        if let Some(k) = keys.get(kidx) {
                                            let c = self
                                                .state
                                                .per_key_leds
                                                .get(p)
                                                .and_then(|v| v.get(k.led_index))
                                                .copied()
                                                .unwrap_or(Rgb::new(0, 0, 0));
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "Tecla: {}  ·  LED {}  ·  0x{:04x}  ·  {}",
                                                    k.label,
                                                    k.led_index,
                                                    k.scancode,
                                                    c.to_hex()
                                                ))
                                                .size(11.5)
                                                .color(TEXT_MUTED),
                                            );
                                        }
                                    } else {
                                        let hint = if self.state.profiles[p].mode().is_reactive() {
                                            "Modo reactivo (pasá el puntero por las teclas para previsualizar)"
                                        } else {
                                            "Clic izq.: pintar tecla · Clic der.: apagar"
                                        };
                                        ui.label(
                                            egui::RichText::new(hint)
                                                .size(11.5)
                                                .color(TEXT_MUTED),
                                        );
                                    }
                                },
                            );
                        });
                        ui.add_space(4.0);

                        let canvas_h = (kb_section_h - 38.0).max(195.0);
                        let (response, painter) = ui.allocate_painter(
                            Vec2::new(ui.available_width(), canvas_h),
                            Sense::click_and_drag(),
                        );
                        let canvas = response.rect;

                        let min_x = 282.0f32;
                        let max_x = 952.0f32;
                        let min_y = 104.0f32;
                        let max_y = 316.0f32;
                        let scale = ((canvas.width() - 16.0) / (max_x - min_x))
                            .min((canvas.height() - 16.0) / (max_y - min_y))
                            .max(0.45);
                        let kb_w = (max_x - min_x) * scale;
                        let kb_h = (max_y - min_y) * scale;
                        let origin = Pos2::new(
                            canvas.left() + (canvas.width() - kb_w) * 0.5,
                            canvas.top() + (canvas.height() - kb_h) * 0.5,
                        );

                        // Top USB cable stub (like original MITRA illustration, without brand logo)
                        let cable_x = origin.x + (548.0 - min_x) * scale;
                        let cable_rect = Rect::from_min_max(
                            Pos2::new(cable_x - 5.0 * scale, origin.y - 10.0),
                            Pos2::new(cable_x + 5.0 * scale, origin.y + 2.0),
                        );
                        painter.rect_filled(cable_rect, 2.0, Color32::from_rgb(42, 45, 54));

                        // Outer chassis bezel + inner deck
                        let chassis = Rect::from_min_size(origin, Vec2::new(kb_w, kb_h));
                        painter.rect_filled(chassis, 10.0, Color32::from_rgb(22, 24, 30));
                        painter.rect_stroke(
                            chassis,
                            10.0,
                            Stroke::new(2.0_f32, Color32::from_rgb(68, 74, 88)),
                            StrokeKind::Inside,
                        );
                        let inner_deck = chassis.shrink(4.0);
                        painter.rect_filled(inner_deck, 7.0, Color32::from_rgb(13, 14, 18));

                        // Top-right keyboard indicator LEDs (Num, Caps, WinLock) without Redragon logo
                        let ind_y = origin.y + (128.0 - min_y) * scale;
                        for (i, (label, lit)) in
                            [("1", true), ("A", false), ("🔒", win_lock)].iter().enumerate()
                        {
                            let ix = origin.x + (846.0 + i as f32 * 34.0 - min_x) * scale;
                            let led_col = if *lit {
                                if i == 2 {
                                    ACCENT_RED
                                } else {
                                    Color32::from_rgb(70, 210, 255)
                                }
                            } else {
                                Color32::from_rgb(48, 52, 62)
                            };
                            painter.circle_filled(
                                Pos2::new(ix, ind_y),
                                (3.0 * scale).clamp(2.0, 4.5),
                                led_col,
                            );
                            painter.text(
                                Pos2::new(ix, ind_y - 9.0 * scale),
                                egui::Align2::CENTER_CENTER,
                                *label,
                                FontId::proportional((8.0 * scale).clamp(7.0, 10.0)),
                                TEXT_MUTED,
                            );
                        }

                        let pointer_pos = ctx.input(|i| i.pointer.interact_pos());
                        let left_down = ctx.input(|i| i.pointer.primary_down());
                        let right_down = ctx.input(|i| i.pointer.secondary_down());
                        let time_sec = ctx.input(|i| i.time) as f32;

                        let mut mode = self.state.profiles[p].mode();
                        let bright = self.state.profiles[p].brightness();
                        let speed_ui = self.state.profiles[p].speed_ui();
                        let reversed = self.state.profiles[p].direction_reversed();
                        let static_col = self.state.profiles[p].color();
                        let is_rainbow = self.state.profiles[p].rainbow();

                        let mut hovered_key_norm: Option<(f32, f32)> = None;
                        for (idx, k) in keys.iter().enumerate() {
                            let key_rect = to_screen_rect(origin, min_x, min_y, scale, k.rect);
                            let extra_rect = k
                                .extra_rect
                                .map(|er| to_screen_rect(origin, min_x, min_y, scale, er));
                            let is_hov = pointer_pos.is_some_and(|pt| {
                                key_rect.contains(pt)
                                    || extra_rect.is_some_and(|er| er.contains(pt))
                            });
                            if is_hov {
                                self.selected_key_idx = Some(idx);
                                hovered_key_norm = Some(key_norm_pos(k));
                                break;
                            }
                        }
                        if pointer_pos.is_some() && !response.hovered() {
                            hovered_key_norm = None;
                        }

                        for (_idx, k) in keys.iter().enumerate() {
                            let key_rect = to_screen_rect(origin, min_x, min_y, scale, k.rect);
                            let extra_rect = k
                                .extra_rect
                                .map(|er| to_screen_rect(origin, min_x, min_y, scale, er));

                            let hovered = pointer_pos.is_some_and(|pt| {
                                key_rect.contains(pt)
                                    || extra_rect.is_some_and(|er| er.contains(pt))
                            });
                            if hovered {
                                if left_down && response.hovered() {
                                    if let Some(slot) =
                                        self.state.per_key_leds[p].get_mut(k.led_index)
                                    {
                                        *slot = Rgb::new(
                                            self.brush_color[0],
                                            self.brush_color[1],
                                            self.brush_color[2],
                                        );
                                        self.state.profiles[p].set_mode(LightMode::CoastalCustom);
                                        mode = LightMode::CoastalCustom;
                                    }
                                } else if right_down && response.hovered() {
                                    if let Some(slot) =
                                        self.state.per_key_leds[p].get_mut(k.led_index)
                                    {
                                        *slot = Rgb::new(0, 0, 0);
                                        self.state.profiles[p].set_mode(LightMode::CoastalCustom);
                                        mode = LightMode::CoastalCustom;
                                    }
                                }
                            }

                            let led_rgb = if mode == LightMode::CoastalCustom {
                                self.state.per_key_leds[p]
                                    .get(k.led_index)
                                    .copied()
                                    .unwrap_or(Rgb::new(0, 0, 0))
                            } else {
                                preview_effect_color(
                                    mode,
                                    k,
                                    time_sec,
                                    bright,
                                    speed_ui,
                                    reversed,
                                    is_rainbow,
                                    static_col,
                                    hovered,
                                    hovered_key_norm,
                                )
                            };

                            paint_mechanical_key(
                                &painter,
                                k,
                                key_rect,
                                extra_rect,
                                led_rgb,
                                hovered,
                                scale,
                            );
                        }
                    });

                ui.add_space(10.0);

                // 2. Bottom Control Box (two recessed cards like the original lower control bay)
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.columns(2, |cols| {
                        // Left card: Effect, Brightness, Speed, Direction, Color/Rainbow
                        Frame::new()
                            .fill(BG_CARD)
                            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                            .corner_radius(8.0)
                            .inner_margin(Margin::same(12))
                            .show(&mut cols[0], |ui| {
                                ui.label(
                                    egui::RichText::new("ILUMINACIÓN Y EFECTO")
                                        .size(12.0)
                                        .strong()
                                        .color(TEXT_PRIMARY),
                                );
                                ui.add_space(8.0);

                                let p = self.state.active_profile;
                                let mut mode = self.state.profiles[p].mode();
                                let mut brightness = self.state.profiles[p].brightness();
                                let mut speed = self.state.profiles[p].speed_ui();
                                let mut reversed = self.state.profiles[p].direction_reversed();
                                let mut rainbow = self.state.profiles[p].rainbow();
                                let c = self.state.profiles[p].color();
                                let mut rgb = [c.r, c.g, c.b];
                                let mut changed = false;

                                ui.horizontal(|ui| {
                                    ui.label("Modo:");
                                    egui::ComboBox::from_id_salt("mode_combo")
                                        .width((ui.available_width() - 8.0).max(180.0))
                                        .selected_text(format!("{} — {}", mode as u8, mode.name()))
                                        .show_ui(ui, |ui| {
                                            for &m in LightMode::ALL {
                                                if ui
                                                    .selectable_value(
                                                        &mut mode,
                                                        m,
                                                        format!("{:2} — {}", m as u8, m.name()),
                                                    )
                                                    .changed()
                                                {
                                                    changed = true;
                                                }
                                            }
                                        });
                                });

                                ui.add_space(8.0);
                                changed |= segmented_level_row(ui, "Brillo:", &mut brightness, 5);
                                ui.add_space(4.0);
                                changed |= segmented_level_row(ui, "Velocidad:", &mut speed, 5);

                                if mode.supports_direction() {
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        ui.label("Dirección:");
                                        if ui
                                            .selectable_label(!reversed, "◀ Normal")
                                            .clicked()
                                        {
                                            reversed = false;
                                            changed = true;
                                        }
                                        if ui
                                            .selectable_label(reversed, "Invertida ▶")
                                            .clicked()
                                        {
                                            reversed = true;
                                            changed = true;
                                        }
                                    });
                                }

                                ui.add_space(6.0);
                                if mode.supports_color() {
                                    ui.horizontal(|ui| {
                                        ui.label("Color:");
                                        if ui.color_edit_button_srgb(&mut rgb).changed() {
                                            rainbow = false;
                                            changed = true;
                                        }
                                        if mode.supports_rainbow() {
                                            changed |= ui
                                                .checkbox(&mut rainbow, "Arcoíris (Multicolor)")
                                                .changed();
                                        }
                                    });

                                    ui.add_space(4.0);
                                    ui.horizontal_wrapped(|ui| {
                                        for &(name, sw) in PRESET_COLORS {
                                            let col = Color32::from_rgb(sw.r, sw.g, sw.b);
                                            let btn = egui::Button::new("")
                                                .fill(col)
                                                .stroke(Stroke::new(
                                                    1.0_f32,
                                                    Color32::from_rgb(90, 96, 110),
                                                ))
                                                .min_size(Vec2::new(22.0, 22.0));
                                            if ui.add(btn).on_hover_text(name).clicked() {
                                                rgb = [sw.r, sw.g, sw.b];
                                                rainbow = false;
                                                changed = true;
                                            }
                                        }
                                    });
                                } else if mode != LightMode::CoastalCustom {
                                    ui.label(
                                        egui::RichText::new(
                                            "Este efecto usa paleta arcoíris automática.",
                                        )
                                        .size(11.5)
                                        .color(TEXT_MUTED),
                                    );
                                }

                                if changed {
                                    let prof = self.active_profile_mut();
                                    prof.set_mode(mode);
                                    prof.set_brightness(brightness);
                                    prof.set_speed_ui(speed);
                                    prof.set_direction_reversed(reversed);
                                    prof.set_rainbow(rainbow);
                                    prof.set_color(Rgb::new(rgb[0], rgb[1], rgb[2]));
                                }
                            });

                        // Right card: Per-Key Painter (Mode 20 Coastal) & Presets
                        Frame::new()
                            .fill(BG_CARD)
                            .stroke(Stroke::new(
                                if current_mode == LightMode::CoastalCustom {
                                    1.3
                                } else {
                                    1.0_f32
                                },
                                if current_mode == LightMode::CoastalCustom {
                                    ACCENT_RED
                                } else {
                                    BORDER_SUBTLE
                                },
                            ))
                            .corner_radius(8.0)
                            .inner_margin(Margin::same(12))
                            .show(&mut cols[1], |ui| {
                                let p = self.state.active_profile;
                                let lit_count = self.state.per_key_leds[p]
                                    .iter()
                                    .filter(|c| **c != Rgb::new(0, 0, 0))
                                    .count();

                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("PINTOR POR TECLA (MODO 20 COASTAL)")
                                            .size(12.0)
                                            .strong()
                                            .color(TEXT_PRIMARY),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.label(
                                                egui::RichText::new(format!("{lit_count} encendidas"))
                                                    .size(11.0)
                                                    .color(TEXT_MUTED),
                                            );
                                        },
                                    );
                                });
                                ui.add_space(8.0);

                                ui.horizontal(|ui| {
                                    ui.label("Pincel:");
                                    ui.color_edit_button_srgb(&mut self.brush_color);
                                    if ui.button("Apagar (#000000)").clicked() {
                                        self.brush_color = [0, 0, 0];
                                    }
                                });

                                ui.add_space(4.0);
                                ui.horizontal_wrapped(|ui| {
                                    for &(name, sw) in PRESET_COLORS {
                                        let col = Color32::from_rgb(sw.r, sw.g, sw.b);
                                        let btn = egui::Button::new("")
                                            .fill(col)
                                            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(90, 96, 110)))
                                            .min_size(Vec2::new(22.0, 22.0));
                                        if ui.add(btn).on_hover_text(name).clicked() {
                                            self.brush_color = [sw.r, sw.g, sw.b];
                                        }
                                    }
                                });

                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    if ui.button("Pintar todo").clicked() {
                                        let c = Rgb::new(
                                            self.brush_color[0],
                                            self.brush_color[1],
                                            self.brush_color[2],
                                        );
                                        self.state.per_key_leds[p].fill(c);
                                        self.state.profiles[p].set_mode(LightMode::CoastalCustom);
                                    }
                                    if ui.button("Limpiar todo").clicked() {
                                        self.state.per_key_leds[p].fill(Rgb::new(0, 0, 0));
                                        self.state.profiles[p].set_mode(LightMode::CoastalCustom);
                                    }
                                    if ui
                                        .add(
                                            egui::Button::new("Enviar RGB por tecla")
                                                .fill(ACCENT_RED_DARK)
                                                .stroke(Stroke::new(1.0_f32, ACCENT_RED)),
                                        )
                                        .clicked()
                                    {
                                        self.apply_per_key_leds();
                                    }
                                });

                                ui.add_space(8.0);
                                ui.label(
                                    egui::RichText::new("Preajustes rápidos (UserDengColor_0):")
                                        .size(11.5)
                                        .color(TEXT_MUTED),
                                );
                                ui.add_space(4.0);
                                let mut load_idx = None;
                                ui.horizontal_wrapped(|ui| {
                                    for (i, preset) in self.presets.iter().take(4).enumerate() {
                                        if ui
                                            .add(
                                                egui::Button::new(&preset.name)
                                                    .min_size(Vec2::new(56.0, 26.0)),
                                            )
                                            .clicked()
                                        {
                                            load_idx = Some(i);
                                        }
                                    }
                                });
                                if let Some(i) = load_idx {
                                    self.load_preset_into_buffer(i);
                                    self.apply_per_key_leds();
                                }
                            });
                    });
                });
            });
    }
}

/// Segmented `- [■ ■ ■ ■ □] +` bar matching the original Brightness & Speed controls in `Main.ini`.
fn segmented_level_row(ui: &mut egui::Ui, label: &str, value: &mut u8, max: u8) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.add_sized([74.0, 20.0], egui::Label::new(label));
        if ui.small_button(" − ").clicked() && *value > 0 {
            *value -= 1;
            changed = true;
        }
        for step in 1..=max {
            let active = *value >= step;
            let fill = if active {
                ACCENT_RED
            } else {
                Color32::from_rgb(38, 42, 52)
            };
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(24.0, 14.0), Sense::click());
            ui.painter().rect_filled(rect, 3.0, fill);
            ui.painter().rect_stroke(
                rect,
                3.0,
                Stroke::new(
                    1.0_f32,
                    if resp.hovered() {
                        Color32::WHITE
                    } else {
                        BORDER_SUBTLE
                    },
                ),
                StrokeKind::Inside,
            );
            if resp.clicked() {
                *value = if *value == step && step == 1 { 0 } else { step };
                changed = true;
            }
        }
        if ui.small_button(" + ").clicked() && *value < max {
            *value += 1;
            changed = true;
        }
        ui.label(egui::RichText::new(format!("{}/{}", *value, max)).color(TEXT_MUTED));
    });
    changed
}

fn to_screen_rect(origin: Pos2, min_x: f32, min_y: f32, scale: f32, r: [u16; 4]) -> Rect {
    let x = origin.x + (r[0] as f32 - min_x) * scale;
    let y = origin.y + (r[1] as f32 - min_y) * scale;
    let w = (r[2] as f32 * scale - 2.0).max(8.0);
    let h = (r[3] as f32 * scale - 2.0).max(8.0);
    Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, h))
}

fn paint_mechanical_key(
    painter: &egui::Painter,
    k: &KeyDef,
    key_rect: Rect,
    extra_rect: Option<Rect>,
    led_rgb: Rgb,
    hovered: bool,
    scale: f32,
) {
    let glow = Color32::from_rgb(led_rgb.r, led_rgb.g, led_rgb.b);
    let skirt_fill = Color32::from_rgb(
        20u8.saturating_add(led_rgb.r / 3),
        22u8.saturating_add(led_rgb.g / 3),
        26u8.saturating_add(led_rgb.b / 3),
    );
    let cap_fill = Color32::from_rgb(
        34u8.saturating_add(led_rgb.r / 8),
        37u8.saturating_add(led_rgb.g / 8),
        44u8.saturating_add(led_rgb.b / 8),
    );
    let stroke = Stroke::new(if hovered { 2.4_f32 } else { 1.5_f32 }, glow);

    if let Some(top_rect) = extra_rect {
        let right = top_rect.right().max(key_rect.right());
        let bridged_top =
            Rect::from_min_max(top_rect.min, Pos2::new(right, key_rect.top() + 2.0));
        let bridged_bot = Rect::from_min_max(
            Pos2::new(key_rect.left(), key_rect.top() - 2.0),
            Pos2::new(right, key_rect.bottom()),
        );
        painter.rect_filled(bridged_top, 3.0, skirt_fill);
        painter.rect_filled(bridged_bot, 3.0, skirt_fill);
        painter.rect_filled(bridged_top.shrink(2.5), 2.0, cap_fill);
        painter.rect_filled(bridged_bot.shrink(2.5), 2.0, cap_fill);

        let outline = vec![
            Pos2::new(top_rect.left(), top_rect.top()),
            Pos2::new(right, top_rect.top()),
            Pos2::new(right, key_rect.bottom()),
            Pos2::new(key_rect.left(), key_rect.bottom()),
            Pos2::new(key_rect.left(), top_rect.bottom()),
            Pos2::new(top_rect.left(), top_rect.bottom()),
        ];
        painter.add(Shape::closed_line(outline, stroke));

        let label_pos = Pos2::new((top_rect.left() + right) * 0.5, top_rect.center().y);
        painter.text(
            label_pos,
            egui::Align2::CENTER_CENTER,
            k.label,
            FontId::proportional((9.5 * scale).clamp(8.0, 12.5)),
            Color32::from_rgb(242, 245, 250),
        );
    } else {
        painter.rect_filled(key_rect, 4.5, skirt_fill);
        painter.rect_filled(key_rect.shrink(2.5), 3.0, cap_fill);
        painter.rect_stroke(key_rect, 4.5, stroke, StrokeKind::Inside);
        painter.text(
            key_rect.center(),
            egui::Align2::CENTER_CENTER,
            k.label,
            FontId::proportional((9.5 * scale).clamp(8.0, 12.5)),
            Color32::from_rgb(242, 245, 250),
        );
    }
}

fn key_norm_pos(k: &KeyDef) -> (f32, f32) {
    let cx = k.rect[0] as f32 + k.rect[2] as f32 * 0.5;
    let cy = k.rect[1] as f32 + k.rect[3] as f32 * 0.5;
    (
        ((cx - 295.0) / 645.0).clamp(0.0, 1.0),
        ((cy - 121.0) / 184.0).clamp(0.0, 1.0),
    )
}

/// Faithful real-time simulation of all 18 hardware RGB effects from `FUN_004254b0`.
fn preview_effect_color(
    mode: LightMode,
    k: &KeyDef,
    time_sec: f32,
    brightness: u8,
    speed_ui: u8,
    reversed: bool,
    is_rainbow: bool,
    static_col: Rgb,
    hovered: bool,
    hovered_key_norm: Option<(f32, f32)>,
) -> Rgb {
    if brightness == 0 {
        return Rgb::new(0, 0, 0);
    }
    let b_scale = brightness as f32 / 5.0;
    let dir = if reversed { -1.0 } else { 1.0 };
    let spd = 0.45 + speed_ui as f32 * 0.42;
    let (nx, ny) = key_norm_pos(k);
    let col_idx = (nx * 22.0).round();
    let row_idx = (ny * 5.0).round();

    let eval_color = |hue: f32, val: f32, force_rainbow: bool| -> Rgb {
        let v = (val * b_scale).clamp(0.0, 1.0);
        if force_rainbow || is_rainbow {
            hsv_to_rgb(hue.rem_euclid(1.0), 0.94, v)
        } else {
            scale_rgb(static_col, v)
        }
    };

    match mode {
        // 1: FUN_0041a310 — onda horizontal por columnas (1.08 ciclos arcoíris o onda de brillo)
        LightMode::GoWithTheStream => {
            if is_rainbow {
                let hue = nx * 1.08 - time_sec * 0.38 * spd * dir;
                eval_color(hue, 1.0, true)
            } else {
                let phase = (nx * 1.65 - time_sec * 0.52 * spd * dir).rem_euclid(1.0);
                let wave = (0.5 + 0.5 * (phase * std::f32::consts::TAU).cos()).powf(1.8);
                eval_color(0.0, 0.05 + 0.95 * wave, false)
            }
        }
        // 2: FUN_0041a540 — onda horizontal más ancha y suave
        LightMode::CloudsFly => {
            if is_rainbow {
                let hue = nx * 0.60 - time_sec * 0.28 * spd * dir;
                eval_color(hue, 1.0, true)
            } else {
                let phase = (nx * 0.90 - time_sec * 0.36 * spd * dir).rem_euclid(1.0);
                let wave = (0.5 + 0.5 * (phase * std::f32::consts::TAU).cos()).powf(1.4);
                eval_color(0.0, 0.08 + 0.92 * wave, false)
            }
        }
        // 3: FUN_0041a7a0 — serpiente fila por fila (pares izq->der, impares der->izq)
        LightMode::WindingPaths => {
            let row_x = if (row_idx as i32) % 2 == 0 { nx } else { 1.0 - nx };
            let snake_t = (row_idx + row_x) / 6.0;
            if is_rainbow {
                let hue = snake_t * 2.2 - time_sec * 0.35 * spd * dir;
                eval_color(hue, 1.0, true)
            } else {
                let phase = (snake_t * 2.4 - time_sec * 0.45 * spd * dir).rem_euclid(1.0);
                let wave = (0.5 + 0.5 * (phase * std::f32::consts::TAU).cos()).powf(2.0);
                eval_color(0.0, 0.05 + 0.95 * wave, false)
            }
        }
        // 4: FUN_0041a980 — todas las teclas ciclan juntas todo el espectro arcoíris
        LightMode::TheTrialOfLight => {
            let hue = time_sec * 0.18 * spd;
            eval_color(hue, 1.0, true)
        }
        // 5: FUN_0041aa50 — respiración global; en arcoíris cada columna mantiene color estático
        LightMode::Breathing => {
            let breath = 0.5 - 0.5 * (time_sec * spd * 2.1).cos();
            let hue = nx * 0.85;
            eval_color(hue, 0.04 + 0.96 * breath, false)
        }
        // 6: FUN_00420ef0 / FUN_00420440 — fijo o degradado arcoíris estático
        LightMode::NormallyOn => {
            let hue = nx * 0.85;
            eval_color(hue, 1.0, false)
        }
        // 7: FUN_0041aba0 / FUN_004199a0 — apagado en reposo, enciende tecla pulsada
        LightMode::PassWithoutTrace => {
            if hovered {
                eval_color(nx, 1.0, false)
            } else {
                Rgb::new(0, 0, 0)
            }
        }
        // 8: FUN_0041abd0 / FUN_004199a0 — apagado en reposo, onda expansiva al pulsar/pasar
        LightMode::RippleGraff => {
            if let Some((hx, hy)) = hovered_key_norm {
                let dist = ((nx - hx) * 1.9).hypot(ny - hy);
                let wave_pos = (time_sec * 1.8 * spd).fract() * 1.4;
                let ring = (1.0 - (dist - wave_pos).abs() * 4.5).clamp(0.0, 1.0);
                let glow = if hovered { 1.0 } else { ring };
                eval_color(dist + time_sec * 0.4, glow, false)
            } else {
                Rgb::new(0, 0, 0)
            }
        }
        // 9: FUN_0041ac00 / FUN_004199a0 — apagado en reposo, ráfaga horizontal en la fila
        LightMode::FastRunWithoutTrace => {
            if let Some((hx, hy)) = hovered_key_norm {
                if (ny - hy).abs() < 0.10 {
                    let dist = (nx - hx).abs();
                    let beam_pos = (time_sec * 2.2 * spd).fract() * 1.1;
                    let streak = (1.0 - (dist - beam_pos).abs() * 5.0).clamp(0.0, 1.0);
                    let glow = if hovered { 1.0 } else { streak };
                    eval_color(nx + time_sec * 0.3, glow, false)
                } else {
                    Rgb::new(0, 0, 0)
                }
            } else {
                Rgb::new(0, 0, 0)
            }
        }
        // 10: FUN_00420fa0 — destellos aleatorios tipo nieve/jazmín que nacen y se atenúan
        LightMode::SnowWinterJasmine => {
            let phase = ((k.led_index as f32 * 0.371_9) + time_sec * 0.55 * spd).fract();
            let flash = if phase < 0.24 {
                1.0 - (phase / 0.24)
            } else {
                0.0
            };
            let hue = (k.led_index as f32 * 0.19).fract();
            eval_color(hue, flash.powf(1.5), false)
        }
        // 11: FUN_0041ac30 — todas las teclas encendidas con desfases arcoíris individuales
        LightMode::FlowersBlooming => {
            let hue = (k.led_index as f32 * 33.0 / 192.0) + time_sec * 0.26 * spd;
            eval_color(hue, 1.0, true)
        }
        // 12: FUN_0041ad10 — onda arcoíris vertical fila por fila (todas las teclas de la fila igual)
        LightMode::SwiftAction => {
            let hue = (row_idx / 6.0) - time_sec * 0.38 * spd * dir;
            eval_color(hue, 1.0, true)
        }
        // 13: FUN_00421160 + FUN_0041b2e0 — ondas en V/rombo desde el centro inferior (col=9, row=5)
        LightMode::Hurricane => {
            let d = (col_idx - 9.0).abs() + (5.0 - row_idx);
            let tick = time_sec * 10.5 * spd;
            let age = (tick - d).rem_euclid(14.0);
            let intensity = if tick >= d && age < 6.5 {
                (1.0 - age / 6.5).powf(1.4)
            } else {
                0.0
            };
            let hue = d * 0.085 + col_idx * 0.03 + time_sec * 0.22 * spd;
            eval_color(hue, intensity, false)
        }
        // 18: FUN_004218a0 — 12 anillos arcoíris concéntricos desde/hacia el centro
        LightMode::FastAndTheFurious => {
            let radial = ((nx - 0.5) * 1.55).hypot(ny - 0.5);
            let hue = radial * 1.35 - time_sec * 0.42 * spd * dir;
            eval_color(hue, 1.0, true)
        }
        LightMode::CoastalCustom => Rgb::new(0, 0, 0),
    }
}

fn scale_rgb(c: Rgb, factor: f32) -> Rgb {
    let f = factor.clamp(0.0, 1.0);
    Rgb::new(
        (c.r as f32 * f).round() as u8,
        (c.g as f32 * f).round() as u8,
        (c.b as f32 * f).round() as u8,
    )
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> Rgb {
    let i = (h * 6.0).floor() as i32;
    let f = h * 6.0 - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    let (r, g, b) = match i.rem_euclid(6) {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    Rgb::new((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)
}
