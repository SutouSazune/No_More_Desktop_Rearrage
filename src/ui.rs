use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId,
    Layout, Margin, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Vec2, Visuals,
};

use crate::desktop;
use crate::i18n::{self, strings, Lang};
use crate::profile;

const ACCENT: Color32 = Color32::from_rgb(94, 140, 255);
const ACCENT_HI: Color32 = Color32::from_rgb(135, 170, 255);
const CARD_BG: Color32 = Color32::from_rgb(29, 33, 43);
const APP_BG_TOP: Color32 = Color32::from_rgb(13, 15, 22);
const APP_BG_BOT: Color32 = Color32::from_rgb(24, 27, 37);
const TEXT: Color32 = Color32::from_rgb(238, 241, 246);
const OK: Color32 = Color32::from_rgb(96, 208, 130);
const WARN: Color32 = Color32::from_rgb(240, 180, 70);
const ERR: Color32 = Color32::from_rgb(245, 110, 110);
const HINT: Color32 = Color32::from_rgb(140, 148, 166);
const OFF: Color32 = Color32::from_gray(110);

/// Viền card mờ trắng (không phải const fn nên tạo ở runtime).
fn border() -> Color32 {
    Color32::from_rgba_unmultiplied(255, 255, 255, 18)
}

pub fn run() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([780.0, 430.0])
            .with_resizable(false)
            .with_title("No More Desktop Rearrange"),
        ..Default::default()
    };
    eframe::run_native(
        "No More Desktop Rearrange",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}

/// Chế độ `--apply`: splash kiểu DashLoader hiện lên trong lúc khôi phục icon
/// (kể cả khi explorer đang bị restart), tự đóng và thoát hoàn toàn khi xong.
pub fn run_apply() -> eframe::Result {
    let (tx, rx) = mpsc::channel();
    let lang = i18n::read_lang();
    thread::spawn(move || {
        let res = desktop::apply_profile(lang);
        if let Err(e) = &res {
            desktop::write_error_log(e);
        }
        let _ = tx.send(res);
    });
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([380.0, 160.0])
            .with_decorations(false)
            .with_resizable(false)
            .with_always_on_top()
            .with_transparent(true)
            .with_taskbar(false),
        ..Default::default()
    };
    eframe::run_native(
        "No More Desktop Rearrange",
        options,
        Box::new(move |cc| Ok(Box::new(Splash::new(cc, rx, lang)))),
    )
}

/// Splash nhỏ không viền, luôn trên cùng, giống màn hình loading của DashLoader.
struct Splash {
    rx: Option<mpsc::Receiver<Result<(), String>>>,
    result: Option<Result<(), String>>,
    start: Instant,
    close_at: Option<Instant>,
    lang: Lang,
}

impl Splash {
    fn new(cc: &eframe::CreationContext<'_>, rx: mpsc::Receiver<Result<(), String>>, lang: Lang) -> Self {
        install_fonts(&cc.egui_ctx);
        let mut visuals = Visuals::dark();
        visuals.panel_fill = Color32::TRANSPARENT;
        visuals.window_fill = Color32::TRANSPARENT;
        cc.egui_ctx.set_visuals(visuals);
        Self {
            rx: Some(rx),
            result: None,
            start: Instant::now(),
            close_at: None,
            lang,
        }
    }
}

impl eframe::App for Splash {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Nhận kết quả áp dụng profile từ thread nền.
        if self.result.is_none() {
            if let Some(rx) = &self.rx {
                if let Ok(res) = rx.try_recv() {
                    self.result = Some(res);
                    self.rx = None;
                    self.close_at = Some(Instant::now() + Duration::from_millis(900));
                }
            }
        }
        if let Some(close_at) = self.close_at {
            if Instant::now() >= close_at {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
        }

        let t = self.start.elapsed().as_secs_f32();
        let done = self.result.is_some();
        let s = strings(self.lang);
        let (status_txt, status_col) = if let Some(Err(e)) = &self.result {
            (e.split('\n').next().unwrap_or(s.splash_err).to_string(), ERR)
        } else if done {
            (s.splash_done.to_string(), OK)
        } else {
            (s.splash_working.to_string(), HINT)
        };

        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(Color32::TRANSPARENT))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let card_w = 380.0;
                let card_h = 160.0;
                let card = Rect::from_center_size(rect.center(), Vec2::new(card_w, card_h));
                let painter = ui.painter_at(card);

                painter.rect_filled(card, CornerRadius::same(18), Color32::from_rgb(20, 23, 31));
                let glow = Color32::from_rgba_unmultiplied(
                    ACCENT.r(), ACCENT.g(), ACCENT.b(), (24.0 + (t * 2.0).sin().abs() * 16.0) as u8,
                );
                painter.rect_stroke(card.expand(1.0), CornerRadius::same(19), Stroke::new(1.0_f32, glow), StrokeKind::Outside);

                let logo_r = Rect::from_center_size(
                    Pos2::new(card.center().x, card.top() + 34.0),
                    Vec2::new(44.0, 44.0),
                );
                paint_logo(&painter, logo_r);

                painter.text(
                    Pos2::new(card.center().x, card.top() + 66.0),
                    Align2::CENTER_CENTER,
                    "No More Desktop Rearrange",
                    FontId::proportional(15.0),
                    Color32::from_rgb(235, 238, 244),
                );
                painter.text(
                    Pos2::new(card.center().x, card.top() + 88.0),
                    Align2::CENTER_CENTER,
                    &status_txt,
                    FontId::proportional(12.0),
                    status_col,
                );

                let bar = Rect::from_min_max(
                    Pos2::new(card.left() + 30.0, card.top() + 112.0),
                    Pos2::new(card.right() - 30.0, card.top() + 118.0),
                );
                let progress = if done { 1.0 } else { (t / 1.4).min(0.92) };
                paint_progress(&painter, bar, progress, t);

                if !done {
                    let dot_y = card.top() + 134.0;
                    for i in 0..3 {
                        let phase = t * 3.2 + i as f32 * 0.9;
                        let p = (phase.sin() * 0.5 + 0.5) as f32;
                        let x = card.center().x - 20.0 + i as f32 * 20.0;
                        painter.circle_filled(
                            Pos2::new(x, dot_y + (1.0 - p) * 2.5),
                            2.0 + p * 1.8,
                            Color32::from_rgba_unmultiplied(
                                ACCENT_HI.r(), ACCENT_HI.g(), ACCENT_HI.b(),
                                (110.0 + p * 145.0) as u8,
                            ),
                        );
                    }
                }

                ctx.request_repaint_after(Duration::from_millis(16));
            });
    }
}

/// Vẽ logo (dùng cho splash & overlay, không phụ thuộc layout egui).
fn paint_logo(painter: &egui::Painter, rect: Rect) {
    let corner = CornerRadius::same((rect.width() * 0.26) as u8);
    paint_gradient(painter, rect, ACCENT_HI, ACCENT);
    painter.rect_stroke(
        rect,
        corner,
        Stroke::new(1.0_f32, Color32::from_white_alpha(50)),
        StrokeKind::Inside,
    );
    let m = rect.width() * 0.20;
    let cell = rect.width() * 0.26;
    let gap = rect.width() * 0.05;
    for i in 0..2 {
        for j in 0..2 {
            let c = Rect::from_min_size(
                Pos2::new(
                    rect.left() + m + i as f32 * (cell + gap),
                    rect.top() + m + j as f32 * (cell + gap),
                ),
                Vec2::new(cell, cell),
            );
            painter.rect_filled(c, CornerRadius::same(3), Color32::from_rgb(236, 241, 255));
        }
    }
}

/// Thanh tiến trình gradient + vệt sáng chạy ngang (shimmer).
fn paint_progress(painter: &egui::Painter, bar: Rect, progress: f32, t: f32) {
    let corner = CornerRadius::same(3);
    painter.rect_filled(bar, corner, Color32::from_gray(38));
    let fill_w = bar.width() * progress.clamp(0.0, 1.0);
    if fill_w > 1.0 {
        let fill = Rect::from_min_size(bar.min, Vec2::new(fill_w, bar.height()));
        paint_gradient(painter, fill, ACCENT, ACCENT_HI);
    }
    // Vệt sáng chạy ngang.
    if progress < 1.0 {
        let x = bar.left() + fill_w + ((t * 0.7) % 1.0) * (bar.width() - fill_w);
        let shimmer = Rect::from_min_size(
            Pos2::new((x - 20.0).max(bar.left()), bar.top()),
            Vec2::new(20.0, bar.height()),
        );
        if shimmer.intersects(bar) {
            painter.rect_filled(shimmer, corner, Color32::from_white_alpha(60));
        }
    }
}

enum JobMsg {
    SaveDone(Result<(), String>, String),
}

struct App {
    status: Option<(String, Color32)>,
    status_at: Option<Instant>,
    saved_at: Option<String>,
    has_profile: bool,
    autostart: bool,
    busy: bool,
    rx: Option<mpsc::Receiver<JobMsg>>,
    lang: Lang,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_fonts(&cc.egui_ctx);

        let mut visuals = Visuals::dark();
        visuals.panel_fill = APP_BG_TOP;
        visuals.window_fill = APP_BG_TOP;
        visuals.selection.bg_fill = ACCENT;
        visuals.widgets.noninteractive.bg_stroke = Stroke::NONE;
        cc.egui_ctx.set_visuals(visuals);

        let path = profile::profile_path();
        let has_profile = path.exists();
        let saved_at = match profile::Profile::load(&path) {
            Ok(p) => Some(p.saved_at),
            Err(_) => None,
        };

        App {
            status: None,
            status_at: None,
            saved_at,
            has_profile,
            autostart: desktop::is_autostart_enabled(),
            busy: false,
            rx: None,
            lang: i18n::read_lang(),
        }
    }

    fn set_status(&mut self, msg: String, color: Color32) {
        self.status = Some((msg, color));
        self.status_at = Some(Instant::now());
    }

    // Chạy tác vụ trong thread nền để GUI không bị treo.
    fn do_save(&mut self) {
        self.busy = true;
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        let lang = self.lang;
        thread::spawn(move || {
            let result = desktop::capture_profile(lang).and_then(|p| {
                let saved_at = p.saved_at.clone();
                p.save(&profile::profile_path())
                    .map(|_| saved_at)
                    .map_err(|e| e.to_string())
            });
            match result {
                Ok(saved_at) => {
                    let _ = tx.send(JobMsg::SaveDone(Ok(()), saved_at));
                }
                Err(e) => {
                    let _ = tx.send(JobMsg::SaveDone(Err(e), String::new()));
                }
            }
        });
    }

    // Áp dụng profile chạy trong WINDOW RIÊNG (--apply): đóng GUI config,
    // khởi động lại chính mình với --apply để hiện splash DashLoader rồi tự thoát.
    fn do_apply(&mut self, ctx: &egui::Context) {
        if !self.has_profile {
            self.set_status(strings(self.lang).apply_no_profile.to_string(), WARN);
            return;
        }
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::process::Command::new(&exe).arg("--apply").spawn();
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    fn poll_jobs(&mut self) {
        let msg = self.rx.as_ref().and_then(|rx| rx.try_recv().ok());
        if let Some(msg) = msg {
            self.rx = None;
            self.busy = false;
            let s = strings(self.lang);
            match msg {
                JobMsg::SaveDone(res, saved_at) => {
                    match res {
                        Ok(()) => {
                            self.has_profile = true;
                            self.saved_at = Some(saved_at);
                            self.set_status(s.save_ok.to_string(), OK);
                        }
                        Err(e) => {
                            self.set_status(s.fmt(s.err, &e), ERR);
                        }
                    }
                    if self.autostart {
                        if let Err(e) = desktop::set_autostart(true) {
                            self.set_status(s.fmt(s.autostart_err, &e), ERR);
                        }
                    }
                }
            }
        }
    }

    fn set_autostart(&mut self, on: bool) {
        let s = strings(self.lang);
        match desktop::set_autostart(on) {
            Ok(_) => {
                let msg = if on { s.autostart_on } else { s.autostart_off };
                self.set_status(msg.to_string(), OK);
            }
            Err(e) => {
                self.set_status(s.fmt(s.err, &e), ERR);
                self.autostart = !on;
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_jobs();

        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(APP_BG_TOP).inner_margin(Margin::same(14)))
            .show(ctx, |ui| {
                let panel = ui.max_rect();
                let p = ui.painter_at(panel);
                paint_gradient(&p, panel, APP_BG_TOP, APP_BG_BOT);
                // Viền accent mỏng ở đỉnh cửa sổ.
                let strip = Rect::from_min_max(
                    panel.min,
                    Pos2::new(panel.right(), panel.top() + 2.0),
                );
                paint_gradient(&p, strip, ACCENT_HI, ACCENT);

                let s = strings(self.lang);
                let (pill_txt, pill_col, pill_pulse) = if self.busy {
                    (s.pill_working, WARN, true)
                } else if self.autostart && self.has_profile {
                    (s.pill_active, OK, true)
                } else if self.autostart {
                    (s.pill_setup, WARN, false)
                } else {
                    (s.pill_paused, OFF, false)
                };

                header_card(ui, s.header_sub, pill_txt, pill_col, pill_pulse, &mut self.lang);
                ui.add_space(10.0);

                ui.columns(2, |cols| {
                    // --- Cột trái: Profile + Tự khởi động ---
                    let ui = &mut cols[0];
                    card(ui, s.card_profile, |ui| {
                        ui.horizontal(|ui| {
                            let (d, _) = ui.allocate_exact_size(Vec2::new(8.0, 8.0), Sense::hover());
                            ui.painter().circle_filled(
                                d.center(),
                                4.0,
                                if self.has_profile { OK } else { WARN },
                            );
                            let info = match &self.saved_at {
                                Some(t) => s.fmt(s.saved_at, t),
                                None => s.no_profile.to_string(),
                            };
                            ui.label(RichText::new(info).size(13.0).color(Color32::from_gray(212)));
                        });
                        ui.add_space(10.0);
                        let enabled = !self.busy;
                        let mut do_save = false;
                        let mut do_apply = false;
                        ui.horizontal(|ui| {
                            let w = (ui.available_width() - 10.0) / 2.0;
                            if action_button_w(ui, s.btn_save, w, enabled, BtnKind::Primary).clicked()
                            {
                                do_save = true;
                            }
                            ui.add_space(10.0);
                            if action_button_w(ui, s.btn_apply, w, enabled, BtnKind::Success)
                                .clicked()
                            {
                                do_apply = true;
                            }
                        });
                        if do_save {
                            self.do_save();
                        }
                        if do_apply {
                            self.do_apply(ctx);
                        }
                    });
                    ui.add_space(10.0);
                    card(ui, s.card_autostart, |ui| {
                        ui.horizontal(|ui| {
                            let before = self.autostart;
                            let _sw = switch(ui, &mut self.autostart);
                            if self.autostart != before {
                                self.set_autostart(self.autostart);
                            }
                            ui.add_space(10.0);
                            ui.vertical(|ui| {
                                ui.add_space(2.0);
                                ui.label(
                                    RichText::new(s.autostart_title)
                                        .size(13.5)
                                        .strong()
                                        .color(TEXT),
                                );
                                ui.label(
                                    RichText::new(s.autostart_desc)
                                        .size(11.0)
                                        .color(HINT),
                                );
                            });
                        });
                    });

                    // --- Cột phải: Trạng thái + Cách dùng ---
                    let ui = &mut cols[1];
                    card(ui, s.card_status, |ui| {
                        status_row(
                            ui,
                            s.row_profile,
                            if self.has_profile { (s.saved, OK) } else { (s.not_saved, WARN) },
                        );
                        ui.add_space(4.0);
                        status_row(
                            ui,
                            s.row_autostart,
                            if self.autostart { (s.on, OK) } else { (s.off, OFF) },
                        );
                    });
                    ui.add_space(10.0);
                    card(ui, s.card_howto, |ui| {
                        step(ui, "1", s.step1);
                        step(ui, "2", s.step2);
                        step(ui, "3", s.step3);
                        step(ui, "4", s.step4);
                    });
                });
                ui.add_space(10.0);

                // Footer
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new(s.fmt(s.footer, env!("CARGO_PKG_VERSION")))
                            .size(11.0)
                            .color(HINT),
                    );
                });

                toast(ui, &self.status, self.status_at);
            });
    }
}

fn header_card(
    ui: &mut egui::Ui,
    sub: &str,
    pill_txt: &str,
    pill_col: Color32,
    pill_pulse: bool,
    lang: &mut Lang,
) {
    egui::Frame::default()
        .fill(CARD_BG)
        .corner_radius(CornerRadius::same(16))
        .stroke(Stroke::new(1.0_f32, border()))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                logo(ui, 42.0);
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new("No More Desktop Rearrange")
                            .size(16.0)
                            .strong()
                            .color(TEXT),
                    );
                    ui.label(RichText::new(sub).size(11.0).color(HINT));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    status_pill(ui, pill_txt, pill_col, pill_pulse);
                    ui.add_space(10.0);
                    lang_switcher(ui, lang);
                });
            });
        });
}

/// Nút chuyển ngôn ngữ EN / VI.
fn lang_switcher(ui: &mut egui::Ui, lang: &mut Lang) {
    let mut new_lang = *lang;
    ui.horizontal(|ui| {
        for (label, l) in [("EN", Lang::En), ("VI", Lang::Vi)] {
            let active = *lang == l;
            if lang_btn(ui, label, active).clicked() && !active {
                new_lang = l;
            }
        }
    });
    if new_lang != *lang {
        *lang = new_lang;
        i18n::write_lang(new_lang);
    }
}

/// Nút ngôn ngữ nhỏ, tô nền khi đang chọn.
fn lang_btn(ui: &mut egui::Ui, label: &str, active: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(36.0, 26.0), Sense::click());
    let painter = ui.painter_at(rect);
    let bg = if active {
        ACCENT
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 14)
    };
    painter.rect_filled(rect, CornerRadius::same(8), bg);
    let col = if active { Color32::WHITE } else { HINT };
    let galley = painter.layout_no_wrap(
        label.to_string(),
        FontId::proportional(12.5),
        col,
    );
    painter.galley(
        Pos2::new(
            rect.center().x - galley.size().x / 2.0,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        col,
    );
    resp
}

fn card(ui: &mut egui::Ui, title: &str, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::default()
        .fill(CARD_BG)
        .corner_radius(CornerRadius::same(14))
        .stroke(Stroke::new(1.0_f32, border()))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (bar, _) = ui.allocate_exact_size(Vec2::new(3.0, 14.0), Sense::hover());
                ui.painter()
                    .rect_filled(bar, CornerRadius::same(2), ACCENT);
                ui.label(RichText::new(title).size(13.0).strong().color(TEXT));
            });
            ui.add_space(8.0);
            add_contents(ui);
        });
}

fn status_row(ui: &mut egui::Ui, label: &str, value: (&str, Color32)) {
    ui.horizontal(|ui| {
        let (d, _) = ui.allocate_exact_size(Vec2::new(10.0, 10.0), Sense::hover());
        ui.painter().circle_filled(d.center(), 3.5, value.1);
        ui.label(RichText::new(label).size(13.0).color(HINT));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(value.0).size(13.0).strong().color(value.1));
        });
    });
}

fn step(ui: &mut egui::Ui, num: &str, text: &str) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::new(18.0, 18.0), Sense::hover());
        ui.painter().circle_filled(
            r.center(),
            9.0,
            Color32::from_rgba_unmultiplied(ACCENT.r(), ACCENT.g(), ACCENT.b(), 30),
        );
        ui.painter()
            .text(r.center(), Align2::CENTER_CENTER, num, FontId::proportional(11.0), ACCENT_HI);
        ui.label(RichText::new(text).size(12.5).color(TEXT));
    });
    ui.add_space(1.0);
}

#[derive(Clone, Copy)]
enum BtnKind {
    Primary,
    Success,
}

/// Nút có độ rộng xác định, gradient + hiệu ứng hover/press.
fn action_button_w(
    ui: &mut egui::Ui,
    label: &str,
    width: f32,
    enabled: bool,
    kind: BtnKind,
) -> egui::Response {
    let height = 42.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let corner = CornerRadius::same(10);
    let (base, hi) = match kind {
        BtnKind::Primary => (ACCENT, ACCENT_HI),
        BtnKind::Success => (Color32::from_rgb(58, 176, 118), Color32::from_rgb(110, 220, 160)),
    };
    let (top, bottom) = if !enabled {
        (Color32::from_gray(40), Color32::from_gray(32))
    } else if resp.is_pointer_button_down_on() {
        (lerp_color(base, Color32::BLACK, 0.18), lerp_color(base, Color32::BLACK, 0.30))
    } else if resp.hovered() {
        (lerp_color(hi, Color32::WHITE, 0.12), lerp_color(hi, Color32::BLACK, 0.06))
    } else {
        (lerp_color(base, Color32::WHITE, 0.08), lerp_color(base, Color32::BLACK, 0.10))
    };
    let painter = ui.painter_at(rect);
    paint_gradient(&painter, rect, top, bottom);
    painter.rect_stroke(
        rect,
        corner,
        Stroke::new(1.0_f32, Color32::from_white_alpha(36)),
        StrokeKind::Inside,
    );
    // Điểm nhấn sáng mỏng ở mép trên.
    painter.line_segment(
        [
            Pos2::new(rect.left() + 10.0, rect.top() + 1.5),
            Pos2::new(rect.right() - 10.0, rect.top() + 1.5),
        ],
        Stroke::new(1.0_f32, Color32::from_white_alpha(if enabled { 26 } else { 10 })),
    );
    let text_color = if enabled { Color32::WHITE } else { Color32::from_gray(130) };
    let galley = painter.layout_no_wrap(
        RichText::new(label).size(14.5).strong().text().to_string(),
        FontId::proportional(14.5),
        text_color,
    );
    painter.galley(
        Pos2::new(
            rect.center().x - galley.size().x / 2.0,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        text_color,
    );
    resp
}

/// Công tắc trượt có animation.
fn switch(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let size = Vec2::new(46.0, 26.0);
    let (rect, mut resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let anim = ui.ctx().animate_bool(ui.id().with("sw_on"), *on);
    let corner = CornerRadius::same(14);
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, corner, lerp_color(Color32::from_gray(52), ACCENT, anim));
    painter.rect_stroke(
        rect,
        corner,
        Stroke::new(1.0_f32, Color32::from_white_alpha(24)),
        StrokeKind::Inside,
    );
    let d = rect.height() - 10.0;
    let min_cx = rect.left() + 5.0 + d / 2.0;
    let max_cx = rect.right() - 5.0 - d / 2.0;
    let cx = min_cx + (max_cx - min_cx) * anim;
    painter.circle_filled(Pos2::new(cx, rect.center().y), d / 2.0, Color32::WHITE);
    if resp.hovered() {
        painter.circle_stroke(
            Pos2::new(cx, rect.center().y),
            d / 2.0 + 2.0,
            Stroke::new(1.0_f32, Color32::from_white_alpha(50)),
        );
    }
    resp
}

/// Chấm trạng thái dạng viên thuốc (pill), nhấp nháy khi hoạt động.
fn status_pill(ui: &mut egui::Ui, text: &str, color: Color32, pulsing: bool) {
    let galley = ui.painter().layout_no_wrap(
        RichText::new(text).size(12.5).strong().text().to_string(),
        FontId::proportional(12.5),
        color,
    );
    let pad_x = 12.0;
    let dot_r = 4.0;
    let w = pad_x * 2.0 + dot_r * 2.0 + 8.0 + galley.size().x;
    let h = 26.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    let corner = CornerRadius::same(13);
    let bg = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 24);
    let border = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 80);
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, corner, bg);
    painter.rect_stroke(rect, corner, Stroke::new(1.0_f32, border), StrokeKind::Inside);
    let dot_c = Pos2::new(rect.left() + pad_x + dot_r, rect.center().y);
    if pulsing {
        let t = ui.input(|i| i.time);
        let p = ((t * 4.0).sin() * 0.5 + 0.5) as f32;
        painter.circle_filled(
            dot_c,
            dot_r + p * 3.5,
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), (70.0 * (1.0 - p)) as u8),
        );
        ui.ctx().request_repaint_after(Duration::from_millis(50));
    }
    painter.circle_filled(dot_c, dot_r, color);
    painter.galley(
        Pos2::new(rect.left() + pad_x + dot_r * 2.0 + 8.0, rect.center().y - galley.size().y / 2.0),
        galley,
        color,
    );
}

/// Logo dạng ô vuông bo tròn với biểu tượng 4 icon desktop.
fn logo(ui: &mut egui::Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(size, size), Sense::hover());
    let corner = CornerRadius::same((size * 0.26) as u8);
    let painter = ui.painter_at(rect);
    paint_gradient(&painter, rect, ACCENT_HI, ACCENT);
    painter.rect_stroke(
        rect,
        corner,
        Stroke::new(1.0_f32, Color32::from_white_alpha(50)),
        StrokeKind::Inside,
    );
    let m = size * 0.20;
    let cell = size * 0.26;
    let gap = size * 0.05;
    for i in 0..2 {
        for j in 0..2 {
            let c = Rect::from_min_size(
                Pos2::new(
                    rect.left() + m + i as f32 * (cell + gap),
                    rect.top() + m + j as f32 * (cell + gap),
                ),
                Vec2::new(cell, cell),
            );
            painter.rect_filled(c, CornerRadius::same(3), Color32::from_rgb(236, 241, 255));
        }
    }
}

/// Toast thông báo "đẩy lên" từ đáy, mờ dần.
fn toast(ui: &mut egui::Ui, status: &Option<(String, Color32)>, born: Option<Instant>) {
    let (msg, color) = match status {
        Some(s) => s,
        None => return,
    };
    let born = match born {
        Some(b) => b,
        None => return,
    };
    let age = born.elapsed().as_secs_f32();
    let max_age = 3.5;
    if age > max_age {
        return;
    }
    let fade_in = (age / 0.15).min(1.0);
    let fade_out = ((max_age - age) / 0.4).clamp(0.0, 1.0);
    let alpha = fade_in.min(fade_out);
    let slide = (0.18 - age).max(0.0) / 0.18 * 16.0; // push up
    let galley = ui.painter().layout_no_wrap(
        RichText::new(msg).size(13.0).text().to_string(),
        FontId::proportional(13.0),
        Color32::WHITE,
    );
    let pad = Vec2::new(16.0, 9.0);
    let size = galley.size() + pad * 2.0;
    let rect = ui.max_rect();
    let pos = Pos2::new(
        rect.center().x - size.x / 2.0,
        rect.bottom() - size.y - 24.0 + slide,
    );
    let pill = Rect::from_min_size(pos, size);
    let bg = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), (235.0 * alpha) as u8);
    let border = Color32::from_rgba_unmultiplied(255, 255, 255, (70.0 * alpha) as u8);
    let painter = ui.painter_at(pill);
    painter.rect_filled(pill, CornerRadius::same(12), bg);
    painter.rect_stroke(pill, CornerRadius::same(12), Stroke::new(1.0_f32, border), StrokeKind::Inside);
    painter.galley(
        Pos2::new(pill.left() + pad.x, pill.center().y - galley.size().y / 2.0),
        galley,
        Color32::from_rgba_unmultiplied(255, 255, 255, (255.0 * alpha) as u8),
    );
    ui.ctx().request_repaint_after(Duration::from_millis(33));
}

fn paint_gradient(painter: &egui::Painter, rect: Rect, top: Color32, bottom: Color32) {
    let bands = 40;
    let h = rect.height() / bands as f32;
    for i in 0..bands {
        let t = i as f32 / (bands - 1) as f32;
        let y = rect.top() + i as f32 * h;
        painter.rect_filled(
            Rect::from_min_max(Pos2::new(rect.left(), y), Pos2::new(rect.right(), y + h + 0.5)),
            CornerRadius::ZERO,
            lerp_color(top, bottom, t),
        );
    }
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgb(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t).round() as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t).round() as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t).round() as u8,
    )
}

/// Dùng font hệ thống (Segoe UI) để hiển thị đầy đủ tiếng Việt.
fn install_fonts(ctx: &egui::Context) {
    let candidates = [
        r"C:\Windows\Fonts\segoeui.ttf",
        r"C:\Windows\Fonts\arial.ttf",
        r"C:\Windows\Fonts\bahnschrift.ttf",
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            let mut fonts = FontDefinitions::default();
            fonts
                .font_data
                .insert("system".to_owned(), FontData::from_owned(bytes).into());
            for family in [FontFamily::Proportional, FontFamily::Monospace] {
                if let Some(list) = fonts.families.get_mut(&family) {
                    list.insert(0, "system".to_owned());
                }
            }
            ctx.set_fonts(fonts);
            return;
        }
    }
}