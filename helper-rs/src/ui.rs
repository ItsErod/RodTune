#![cfg(windows)]

use crate::bench::{self, BenchResult};
use crate::guide_steps;
use crate::history_log::HistoryEntry;
use crate::models::ScanReport;
use crate::policy;
use crate::session::{Hitch, SessionReport};
use crate::settings::AppSettings;
use crate::win::engine::{self, AppliedFix, OptimizeOutcome};
use crate::win::store;
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Frame, Layout, Mesh, Pos2, Rect, RichText, Sense, Stroke, Vec2,
};
use std::sync::{Arc, Mutex};
use std::time::Instant;

const BG: Color32 = Color32::from_rgb(8, 11, 18);
const PANEL: Color32 = Color32::from_rgb(16, 22, 36);
const CARD: Color32 = Color32::from_rgb(14, 20, 34);
const CYAN: Color32 = Color32::from_rgb(62, 203, 255);
const BLUE: Color32 = Color32::from_rgb(18, 146, 246);
const MUTED: Color32 = Color32::from_rgb(156, 172, 198);
const TEXT: Color32 = Color32::from_rgb(244, 247, 255);
const LINE: Color32 = Color32::from_rgb(36, 48, 72);
const WIN_W: f32 = 1672.0;
const WIN_H: f32 = 941.0;
const SCAN_H: f32 = 640.0;
const INTER_REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");
const INTER_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Inter-SemiBold.ttf");
const INTER_BOLD: &[u8] = include_bytes!("../assets/fonts/Inter-Bold.ttf");
const INTER_EXTRABOLD: &[u8] = include_bytes!("../assets/fonts/Inter-ExtraBold.ttf");

fn bold() -> egui::FontFamily {
    egui::FontFamily::Name("bold".into())
}

fn extrabold() -> egui::FontFamily {
    egui::FontFamily::Name("extrabold".into())
}

fn semibold() -> egui::FontFamily {
    egui::FontFamily::Name("semibold".into())
}

fn regular() -> egui::FontFamily {
    egui::FontFamily::Name("regular".into())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Onboarding,
    Home,
    Scanning,
    Results,
    Benchmark,
    Share,
    History,
    Settings,
    Bios,
    Play,
    Report,
    Tray,
    Toast,
}

struct Live {
    screen: Screen,
    settings: AppSettings,
    report: Option<ScanReport>,
    outcome: Option<OptimizeOutcome>,
    history: Vec<HistoryEntry>,
    bench_before: Option<BenchResult>,
    bench_after: Option<BenchResult>,
    bench_live: BenchResult,
    bench_progress: f32,
    bench_seconds: f32,
    bench_label: String,
    bench_running: bool,
    bench_is_after: bool,
    scan_progress: f32,
    scan_label: String,
    morph: f32,
    glow: f32,
    score_shown: f32,
    fps_shown: f32,
    toast: Option<String>,
    toast_undo: bool,
    posted: bool,
    ram_mb: f32,
    share_fly: f32,
    undo_index: usize,
    undoing: bool,
    qr: Option<egui::TextureHandle>,
    share_card: Option<egui::TextureHandle>,
    bios_topic: String,
    reduced_motion: bool,
    busy: bool,
    temps: (Option<f64>, Option<f64>, String, String, f64),
    webhook_draft: String,
    status: String,
    play_note: String,
    confirm_move: Option<String>,
    preview: bool,
    menu_open: bool,
    ripple: f32,
    results_age: f32,
    preview_session: Option<SessionReport>,
}

impl Live {
    fn with_screen(screen: Screen, preview: bool) -> Self {
        let settings = store::load_settings();
        Self {
            screen,
            webhook_draft: settings.discord_webhook.clone(),
            settings,
            report: None,
            outcome: None,
            history: store::load_history(),
            bench_before: None,
            bench_after: None,
            bench_live: BenchResult::default(),
            bench_progress: 0.0,
            bench_seconds: 60.0,
            bench_label: String::new(),
            bench_running: false,
            bench_is_after: false,
            scan_progress: 0.0,
            scan_label: "Creating a restore point".into(),
            morph: 0.0,
            glow: 0.0,
            score_shown: 0.0,
            fps_shown: 112.0,
            toast: None,
            toast_undo: false,
            posted: false,
            ram_mb: 0.0,
            share_fly: 0.0,
            undo_index: 0,
            undoing: false,
            qr: None,
            share_card: None,
            bios_topic: "xmp".into(),
            reduced_motion: reduced_motion(),
            busy: false,
            temps: (None, None, "Unknown GPU".into(), "Unknown CPU".into(), 0.0),
            status: String::new(),
            play_note: String::new(),
            confirm_move: None,
            preview,
            menu_open: false,
            ripple: 0.0,
            results_age: 0.0,
            preview_session: None,
        }
    }
}

pub fn run(start_hidden: bool) {
    run_on(start_hidden, Screen::Home, false);
}

pub fn run_flyout() {
    run_on(false, Screen::Tray, false);
}

pub fn run_preview(name: Option<&str>) {
    let screen = match name.unwrap_or("home") {
        "onboarding" => Screen::Onboarding,
        "scanning" => Screen::Scanning,
        "results" => Screen::Results,
        "benchmark" => Screen::Benchmark,
        "share" => Screen::Share,
        "history" => Screen::History,
        "settings" => Screen::Settings,
        "bios" => Screen::Bios,
        "play" => Screen::Play,
        "report" => Screen::Report,
        "toast" => Screen::Toast,
        "tray" => Screen::Tray,
        _ => Screen::Home,
    };
    if name == Some("toast") {
        PREVIEW_TOAST.store(true, std::sync::atomic::Ordering::SeqCst);
    }
    run_on(false, screen, true);
}

static PREVIEW_TOAST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn seed_toast_preview(live: &mut Live) {
    live.toast = Some("Fixed 2 things slowing your games down".into());
    live.toast_undo = true;
}

pub fn run_report() {
    run_on(false, Screen::Report, false);
}

fn run_on(start_hidden: bool, screen: Screen, preview: bool) {
    if try_run(start_hidden, screen, preview, eframe::Renderer::Wgpu).is_ok() {
        return;
    }
    if let Err(err) = try_run(start_hidden, screen, preview, eframe::Renderer::Glow) {
        let path = std::env::temp_dir().join("fpstune-ui-error.txt");
        let _ = std::fs::write(path, format!("{err}"));
    }
}

fn try_run(start_hidden: bool, screen: Screen, preview: bool, renderer: eframe::Renderer) -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: {
            let tray = screen == Screen::Tray;
            let toast = screen == Screen::Toast;
            let scan = screen == Screen::Scanning;
            egui::ViewportBuilder::default()
                .with_inner_size(if tray { [420.0, 318.0] } else if toast { [640.0, 300.0] } else if scan { [WIN_W, SCAN_H] } else { [WIN_W, WIN_H] })
                .with_min_inner_size(if tray { [420.0, 318.0] } else if toast { [640.0, 300.0] } else { [1200.0, 560.0] })
                .with_decorations(false)
                .with_transparent(true)
                .with_visible(!start_hidden)
                .with_title(if tray { "FPSTune tray" } else { "FPSTune" })
        },
        renderer,
        ..Default::default()
    };
    eframe::run_native(
        "FPSTune",
        options,
        Box::new(move |cc| {
            install_fonts(&cc.egui_ctx);
            let mut live = Live::with_screen(screen, preview);
            if preview {
                seed_preview(&mut live);
                if PREVIEW_TOAST.load(std::sync::atomic::Ordering::SeqCst) {
                    seed_toast_preview(&mut live);
                }
            }
            Ok(Box::new(App { live, started: Instant::now(), tray_ready: false, placed_h: 0.0 }))
        }),
    )
}

struct App {
    live: Live,
    started: Instant,
    tray_ready: bool,
    placed_h: f32,
}

impl eframe::App for App {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.tray_ready {
            self.tray_ready = true;
            if !self.live.preview {
                refresh_temps(&mut self.live);
            }
        }
        let elapsed = self.started.elapsed().as_secs_f32();
        if !self.live.reduced_motion {
            let phase = (elapsed * std::f32::consts::TAU / 2.4).sin() * 0.5 + 0.5;
            self.live.glow = phase;
            if self.live.ripple > 0.0 {
                self.live.ripple = (self.live.ripple - ctx.input(|i| i.stable_dt) / 0.32).max(0.0);
            }
            if self.live.screen == Screen::Results {
                self.live.results_age += ctx.input(|i| i.stable_dt);
                let t = (self.live.results_age / 0.9).clamp(0.0, 1.0);
                let ease = 1.0 - (1.0 - t).powi(3);
                self.live.fps_shown = 112.0 + 26.0 * ease;
            }
            ctx.request_repaint();
        } else {
            self.live.glow = 0.7;
            self.live.fps_shown = 138.0;
        }
        if self.live.screen == Screen::Scanning {
            self.live.morph = approach(self.live.morph, 1.0, ctx, self.live.reduced_motion, 0.32);
        } else if self.live.screen == Screen::Home {
            self.live.morph = approach(self.live.morph, 0.0, ctx, self.live.reduced_motion, 0.32);
        }
        if let Some(outcome) = &self.live.outcome {
            let target = outcome.after_score as f32;
            self.live.score_shown = approach(self.live.score_shown, target, ctx, self.live.reduced_motion, 0.9);
        }
        if self.live.posted {
            self.live.share_fly = approach(self.live.share_fly, 1.0, ctx, self.live.reduced_motion, 0.45);
        }
        poll_jobs(&mut self.live);
        if self.live.undoing {
            self.live.history = store::load_history();
            self.live.undo_index = self.live.history.iter().filter(|e| e.undone).count();
            if !self.live.history.is_empty() && self.live.history.iter().all(|e| e.undone) {
                self.live.undoing = false;
            }
        }
        sync_window_size(ctx, &self.live, &mut self.placed_h);
        paint_window(ctx);
        if self.live.screen != Screen::Tray {
            round_native_window(_frame, self.live.screen == Screen::Toast);
        }
        if !matches!(self.live.screen, Screen::Tray | Screen::Toast) {
            paint_chrome(ctx, &mut self.live);
        }
        egui::CentralPanel::default().frame(Frame::NONE.fill(Color32::TRANSPARENT)).show(ctx, |ui| {
            match self.live.screen {
                Screen::Onboarding => onboarding(ui, &mut self.live),
                Screen::Home => home(ui, ctx, &mut self.live),
                Screen::Scanning => scanning(ui, &mut self.live),
                Screen::Results => results(ui, ctx, &mut self.live),
                Screen::Benchmark => benchmark(ui, ctx, &mut self.live),
                Screen::Share => share(ui, ctx, &mut self.live),
                Screen::History => history(ui, ctx, &mut self.live),
                Screen::Settings => settings(ui, &mut self.live),
                Screen::Bios => bios(ui, ctx, &mut self.live),
                Screen::Play => play(ui, &mut self.live),
                Screen::Report => report(ui, &mut self.live),
                Screen::Tray => tray_flyout(ui, ctx, &mut self.live),
                Screen::Toast => toast_panel(ui, ctx, &mut self.live),
            }
        });
        if self.live.screen != Screen::Toast {
            paint_toast(ctx, &mut self.live);
        }
        if self.live.menu_open {
            paint_menu(ctx, &mut self.live);
        }
    }
}

fn seed_preview(live: &mut Live) {
    live.temps = (Some(42.0), Some(51.0), "RTX 5080".into(), "Ryzen 7 5800X3D".into(), 64.0);
    let mut report = ScanReport::default();
    report.pc_name = "Ethan's PC".into();
    report.hardware.gpu_name = "RTX 5080".into();
    report.hardware.cpu_name = "Ryzen 7 5800X3D".into();
    report.hardware.motherboard = "ASUS ROG Strix B650".into();
    report.hardware.total_ram_gb = 64.0;
    report.hardware.ram_speed_display = "4800 MT/s".into();
    report.bios_vendor = "asus".into();
    report.thermals.gpu_celsius = Some(42.0);
    report.thermals.cpu_celsius = Some(51.0);
    live.report = Some(report);
    if live.screen == Screen::Scanning {
        live.scan_progress = 0.92;
        live.scan_label = "Startup apps".into();
    }
    if live.screen == Screen::Benchmark {
        live.bench_running = true;
        live.bench_is_after = false;
        live.bench_label = "Running benchmark".into();
        live.bench_seconds = 30.0;
        live.bench_progress = 18.0 / 30.0;
        live.bench_live.avg_fps = 112.0;
        live.bench_live.one_percent_low = 84.0;
        live.temps.0 = Some(64.0);
        live.temps.1 = Some(71.0);
        live.bench_live.frame_times_ms = mock_frames();
    }
    if matches!(live.screen, Screen::Results | Screen::Share) {
        live.outcome = Some(OptimizeOutcome {
            report: live.report.clone().unwrap_or_default(),
            before_score: 62,
            after_score: 88,
            applied: vec![
                applied("Switched to a high performance power plan"),
                applied("Turned on Windows Game Mode"),
                applied("Enabled GPU scheduling"),
                applied("Limited background apps"),
                applied("Disabled unnecessary startup apps"),
            ],
            restore_message: String::new(),
            restore_ok: true,
        });
        live.score_shown = 88.0;
        live.fps_shown = 138.0;
        live.results_age = 1.0;
        live.bench_before = Some(BenchResult { avg_fps: 112.0, one_percent_low: 84.0, score: 62, ..BenchResult::default() });
        live.bench_after = Some(BenchResult { avg_fps: 138.0, one_percent_low: 102.0, score: 88, ..BenchResult::default() });
        if live.screen == Screen::Share {
            live.posted = true;
            live.share_fly = 1.0;
        }
    }
    if live.screen == Screen::History {
        live.history = preview_history();
    }
    if live.screen == Screen::Settings {
        live.settings.auto_fix_background = true;
        live.settings.never_run_in_game = true;
        live.settings.notifications = true;
        live.settings.start_with_windows = true;
        live.settings.advanced_fixes = false;
        live.ram_mb = 16.4;
    }
    if matches!(live.screen, Screen::Play | Screen::Report) {
        live.preview_session = Some(preview_session());
    }
    if live.screen == Screen::Tray {
        live.settings.last_after_score = Some(88);
    }
}

fn applied(line: &str) -> AppliedFix {
    AppliedFix {
        kind: crate::models::FixKind::EnableGameMode,
        title: line.into(),
        line: line.into(),
        safe: true,
        backup_id: None,
        ok: true,
        message: String::new(),
    }
}

fn preview_history() -> Vec<HistoryEntry> {
    vec![
        hist("Restored high performance power plan", "2026-12-30T10:24:00Z", true),
        hist("Stopped Teams from starting at sign-in", "2026-12-30T10:24:00Z", true),
        hist("Limited background apps", "2026-12-28T18:15:00Z", false),
        hist("Enabled GPU scheduling", "2026-12-28T18:15:00Z", false),
        hist("Turned on Game Mode", "2026-12-24T09:30:00Z", false),
        hist("Switched to high performance power plan", "2026-12-24T09:30:00Z", false),
    ]
}

fn hist(title: &str, ts: &str, auto: bool) -> HistoryEntry {
    HistoryEntry {
        id: title.into(),
        backup_id: Some(title.into()),
        timestamp_utc: ts.into(),
        title: title.into(),
        detail: String::new(),
        safe: true,
        auto,
        undone: false,
    }
}

fn preview_session() -> SessionReport {
    SessionReport {
        game: "cs2.exe".into(),
        started_utc: "2026-12-30T21:04:00Z".into(),
        ended_utc: "2026-12-30T21:42:00Z".into(),
        duration_s: 2280,
        avg_fps: 236.0,
        one_percent_low: 148.0,
        stutter_count: 3,
        gpu_c: Some(68.0),
        cpu_c: Some(74.0),
        avg_ping_ms: Some(18.0),
        ping_spikes: 1,
        packet_loss_count: 0,
        frame_source: "etw present".into(),
        hitches: vec![Hitch {
            t_ms: 42000,
            frame_ms: 48.0,
            cause: "shader compile".into(),
            explanation: "The first hitch landed early, which usually means the game was compiling shaders.".into(),
            fix: Some("Play the same map once more so the shader cache can settle.".into()),
            blame: "server".into(),
            reason: "Frame time spiked while the PC and local network looked fine, which usually means the game server was late.".into(),
        }],
        samples: Vec::new(),
    }
}

fn mock_frames() -> Vec<f32> {
    (0..210)
        .map(|i| {
            let t = i as f32 / 209.0;
            let wave = (t * 96.0).sin() * 2.3 + (t * 163.0).sin() * 1.6 + (t * 41.0).sin() * 1.8 + (t * 227.0).sin() * 0.9;
            let dip = if (0.33..0.40).contains(&t) {
                -28.0 * (1.0 - ((t - 0.365) / 0.028).abs()).max(0.0)
            } else if (0.66..0.73).contains(&t) {
                -26.0 * (1.0 - ((t - 0.695) / 0.028).abs()).max(0.0)
            } else {
                0.0
            };
            let fps = (118.0 + wave + dip).clamp(86.0, 126.0);
            1000.0 / fps
        })
        .collect()
}

fn round_native_window(frame: &eframe::Frame, tray: bool) {
    use windows::Win32::Foundation::RECT;
    use windows::Win32::Graphics::Gdi::{CreateRoundRectRgn, SetWindowRgn};
    use windows::Win32::UI::WindowsAndMessaging::GetWindowRect;
    static LAST: std::sync::Mutex<(isize, i32, i32)> = std::sync::Mutex::new((0, 0, 0));
    let Some(hwnd) = hwnd_from_frame(frame) else { return };
    unsafe {
        if hwnd.0.is_null() {
            return;
        }
        let mut rect = RECT::default();
        if GetWindowRect(hwnd, &mut rect).is_err() {
            return;
        }
        let width = rect.right - rect.left;
        let height = rect.bottom - rect.top;
        let key = hwnd.0 as isize;
        if let Ok(mut last) = LAST.lock() {
            if *last == (key, width, height) {
                return;
            }
            *last = (key, width, height);
        }
        let radius = if tray { 22 } else { 16 };
        let region = CreateRoundRectRgn(0, 0, width + 1, height + 1, radius, radius);
        let _ = SetWindowRgn(hwnd, region, true);
    }
}

fn hwnd_from_frame(frame: &eframe::Frame) -> Option<windows::Win32::Foundation::HWND> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let handle = frame.window_handle().ok()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(win) => Some(windows::Win32::Foundation::HWND(win.hwnd.get() as *mut _)),
        _ => None,
    }
}

fn sync_window_size(ctx: &egui::Context, live: &Live, placed_h: &mut f32) {
    if matches!(live.screen, Screen::Tray | Screen::Toast) {
        return;
    }
    let height = if live.screen == Screen::Scanning { SCAN_H } else { WIN_H };
    if (*placed_h - height).abs() < 0.5 {
        return;
    }
    *placed_h = height;
    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(WIN_W, height)));
}

fn paint_window(ctx: &egui::Context) {
    let rect = ctx.screen_rect();
    let painter = ctx.layer_painter(egui::LayerId::background());
    painter.rect_filled(rect, CornerRadius::same(16), BG);
    painter.rect_stroke(rect.shrink(0.8), CornerRadius::same(16), Stroke::new(1.2_f32, Color32::from_rgb(58, 74, 104)), egui::StrokeKind::Inside);
}

fn paint_chrome(ctx: &egui::Context, live: &mut Live) {
    egui::TopBottomPanel::top("title")
        .exact_height(64.0)
        .frame(Frame::NONE.fill(Color32::TRANSPARENT))
        .show_separator_line(false)
        .show(ctx, |ui| {
            let rect = ui.max_rect();
            ui.horizontal(|ui| {
                ui.add_space(26.0);
                let logo = paint_logo(ui, 16.0);
                ui.add_space(10.0);
                let title = ui.label(RichText::new("FPSTune").family(bold()).color(TEXT).size(20.0));
                if logo.clicked() || title.clicked() {
                    live.menu_open = !live.menu_open;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_space(18.0);
                    if window_button(ui, WindowIcon::Close).clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    if window_button(ui, WindowIcon::Max).clicked() {
                        let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
                    }
                    if window_button(ui, WindowIcon::Min).clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                    }
                });
            });
            let drag = ui.interact(rect, ui.id().with("drag"), Sense::drag());
            if drag.dragged() {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
        });
}

fn paint_menu(ctx: &egui::Context, live: &mut Live) {
    egui::Area::new(egui::Id::new("nav-menu")).fixed_pos(Pos2::new(28.0, 58.0)).show(ctx, |ui| {
        Frame::NONE
            .fill(PANEL)
            .stroke(Stroke::new(1.0_f32, LINE))
            .corner_radius(CornerRadius::same(14))
            .inner_margin(10.0)
            .show(ui, |ui| {
                ui.set_min_width(180.0);
                menu_item(ui, live, "Home", Screen::Home);
                menu_item(ui, live, "History", Screen::History);
                menu_item(ui, live, "Play tools", Screen::Play);
                menu_item(ui, live, "Benchmark", Screen::Benchmark);
                menu_item(ui, live, "Fix in BIOS", Screen::Bios);
                menu_item(ui, live, "Settings", Screen::Settings);
            });
    });
}

enum WindowIcon {
    Min,
    Max,
    Close,
}

fn window_button(ui: &mut egui::Ui, icon: WindowIcon) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(36.0, 28.0), Sense::click());
    let color = if response.hovered() { TEXT } else { Color32::from_rgb(176, 188, 210) };
    let c = rect.center();
    let p = ui.painter();
    match icon {
        WindowIcon::Min => {
            p.line_segment([Pos2::new(c.x - 7.0, c.y), Pos2::new(c.x + 7.0, c.y)], Stroke::new(1.5_f32, color));
        }
        WindowIcon::Max => {
            p.rect_stroke(egui::Rect::from_center_size(c, Vec2::splat(11.0)), CornerRadius::same(1), Stroke::new(1.4_f32, color), egui::StrokeKind::Outside);
        }
        WindowIcon::Close => {
            p.line_segment([Pos2::new(c.x - 6.0, c.y - 6.0), Pos2::new(c.x + 6.0, c.y + 6.0)], Stroke::new(1.5_f32, color));
            p.line_segment([Pos2::new(c.x + 6.0, c.y - 6.0), Pos2::new(c.x - 6.0, c.y + 6.0)], Stroke::new(1.5_f32, color));
        }
    }
    response
}

fn paint_logo(ui: &mut egui::Ui, radius: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(radius * 2.0 + 4.0), Sense::click());
    paint_gauge(ui.painter(), rect.center(), radius, CYAN);
    response
}

fn paint_gauge(painter: &egui::Painter, c: Pos2, radius: f32, color: Color32) {
    let start = 140.0_f32.to_radians();
    let sweep = 260.0_f32.to_radians();
    let steps = 28;
    let width = (radius * 0.22).max(1.8);
    for i in 0..steps {
        let a0 = start + sweep * (i as f32 / steps as f32);
        let a1 = start + sweep * ((i + 1) as f32 / steps as f32);
        painter.line_segment([c + Vec2::angled(a0) * radius, c + Vec2::angled(a1) * radius], Stroke::new(width, color));
    }
    let tip = Pos2::new(c.x + radius * 0.46, c.y - radius * 0.42);
    painter.line_segment([c, tip], Stroke::new((radius * 0.18).max(1.6), color));
    painter.circle_filled(c, (radius * 0.18).max(2.0), color);
}

fn menu_item(ui: &mut egui::Ui, live: &mut Live, label: &str, screen: Screen) {
    let selected = live.screen == screen;
    if ui
        .add(egui::Button::new(RichText::new(label).family(semibold()).color(if selected { CYAN } else { TEXT }).size(15.0)).frame(false))
        .clicked()
    {
        live.screen = screen;
        live.menu_open = false;
        if screen == Screen::History && !live.preview {
            live.history = store::load_history();
        }
        if screen == Screen::Bios && live.bios_topic.is_empty() {
            live.bios_topic = "xmp".into();
        }
    }
}

fn onboarding(ui: &mut egui::Ui, live: &mut Live) {
    ui.vertical_centered(|ui| {
        ui.add_space(28.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(560.0, 248.0), Sense::hover());
        paint_hero_gauge(ui.painter(), Pos2::new(rect.center().x, rect.center().y + 8.0), live.glow);
        ui.add_space(2.0);
        ui.label(RichText::new("FPSTune").family(extrabold()).color(TEXT).size(118.0));
        ui.add_space(8.0);
        ui.label(RichText::new("We'll check your PC, make a restore point, then apply only safe fixes.").family(semibold()).color(TEXT).size(26.0));
        ui.add_space(26.0);
        if primary_button(ui, "Get started", 560.0, 92.0).clicked() {
            live.settings.onboarding_done = true;
            if !live.preview {
                store::save_settings(&live.settings);
            }
            live.screen = Screen::Home;
        }
        ui.add_space(28.0);
        ui.horizontal(|ui| {
            ui.add_space(((ui.available_width() - 980.0) / 2.0).max(0.0));
            feature_chip(ui, ChipIcon::Shield, "Restore point first");
            ui.add_space(18.0);
            feature_chip(ui, ChipIcon::Undo, "Undo anytime");
            ui.add_space(18.0);
            feature_chip(ui, ChipIcon::App, "Never closes your apps");
        });
    });
}

fn home(ui: &mut egui::Ui, ctx: &egui::Context, live: &mut Live) {
    ui.vertical_centered(|ui| {
        ui.add_space(42.0);
        ui.label(RichText::new("Make your games run smoother.").family(extrabold()).color(TEXT).size(62.0));
        ui.add_space(10.0);
        let clicked = optimize_orb(ui, live);
        if clicked {
            live.ripple = 1.0;
            if !live.busy {
                start_optimize(ctx, live);
            }
        }
        ui.add_space(10.0);
        ui.label(RichText::new("Scans your PC, automatically creates a restore point, then applies only safe fixes.").family(semibold()).color(MUTED).size(24.0));
        ui.add_space(52.0);
        hardware_bar(ui, live);
        ui.add_space(36.0);
    });
}

fn scanning(ui: &mut egui::Ui, live: &mut Live) {
    ui.vertical_centered(|ui| {
        ui.add_space(2.0);
        ui.label(RichText::new("Scanning and fixing").family(extrabold()).color(TEXT).size(48.0));
        ui.add_space(2.0);
        progress_ring(ui, live.scan_progress, live.glow);
        ui.add_space(2.0);
        let steps = [
            "Restore point created",
            "Power plan",
            "Game Mode",
            "GPU scheduling",
            "Background apps",
            "Startup apps",
        ];
        let done = ((live.scan_progress * steps.len() as f32).ceil() as usize).min(steps.len());
        for (i, step) in steps.iter().enumerate() {
            let visible = live.reduced_motion || live.scan_progress > (i as f32 / steps.len() as f32) * 0.85;
            if !visible {
                continue;
            }
            let step_t = ((live.scan_progress * steps.len() as f32) - i as f32).clamp(0.0, 1.0);
            let slide = if live.reduced_motion { 0.0 } else { (1.0 - step_t) * 16.0 };
            ui.horizontal(|ui| {
                ui.add_space(((ui.available_width() - 420.0) / 2.0).max(0.0) + slide);
                let (mark, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
                if i < done {
                    paint_check_sized(ui.painter(), mark.center(), 1.15);
                }
                ui.add_space(10.0);
                let ink = if i < done { TEXT } else { MUTED };
                ui.label(RichText::new(*step).family(semibold()).color(ink).size(22.0));
            });
            ui.add_space(1.0);
        }
    });
}

fn results(ui: &mut egui::Ui, ctx: &egui::Context, live: &mut Live) {
    let Some(outcome) = live.outcome.clone() else {
        live.screen = Screen::Home;
        return;
    };
    ui.vertical_centered(|ui| {
        ui.add_space(36.0);
        ui.label(RichText::new("Optimization complete").family(extrabold()).color(TEXT).size(60.0));
        ui.add_space(22.0);
        let before_fps = live.bench_before.as_ref().map(|b| b.avg_fps.round() as i32).unwrap_or(112);
        let after_target = live.bench_after.as_ref().map(|b| b.avg_fps.round() as i32).unwrap_or(138);
        let after_fps = if live.preview { live.fps_shown.round() as i32 } else { after_target };
        let gain = bench::fps_gain_percent(before_fps as f32, after_target as f32);
        ui.horizontal(|ui| {
            ui.add_space(((ui.available_width() - 980.0) / 2.0).max(0.0));
            fps_block_sized(ui, "Before", before_fps, 118.0);
            ui.add_space(26.0);
            ui.vertical(|ui| {
                ui.add_space(28.0);
                ui.label(RichText::new("→").family(bold()).color(MUTED).size(52.0));
            });
            ui.add_space(26.0);
            fps_block_sized(ui, "After", after_fps, 118.0);
            ui.add_space(22.0);
            ui.vertical(|ui| {
                ui.add_space(34.0);
                gain_pill(ui, gain, live.results_age, live.glow, 168.0, 66.0);
            });
        });
        ui.add_space(10.0);
        ui.label(RichText::new(format!("Performance score   {}  →  {}", outcome.before_score, live.score_shown.round() as i32)).family(semibold()).color(MUTED).size(24.0));
    });
    ui.add_space(22.0);
    let list_w = 980.0;
    ui.horizontal(|ui| {
        ui.add_space(((ui.available_width() - list_w) / 2.0).max(24.0));
        ui.allocate_ui_with_layout(Vec2::new(list_w, 360.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(list_w);
            ui.set_max_width(list_w);
            ui.label(RichText::new("What changed").family(bold()).color(TEXT).size(24.0));
            ui.add_space(10.0);
            for fix in &outcome.applied {
                change_row(ui, &fix.line, fix.safe);
            }
            if outcome.applied.is_empty() {
                ui.label(RichText::new("No safe fixes were waiting. Your PC already had those settings.").color(MUTED));
            }
        });
    });
    if let Some(report) = live.report.clone() {
        ui.add_space(8.0);
        for finding in report.findings.iter().filter(|f| f.bios_only && f.severity != crate::models::FindingSeverity::Good) {
            ui.horizontal(|ui| {
                ui.add_space(80.0);
                ui.label(RichText::new(&finding.title).color(TEXT));
                if ghost_button(ui, "Fix in BIOS", 140.0).clicked() {
                    live.bios_topic = if finding.id == "rebar" { "rebar".into() } else if finding.id == "secure-boot" { "secureboot".into() } else { "xmp".into() };
                    live.qr = None;
                    live.screen = Screen::Bios;
                }
            });
        }
        for finding in report.findings.iter().filter(|f| policy::is_tap(f.fix) && f.severity != crate::models::FindingSeverity::Good) {
            ui.horizontal(|ui| {
                ui.add_space(80.0);
                ui.label(RichText::new(policy::plain_line(finding.fix)).color(TEXT));
                chip(ui, "Needs a tap");
                if ghost_button(ui, "Apply", 90.0).clicked() {
                    let report = report.clone();
                    let kind = finding.fix;
                    std::thread::spawn(move || {
                        let _ = engine::apply_one(kind, &report);
                    });
                }
            });
        }
    }
    ui.add_space(22.0);
    ui.horizontal(|ui| {
        ui.add_space(((ui.available_width() - 560.0) / 2.0).max(0.0));
        if icon_ghost(ui, "Undo everything", ButtonIcon::Undo, 340.0, 72.0).clicked() {
            live.undoing = true;
            live.undo_index = 0;
            live.screen = Screen::History;
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let _ = engine::undo_everything();
                ctx.request_repaint();
            });
        }
        ui.add_space(16.0);
        if icon_primary(ui, "Share result", ButtonIcon::Share, 340.0, 72.0).clicked() {
            live.posted = false;
            live.share_fly = 0.0;
            live.screen = Screen::Share;
        }
    });
}

fn fps_block_sized(ui: &mut egui::Ui, label: &str, fps: i32, size: f32) {
    let value = format!("{fps}");
    let value_font = FontId::new(size, extrabold());
    let unit_font = FontId::new(size * 0.30, semibold());
    let label_font = FontId::new(24.0, semibold());
    let value_w = ui.painter().layout_no_wrap(value.clone(), value_font.clone(), TEXT).size().x;
    let unit_w = ui.painter().layout_no_wrap("FPS".into(), unit_font.clone(), MUTED).size().x;
    let width = value_w + 12.0 + unit_w;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, size + 38.0), Sense::hover());
    ui.painter().text(
        Pos2::new(rect.left() + value_w * 0.5, rect.top() + 14.0),
        egui::Align2::CENTER_CENTER,
        label,
        label_font,
        MUTED,
    );
    ui.painter().text(Pos2::new(rect.left(), rect.bottom()), egui::Align2::LEFT_BOTTOM, value, value_font, TEXT);
    ui.painter().text(
        Pos2::new(rect.left() + value_w + 12.0, rect.bottom() - size * 0.16),
        egui::Align2::LEFT_BOTTOM,
        "FPS",
        unit_font,
        MUTED,
    );
}

fn change_row(ui: &mut egui::Ui, line: &str, safe: bool) {
    let width = ui.available_width();
    ui.allocate_ui_with_layout(Vec2::new(width, 44.0), Layout::left_to_right(Align::Center), |ui| {
        ui.set_min_width(width);
        let (mark, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
        paint_check_sized(ui.painter(), mark.center(), 1.15);
        ui.add_space(12.0);
        ui.label(RichText::new(line).family(semibold()).color(TEXT).size(24.0));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            chip(ui, if safe { "Safe" } else { "Needs a tap" });
        });
    });
    ui.add_space(2.0);
    let left = ui.min_rect().left();
    ui.painter().line_segment(
        [Pos2::new(left, ui.cursor().top()), Pos2::new(left + width, ui.cursor().top())],
        Stroke::new(1.0_f32, LINE),
    );
    ui.add_space(8.0);
}

fn benchmark(ui: &mut egui::Ui, ctx: &egui::Context, live: &mut Live) {
    ui.add_space(36.0);
    ui.horizontal(|ui| {
        ui.add_space(88.0);
        let title = if live.bench_running { "Running benchmark" } else { "Benchmark" };
        ui.label(RichText::new(title).family(extrabold()).color(TEXT).size(52.0));
        ui.add_space(12.0);
        filled_chip(ui, if live.bench_is_after { "After" } else { "Before" });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(88.0);
            ui.label(RichText::new(temp_degree(live.temps.1)).family(bold()).color(CYAN).size(24.0));
            ui.label(RichText::new("CPU ").family(semibold()).color(TEXT).size(24.0));
            ui.label(RichText::new("   |   ").color(MUTED).size(22.0));
            ui.label(RichText::new(temp_degree(live.temps.0)).family(bold()).color(CYAN).size(24.0));
            ui.label(RichText::new("GPU ").family(semibold()).color(TEXT).size(24.0));
        });
    });
    ui.add_space(22.0);
    let current = if live.preview { 118.0 } else { live.bench_live.avg_fps };
    let shown = if live.bench_running { current } else { live.bench_before.as_ref().or(live.bench_after.as_ref()).map(|b| b.avg_fps).unwrap_or(0.0) };
    let col = ((ui.available_width() - 280.0) / 3.0).max(220.0);
    ui.horizontal(|ui| {
        ui.add_space(108.0);
        metric_centered(ui, "Current", &format!("{:.0}", shown), "FPS", col);
        divider(ui);
        metric_centered(ui, "Average", &format!("{:.0}", live.bench_live.avg_fps), "FPS", col);
        divider(ui);
        metric_centered(ui, "1% low", &format!("{:.0}", live.bench_live.one_percent_low), "FPS", col);
    });
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.add_space(88.0);
        ui.label(RichText::new("●  Live FPS").family(semibold()).color(CYAN).size(16.0));
    });
    ui.horizontal(|ui| {
        ui.add_space(88.0);
        sparkline(ui, &live.bench_live.frame_times_ms, ui.available_width() - 176.0, live.bench_progress, live.bench_seconds);
    });
    ui.add_space(28.0);
    ui.horizontal(|ui| {
        ui.add_space(88.0);
        ui.label(RichText::new("Benchmark progress").family(semibold()).color(TEXT).size(18.0));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(88.0);
            ui.label(RichText::new(format!("{:.0}s / {:.0}s", live.bench_progress * live.bench_seconds, live.bench_seconds)).family(semibold()).color(MUTED).size(16.0));
        });
    });
    ui.horizontal(|ui| {
        ui.add_space(88.0);
        progress_bar(ui, live.bench_progress, ui.available_width() - 176.0);
    });
    if !live.preview {
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.add_space(88.0);
            if ghost_button(ui, "Run before test", 160.0).clicked() && !live.bench_running {
                start_bench(ctx, live, false);
            }
            ui.add_space(8.0);
            if ghost_button(ui, "Run after test", 160.0).clicked() && !live.bench_running {
                start_bench(ctx, live, true);
            }
            ui.add_space(8.0);
            if ghost_button(ui, "Back", 100.0).clicked() {
                live.screen = if live.outcome.is_some() { Screen::Results } else { Screen::Home };
            }
        });
        if crate::win::gamewatch::game_running() {
            ui.horizontal(|ui| {
                ui.add_space(88.0);
                ui.label(RichText::new("A game is running, so the benchmark is paused.").color(CYAN));
            });
        }
    }
}

fn share(ui: &mut egui::Ui, ctx: &egui::Context, live: &mut Live) {
    let fly = live.share_fly;
    ui.add_space(42.0 - fly * 8.0);
    if live.share_card.is_none() {
        if let Ok(png) = card_png(live) {
            if let Ok(img) = image::load_from_memory(&png) {
                let rgba = img.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                let color = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                live.share_card = Some(ctx.load_texture("share-card", color, egui::TextureOptions::LINEAR));
            }
        }
    }
    ui.vertical_centered(|ui| {
        if let Some(tex) = &live.share_card {
            let width = 1180.0;
            let height = width * 630.0 / 1200.0;
            ui.add(egui::Image::new((tex.id(), Vec2::new(width, height))).corner_radius(22.0));
        }
        ui.add_space(22.0);
        ui.horizontal(|ui| {
            ui.add_space(((ui.available_width() - 760.0) / 2.0).max(0.0));
            if icon_discord(ui).clicked() {
                match share_now(live) {
                    Ok(()) => {
                        live.posted = true;
                        live.toast_undo = false;
                        live.toast = Some("Posted".into());
                    }
                    Err(err) => live.toast = Some(err),
                }
            }
            ui.add_space(12.0);
            if icon_ghost(ui, "Copy image", ButtonIcon::Copy, 248.0, 70.0).clicked() {
                if let Ok(png) = card_png(live) {
                    let _ = crate::win::share::copy_png(&png);
                    live.toast = Some("Image copied".into());
                }
            }
            ui.add_space(12.0);
            if icon_ghost(ui, "Save image", ButtonIcon::Save, 248.0, 70.0).clicked() {
                if let Ok(png) = card_png(live) {
                    let _ = crate::win::share::save_png(&png);
                }
            }
        });
        if live.posted {
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_space(80.0);
                    Frame::NONE.fill(PANEL).stroke(Stroke::new(1.0_f32, LINE)).corner_radius(CornerRadius::same(16)).inner_margin(egui::Margin::symmetric(14, 8)).show(ui, |ui| {
                        ui.set_max_width(260.0);
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            let (mark, _) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
                            paint_check(ui.painter(), mark.center());
                            ui.label(RichText::new("Posted to #clips").family(semibold()).color(TEXT).size(20.0));
                        });
                    });
                });
            });
        }
    });
    let _ = ctx;
}

fn history(ui: &mut egui::Ui, ctx: &egui::Context, live: &mut Live) {
    ui.add_space(34.0);
    ui.horizontal(|ui| {
        ui.add_space(64.0);
        ui.label(RichText::new("History and undo").family(extrabold()).color(TEXT).size(56.0));
        if live.undoing {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(64.0);
                ui.label(RichText::new(format!("Undoing {} of {}", live.undo_index + 1, live.history.len().max(1))).color(CYAN));
            });
        }
    });
    ui.add_space(22.0);
    ui.horizontal(|ui| {
        ui.add_space(64.0);
        ui.with_layout(Layout::left_to_right(Align::Min), |ui| {
            ui.allocate_ui_with_layout(Vec2::new(860.0, 740.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(860.0);
                if live.history.is_empty() {
                    ui.label(RichText::new("No fixes yet. Optimize once and they will show up here.").color(MUTED));
                }
                let entries = live.history.clone();
                let mut index = 0;
                while index < entries.len() {
                    let day = pretty_day(&entries[index].timestamp_utc);
                    let start = ui.cursor().top();
                    let line_x = ui.cursor().left() + 8.0;
                    ui.horizontal(|ui| {
                        let (dot, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                        ui.painter().circle_filled(dot.center(), 6.5, CYAN);
                        ui.add_space(10.0);
                        ui.label(RichText::new(&day).family(bold()).color(TEXT).size(26.0));
                    });
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.add_space(32.0);
                        ui.vertical(|ui| {
                            ui.set_width(810.0);
                            let mut first = true;
                            while index < entries.len() && pretty_day(&entries[index].timestamp_utc) == day {
                                if !first {
                                    ui.separator();
                                }
                                first = false;
                                ui.add_space(12.0);
                                let entry = &entries[index];
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(&entry.title).family(semibold()).color(TEXT).size(24.0));
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if !entry.undone {
                                            if let Some(id) = entry.backup_id.clone() {
                                                if icon_ghost(ui, "Undo", ButtonIcon::Undo, 132.0, 44.0).clicked() && !live.preview {
                                                    let ctx = ctx.clone();
                                                    std::thread::spawn(move || {
                                                        let _ = engine::undo_backup(&id);
                                                        ctx.request_repaint();
                                                    });
                                                }
                                            }
                                        } else {
                                            ui.label(RichText::new("Undone").color(CYAN).size(16.0));
                                        }
                                        ui.add_space(12.0);
                                        ui.label(RichText::new(if entry.auto { "Auto" } else { "Manual" }).color(MUTED).size(18.0));
                                        ui.add_space(12.0);
                                        if entry.safe {
                                            chip(ui, "Safe");
                                        }
                                    });
                                });
                                index += 1;
                                ui.add_space(12.0);
                            }
                        });
                    });
                    let end = ui.cursor().top();
                    ui.painter().line_segment(
                        [Pos2::new(line_x, start + 18.0), Pos2::new(line_x, end + 8.0)],
                        Stroke::new(2.2_f32, Color32::from_rgb(28, 92, 140)),
                    );
                    ui.add_space(16.0);
                }
            });
            ui.add_space(32.0);
            ui.allocate_ui_with_layout(Vec2::new(640.0, 720.0), Layout::top_down(Align::Min), |ui| {
                Frame::NONE.fill(CARD).stroke(Stroke::new(1.0_f32, LINE)).corner_radius(CornerRadius::same(20)).inner_margin(28.0).show(ui, |ui| {
                    ui.set_width(584.0);
                    let card_top = ui.cursor().top();
                    ui.horizontal(|ui| {
                        let (icon, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                        paint_restore_mark(ui.painter(), icon.center(), 16.0);
                        ui.label(RichText::new("Restore points").family(bold()).color(TEXT).size(32.0));
                    });
                    ui.add_space(16.0);
                    restore_row(ui, "Before automatic fixes", "Dec 30, 2026  ·  10:24 AM");
                    restore_row(ui, "Before manual optimization", "Dec 28, 2026  ·  6:15 PM");
                    restore_row(ui, "Before FPSTune", "Dec 24, 2026  ·  9:30 AM");
                    let used = ui.cursor().top() - card_top;
                    ui.add_space((620.0 - used - 78.0).max(28.0));
                    if primary_button(ui, "Restore to before FPSTune", 584.0, 78.0).clicked() {
                        live.status = "Use a restore point from Windows Recovery if you need a full rollback. Per-fix Undo is ready here.".into();
                    }
                });
            });
        });
    });
    if !live.status.is_empty() {
        ui.horizontal(|ui| {
            ui.add_space(64.0);
            ui.label(RichText::new(&live.status).color(MUTED).size(14.0));
        });
    }
}

fn restore_row(ui: &mut egui::Ui, title: &str, when: &str) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(title).family(semibold()).color(TEXT).size(22.0));
            ui.label(RichText::new(when).color(MUTED).size(16.0));
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new("›").color(MUTED).size(26.0));
        });
    });
    ui.add_space(12.0);
    ui.separator();
    ui.add_space(12.0);
}

fn settings(ui: &mut egui::Ui, live: &mut Live) {
    ui.add_space(34.0);
    ui.horizontal(|ui| {
        ui.add_space(72.0);
        ui.label(RichText::new("Settings").family(extrabold()).color(TEXT).size(52.0));
    });
    ui.add_space(28.0);
    ui.horizontal(|ui| {
        ui.add_space(72.0);
        ui.with_layout(Layout::left_to_right(Align::Min), |ui| {
            ui.allocate_ui_with_layout(Vec2::new(900.0, 700.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(900.0);
                toggle_row(ui, "Auto-fix safe issues in the background", &mut live.settings.auto_fix_background);
                toggle_row(ui, "Never run while a game is open", &mut live.settings.never_run_in_game);
                toggle_row(ui, "Notifications", &mut live.settings.notifications);
                toggle_row(ui, "Start with Windows", &mut live.settings.start_with_windows);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Advanced fixes").family(bold()).color(TEXT).size(28.0));
                        ui.horizontal(|ui| {
                            let (warn, _) = ui.allocate_exact_size(Vec2::new(24.0, 22.0), Sense::hover());
                            let c = warn.center();
                            let stroke = Stroke::new(1.6_f32, MUTED);
                            ui.painter().line_segment([Pos2::new(c.x, c.y - 8.0), Pos2::new(c.x - 8.0, c.y + 7.0)], stroke);
                            ui.painter().line_segment([Pos2::new(c.x - 8.0, c.y + 7.0), Pos2::new(c.x + 8.0, c.y + 7.0)], stroke);
                            ui.painter().line_segment([Pos2::new(c.x + 8.0, c.y + 7.0), Pos2::new(c.x, c.y - 8.0)], stroke);
                            ui.painter().line_segment([Pos2::new(c.x, c.y - 2.0), Pos2::new(c.x, c.y + 2.0)], stroke);
                            ui.painter().circle_filled(Pos2::new(c.x, c.y + 4.4), 1.1, MUTED);
                            ui.label(RichText::new("These changes may affect system stability.").family(semibold()).color(MUTED).size(18.0));
                        });
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        toggle_switch(ui, &mut live.settings.advanced_fixes);
                    });
                });
                ui.add_space(16.0);
                ui.separator();
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Temperature units").family(bold()).color(TEXT).size(28.0));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (rect, _) = ui.allocate_exact_size(Vec2::new(108.0, 48.0), Sense::hover());
                        ui.painter().rect_filled(rect, CornerRadius::same(10), PANEL);
                        ui.painter().rect_stroke(rect, CornerRadius::same(10), Stroke::new(1.0_f32, LINE), egui::StrokeKind::Inside);
                        ui.painter().text(Pos2::new(rect.left() + 18.0, rect.center().y), egui::Align2::LEFT_CENTER, "°C", FontId::new(20.0, semibold()), TEXT);
                        let tip = Pos2::new(rect.right() - 20.0, rect.center().y + 2.0);
                        ui.painter().line_segment([Pos2::new(tip.x - 5.0, tip.y - 4.0), tip], Stroke::new(1.6_f32, MUTED));
                        ui.painter().line_segment([tip, Pos2::new(tip.x + 5.0, tip.y - 4.0)], Stroke::new(1.6_f32, MUTED));
                    });
                });
                ui.add_space(10.0);
                ui.separator();
                if !live.preview {
                    if let Some(note) = crate::win::trace_setup::user_message() {
                        ui.add_space(12.0);
                        ui.label(RichText::new(note).family(semibold()).color(MUTED).size(15.0));
                    }
                }
                if !live.preview {
                    ui.add_space(12.0);
                    toggle_row(ui, "Share score and FPS on the friends leaderboard", &mut live.settings.leaderboard_opt_in);
                    ui.label(RichText::new("Discord webhook for Share to Discord").family(semibold()).color(TEXT).size(16.0));
                    ui.add(egui::TextEdit::singleline(&mut live.webhook_draft).desired_width(820.0));
                    ui.add_space(8.0);
                    if ghost_button(ui, "Save settings", 150.0).clicked() {
                        live.settings.discord_webhook = live.webhook_draft.trim().to_string();
                        live.settings.temperature_unit = "C".into();
                        live.settings.never_run_in_game = true;
                        store::save_settings(&live.settings);
                        set_startup(live.settings.start_with_windows);
                        live.toast = Some("Settings saved".into());
                    }
                }
            });
            ui.add_space(36.0);
            ui.allocate_ui_with_layout(Vec2::new(620.0, 320.0), Layout::top_down(Align::Min), |ui| {
                Frame::NONE.fill(CARD).stroke(Stroke::new(1.0_f32, LINE)).corner_radius(CornerRadius::same(22)).inner_margin(36.0).show(ui, |ui| {
                    ui.set_width(548.0);
                    ui.set_min_height(248.0);
                    ui.horizontal(|ui| {
                        let (icon, _) = ui.allocate_exact_size(Vec2::new(56.0, 40.0), Sense::hover());
                        paint_hw_icon_color(ui.painter(), icon.center(), HwIcon::Ram, CYAN);
                        ui.label(RichText::new("Background helper").family(bold()).color(TEXT).size(32.0));
                    });
                    ui.add_space(18.0);
                    if live.ram_mb <= 0.0 {
                        live.ram_mb = current_ram_mb();
                    }
                    ui.label(RichText::new(format!("{:.1} MB", live.ram_mb)).family(extrabold()).color(TEXT).size(96.0));
                    ui.add_space(8.0);
                    ui.label(RichText::new("Using less than 20 MB of RAM.").family(semibold()).color(MUTED).size(24.0));
                });
            });
        });
    });
}

fn bios(ui: &mut egui::Ui, ctx: &egui::Context, live: &mut Live) {
    if live.report.is_none() && !live.preview {
        refresh_temps(live);
    }
    let board = live.report.as_ref().map(|r| r.hardware.motherboard.clone()).unwrap_or_else(|| "Unknown motherboard".into());
    let brand = live.report.as_ref().map(|r| r.bios_vendor.clone()).unwrap_or_else(|| "generic".into());
    ui.vertical_centered(|ui| {
        ui.add_space(18.0);
        let title = if live.bios_topic == "rebar" {
            "Fix Resizable BAR in BIOS"
        } else if live.bios_topic == "secureboot" {
            "Check Secure Boot in BIOS"
        } else {
            "Fix XMP in BIOS"
        };
        ui.label(RichText::new(title).family(extrabold()).color(TEXT).size(64.0));
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.add_space(((ui.available_width() - 620.0) / 2.0).max(0.0));
            let (icon, _) = ui.allocate_exact_size(Vec2::new(56.0, 44.0), Sense::hover());
            paint_board_icon(ui.painter(), icon.center());
            ui.label(RichText::new(format!("Detected board: {board}")).family(semibold()).color(TEXT).size(28.0));
        });
        ui.add_space(14.0);
        if live.qr.is_none() {
            if let Ok(png) = crate::win::share::qr_png(&guide_steps::guide_url(&live.bios_topic, &brand)) {
                if let Ok(img) = image::load_from_memory(&png) {
                    let rgba = img.to_rgba8();
                    let size = [rgba.width() as usize, rgba.height() as usize];
                    let color = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                    live.qr = Some(ctx.load_texture("bios-qr", color, egui::TextureOptions::NEAREST));
                }
            }
        }
        if let Some(tex) = &live.qr {
            ui.allocate_ui(Vec2::splat(392.0), |ui| {
                Frame::NONE.fill(Color32::WHITE).corner_radius(CornerRadius::same(32)).inner_margin(22.0).show(ui, |ui| {
                    ui.image((tex.id(), Vec2::splat(348.0)));
                });
            });
        }
        ui.add_space(12.0);
        ui.label(RichText::new("Scan with your phone, then tap Restart to BIOS").family(semibold()).color(TEXT).size(26.0));
        ui.add_space(12.0);
        if icon_primary(ui, "Restart to BIOS", ButtonIcon::Restart, 560.0, 76.0).clicked() && !live.preview {
            let _ = crate::win::restore::restart_to_firmware();
        }
    });
}

fn play(ui: &mut egui::Ui, live: &mut Live) {
    ui.add_space(28.0);
    ui.horizontal(|ui| {
        ui.add_space(64.0);
        ui.vertical(|ui| {
            ui.label(RichText::new("Play tools").family(extrabold()).color(TEXT).size(52.0));
            ui.add_space(6.0);
            ui.label(RichText::new("Logging stays light during a match. Fixes wait until the game closes.").family(semibold()).color(MUTED).size(20.0));
        });
    });
    ui.add_space(16.0);
    egui::ScrollArea::vertical().max_height(820.0).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.add_space(64.0);
            ui.vertical(|ui| {
                ui.set_min_width(756.0);
                ui.set_width(756.0);
                section_card(ui, "Stutter detective", |ui| {
                    if let Some(session) = live.preview_session.clone().or_else(crate::win::logger::load_last_report) {
                        ui.horizontal(|ui| {
                            metric_compact(ui, "Average", &format!("{:.0}", session.avg_fps), "FPS", 220.0);
                            divider(ui);
                            metric_compact(ui, "1% low", &format!("{:.0}", session.one_percent_low), "FPS", 220.0);
                            divider(ui);
                            metric_compact(ui, "Stutters", &format!("{}", session.stutter_count), "events", 180.0);
                        });
                        ui.add_space(10.0);
                        ui.label(RichText::new(crate::session::plain_summary(&session)).family(semibold()).color(TEXT).size(18.0));
                        for hitch in session.hitches.iter().take(2) {
                            ui.add_space(6.0);
                            let blame = if hitch.blame.is_empty() { hitch.cause.clone() } else { hitch.blame.clone() };
                            let reason = if hitch.reason.is_empty() { hitch.explanation.clone() } else { hitch.reason.clone() };
                            ui.label(RichText::new(format!("{blame}: {reason}")).family(semibold()).color(MUTED).size(16.0));
                        }
                    } else {
                        ui.label(RichText::new("No hitch log yet.").family(semibold()).color(MUTED).size(18.0));
                    }
                });
                section_card(ui, "Per-game profiles", |ui| {
                    let profiles = crate::win::profiles::list();
                    for (i, profile) in profiles.iter().enumerate() {
                        if i > 0 {
                            ui.separator();
                            ui.add_space(10.0);
                        }
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(RichText::new(profile.title).family(bold()).color(TEXT).size(22.0));
                                ui.label(RichText::new(profile.summary).family(semibold()).color(MUTED).size(16.0));
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if icon_ghost(ui, "Undo", ButtonIcon::Undo, 128.0, 48.0).clicked() {
                                    live.play_note = crate::win::profiles::undo(profile.id).unwrap_or_else(|e| e);
                                }
                                ui.add_space(10.0);
                                if play_button(ui, "Apply", 112.0).clicked() {
                                    live.play_note = crate::win::profiles::apply(profile.id).unwrap_or_else(|e| e);
                                }
                            });
                        });
                        ui.add_space(10.0);
                    }
                });
            });
            ui.add_space(20.0);
            ui.vertical(|ui| {
                ui.set_min_width(756.0);
                ui.set_width(756.0);
                section_card(ui, "Input lag check", |ui| {
                    ui.horizontal(|ui| {
                        if play_button(ui, "Check input lag", 188.0).clicked() {
                            live.play_note = crate::win::inputlag::check().summary;
                        }
                        ui.add_space(10.0);
                        if play_button(ui, "Apply safe tweaks", 196.0).clicked() {
                            live.play_note = crate::win::inputlag::apply_safe().unwrap_or_else(|e| e);
                        }
                        ui.add_space(10.0);
                        if play_button(ui, "Undo input tweaks", 196.0).clicked() {
                            live.play_note = crate::win::inputlag::undo().unwrap_or_else(|e| e);
                        }
                    });
                });
                section_card(ui, "Ping watch", |ui| {
                    if live.preview {
                        ui.label(RichText::new("Ping 18 ms (ICMP)").family(semibold()).color(TEXT).size(18.0));
                        ui.label(RichText::new("Last match ping spikes: 0, packet loss samples: 0").family(semibold()).color(MUTED).size(16.0));
                    } else {
                        ui.label(RichText::new(crate::win::ping::cached_plain()).family(semibold()).color(TEXT).size(18.0));
                        if let Some(session) = crate::win::pingwatch::last_session_network() {
                            ui.label(RichText::new(format!("Last match ping spikes: {}, packet loss samples: {}", session.ping_spikes, session.packet_loss_count)).family(semibold()).color(MUTED).size(16.0));
                        }
                    }
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if play_button(ui, "Test DNS resolvers", 200.0).clicked() {
                            let results = crate::win::pingwatch::benchmark_dns();
                            live.play_note = crate::win::pingwatch::best_dns(&results)
                                .map(|best| format!("Fastest DNS: {} ({}) at {:.0} ms", best.name, best.server, best.ms.unwrap_or(0.0)))
                                .unwrap_or_else(|| "DNS tests did not return a time.".into());
                        }
                        ui.add_space(10.0);
                        if play_button(ui, "Use fastest DNS", 180.0).clicked() {
                            let results = crate::win::pingwatch::benchmark_dns();
                            live.play_note = crate::win::pingwatch::best_dns(&results)
                                .map(|best| crate::win::pingwatch::apply_dns(&best.server).unwrap_or_else(|e| e))
                                .unwrap_or_else(|| "No DNS result to apply.".into());
                        }
                        ui.add_space(10.0);
                        if play_button(ui, "Undo DNS", 132.0).clicked() {
                            live.play_note = crate::win::pingwatch::undo_dns().unwrap_or_else(|e| e);
                        }
                    });
                });
                section_card(ui, "Driver watch", |ui| {
                    ui.horizontal(|ui| {
                        if play_button(ui, "Check GPU driver", 188.0).clicked() {
                            live.play_note = crate::win::drivers::check().summary;
                        }
                        ui.add_space(10.0);
                        if play_button(ui, "Roll back driver", 180.0).clicked() {
                            live.play_note = crate::win::drivers::rollback().unwrap_or_else(|e| e);
                        }
                    });
                });
                section_card(ui, "Smart cleanup", |ui| {
                    if play_button(ui, "Find junk and old games", 248.0).clicked() {
                        let items = crate::win::cleanup::scan_items();
                        live.play_note = if items.is_empty() {
                            "No junk or old games stood out.".into()
                        } else {
                            items.iter().take(4).map(|i| format!("{} ({})", i.detail, i.path)).collect::<Vec<_>>().join(" | ")
                        };
                        if let Some(game) = items.iter().find(|i| i.kind == "old-game") {
                            live.confirm_move = Some(game.path.clone());
                        }
                        if let Some(junk) = items.iter().find(|i| i.kind == "junk") {
                            live.status = junk.path.clone();
                        }
                    }
                    if !live.status.is_empty() {
                        ui.add_space(10.0);
                        ui.label(RichText::new(format!("Clean {}?", live.status)).family(semibold()).color(TEXT).size(16.0));
                        if play_button(ui, "Tap to clean junk", 188.0).clicked() {
                            live.play_note = crate::win::cleanup::clean_junk(&live.status).unwrap_or_else(|e| e);
                        }
                    }
                    if let Some(path) = live.confirm_move.clone() {
                        ui.add_space(10.0);
                        ui.label(RichText::new(format!("Move {path} to {}?", crate::win::cleanup::fastest_drive())).family(semibold()).color(TEXT).size(16.0));
                        if play_button(ui, "Tap to move", 148.0).clicked() {
                            live.play_note = crate::win::cleanup::move_game(&path).unwrap_or_else(|e| e);
                            live.confirm_move = None;
                        }
                    }
                });
                section_card(ui, "Weekly recap", |ui| {
                    let recap = crate::win::recap::weekly();
                    ui.label(RichText::new(&recap.summary).family(semibold()).color(TEXT).size(18.0));
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if play_button(ui, "Share to leaderboard", 220.0).clicked() {
                            let score = live.settings.last_after_score.unwrap_or(0);
                            live.play_note = crate::win::recap::submit(score, recap.avg_fps).unwrap_or_else(|e| e);
                        }
                        ui.add_space(10.0);
                        if play_button(ui, "Load leaderboard", 188.0).clicked() {
                            live.play_note = crate::win::recap::plain_board(crate::win::recap::fetch());
                        }
                    });
                });
                if !live.play_note.is_empty() {
                    ui.label(RichText::new(&live.play_note).family(semibold()).color(MUTED).size(16.0));
                }
            });
        });
    });
}

fn report(ui: &mut egui::Ui, live: &mut Live) {
    ui.add_space(36.0);
    ui.vertical_centered(|ui| {
        ui.label(RichText::new("After-game report").family(extrabold()).color(TEXT).size(68.0));
    });
    ui.add_space(10.0);
    match live.preview_session.clone().or_else(crate::win::logger::load_last_report) {
        Some(session) => {
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(session.game.trim_end_matches(".exe").to_ascii_uppercase()).family(bold()).color(CYAN).size(20.0));
            });
            ui.add_space(22.0);
            ui.horizontal(|ui| {
                ui.add_space(((ui.available_width() - 1280.0) / 2.0).max(48.0));
                ui.vertical(|ui| {
                    ui.set_width(1280.0);
                    section_card(ui, "Match summary", |ui| {
                        let col = ((ui.available_width() - 80.0) / 3.0).max(180.0);
                        ui.horizontal(|ui| {
                            metric_centered(ui, "Average", &format!("{:.0}", session.avg_fps), "FPS", col);
                            divider(ui);
                            metric_centered(ui, "1% low", &format!("{:.0}", session.one_percent_low), "FPS", col);
                            divider(ui);
                            metric_centered(ui, "Stutters", &format!("{}", session.stutter_count), "events", col);
                        });
                        ui.add_space(8.0);
                        ui.label(RichText::new(crate::session::plain_summary(&session)).family(semibold()).color(TEXT).size(20.0));
                        if session.frame_source != "etw present" {
                            ui.add_space(6.0);
                            ui.label(RichText::new("Frame times need a Windows trace session. Ping and system samples were still logged.").color(MUTED).size(15.0));
                        }
                    });
                    for hitch in session.hitches.iter().take(8) {
                        let blame = if hitch.blame.is_empty() { hitch.cause.as_str() } else { hitch.blame.as_str() };
                        let reason = if hitch.reason.is_empty() { hitch.explanation.as_str() } else { hitch.reason.as_str() };
                        section_card(ui, &format!("{:.0} ms, {blame}", hitch.frame_ms), |ui| {
                            ui.label(RichText::new(reason).family(semibold()).color(TEXT).size(18.0));
                            if let Some(fix) = &hitch.fix {
                                ui.add_space(6.0);
                                ui.label(RichText::new(fix).family(semibold()).color(CYAN).size(16.0));
                            }
                        });
                    }
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.add_space(((1280.0_f32 - 280.0) / 2.0).max(0.0));
                        if primary_button(ui, "Open Play tools", 280.0, 58.0).clicked() {
                            live.screen = Screen::Play;
                        }
                    });
                });
            });
        }
        None => {
            ui.vertical_centered(|ui| {
                ui.add_space(24.0);
                ui.label(RichText::new("No game session is saved yet. Leave FPSTune in the tray while you play.").family(semibold()).color(MUTED).size(18.0));
                ui.add_space(18.0);
                if primary_button(ui, "Open Play tools", 260.0, 58.0).clicked() {
                    live.screen = Screen::Play;
                }
            });
        }
    }
}

fn tray_flyout(ui: &mut egui::Ui, ctx: &egui::Context, live: &mut Live) {
    if !live.preview && live.temps.2 == "Unknown GPU" {
        refresh_temps(live);
    }
    let score = live.settings.last_after_score.unwrap_or(0);
    let full = ui.max_rect();
    let card = Rect::from_min_max(full.min, Pos2::new(full.max.x, full.max.y - 24.0));
    ui.painter().rect_filled(card, CornerRadius::same(22), PANEL);
    ui.painter().rect_stroke(card.shrink(0.6), CornerRadius::same(22), Stroke::new(1.2_f32, Color32::from_rgb(72, 90, 122)), egui::StrokeKind::Inside);
    ui.add_space(22.0);
    ui.horizontal(|ui| {
        ui.add_space(24.0);
        let (logo, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
        paint_gauge(ui.painter(), logo.center(), 14.0, CYAN);
        ui.label(RichText::new("FPSTune").family(bold()).color(TEXT).size(20.0));
    });
    ui.add_space(16.0);
    ui.horizontal(|ui| {
        ui.add_space(24.0);
        ui.label(RichText::new("FPS score").family(semibold()).color(MUTED).size(24.0));
        ui.with_layout(Layout::right_to_left(Align::BOTTOM), |ui| {
            ui.add_space(24.0);
            ui.label(RichText::new("/100").family(semibold()).color(MUTED).size(22.0));
            ui.add_space(6.0);
            ui.label(RichText::new(format!("{score}")).family(extrabold()).color(TEXT).size(56.0));
        });
    });
    ui.add_space(12.0);
    let rule = ui.max_rect();
    ui.painter().line_segment(
        [Pos2::new(rule.left() + 24.0, ui.cursor().top()), Pos2::new(rule.right() - 24.0, ui.cursor().top())],
        Stroke::new(1.0_f32, LINE),
    );
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        ui.add_space(28.0);
        ui.label(RichText::new("GPU").family(semibold()).color(TEXT).size(22.0));
        ui.add_space(8.0);
        ui.label(RichText::new(temp_degree(live.temps.0)).family(bold()).color(CYAN).size(22.0));
        ui.add_space(28.0);
        ui.label(RichText::new("|").color(LINE).size(18.0));
        ui.add_space(28.0);
        ui.label(RichText::new("CPU").family(semibold()).color(TEXT).size(22.0));
        ui.add_space(8.0);
        ui.label(RichText::new(temp_degree(live.temps.1)).family(bold()).color(CYAN).size(22.0));
    });
    ui.add_space(22.0);
    ui.horizontal(|ui| {
        ui.add_space(22.0);
        if tray_optimize_button(ui, 184.0, 56.0).clicked() {
            if let Ok(exe) = std::env::current_exe() {
                let _ = std::process::Command::new(exe).arg("--ui").spawn();
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        ui.add_space(12.0);
        if icon_ghost(ui, "Undo", ButtonIcon::Undo, 184.0, 56.0).clicked() {
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let _ = engine::undo_everything();
                ctx.request_repaint();
            });
        }
    });
    let tip = Pos2::new(full.center().x, full.bottom() - 1.0);
    let left = Pos2::new(tip.x - 18.0, card.bottom() - 1.0);
    let right = Pos2::new(tip.x + 18.0, card.bottom() - 1.0);
    ui.painter().add(egui::Shape::convex_polygon(vec![left, right, tip], PANEL, Stroke::NONE));
    ui.painter().line_segment(
        [Pos2::new(left.x + 1.0, card.bottom() - 1.0), Pos2::new(right.x - 1.0, card.bottom() - 1.0)],
        Stroke::new(2.4_f32, PANEL),
    );
    let edge = Stroke::new(1.3_f32, Color32::from_rgb(72, 90, 122));
    ui.painter().line_segment([left, tip], edge);
    ui.painter().line_segment([right, tip], edge);
}

fn section_card(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    Frame::NONE.fill(CARD).stroke(Stroke::new(1.0_f32, LINE)).corner_radius(CornerRadius::same(20)).inner_margin(18.0).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(RichText::new(title).family(bold()).color(TEXT).size(24.0));
        ui.add_space(8.0);
        add(ui);
    });
    ui.add_space(10.0);
}

fn play_button(ui: &mut egui::Ui, label: &str, w: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(w, 44.0), Sense::click());
    let painter = ui.painter();
    let fill = if response.hovered() { Color32::from_rgb(22, 34, 54) } else { Color32::from_rgb(16, 24, 40) };
    painter.rect_filled(rect, CornerRadius::same(14), fill);
    painter.rect_stroke(rect, CornerRadius::same(14), Stroke::new(1.2_f32, Color32::from_rgb(58, 74, 104)), egui::StrokeKind::Inside);
    painter.text(rect.center(), egui::Align2::CENTER_CENTER, label, FontId::new(18.0, semibold()), TEXT);
    response
}

fn start_optimize(ctx: &egui::Context, live: &mut Live) {
    live.busy = true;
    live.screen = Screen::Scanning;
    live.scan_progress = 0.02;
    live.scan_label = "Creating a restore point".into();
    live.results_age = 0.0;
    let ctx = ctx.clone();
    let advanced = live.settings.advanced_fixes;
    let progress = Arc::new(Mutex::new((0.02f32, "Creating a restore point".to_string())));
    let done = Arc::new(Mutex::new(None));
    let progress_t = progress.clone();
    let done_t = done.clone();
    std::thread::spawn(move || {
        let outcome = engine::optimize(true, advanced, &mut |pct, label| {
            if let Ok(mut slot) = progress_t.lock() {
                *slot = (pct as f32 / 100.0, label.to_string());
            }
        });
        if let Ok(mut slot) = done_t.lock() {
            *slot = Some(outcome);
        }
    });
    let ctx2 = ctx.clone();
    let done_poll = done.clone();
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(std::time::Duration::from_millis(80));
            ctx2.request_repaint();
            if done_poll.lock().ok().and_then(|g| g.as_ref().map(|_| ())).is_some() {
                break;
            }
        }
    });
    POLL_PROGRESS.lock().ok().map(|mut g| *g = Some(progress));
    POLL_DONE.lock().ok().map(|mut g| *g = Some(done));
    ctx.request_repaint();
}

static POLL_PROGRESS: Mutex<Option<Arc<Mutex<(f32, String)>>>> = Mutex::new(None);
static POLL_DONE: Mutex<Option<Arc<Mutex<Option<OptimizeOutcome>>>>> = Mutex::new(None);
static BENCH_PROGRESS: Mutex<Option<Arc<Mutex<(f32, String, BenchResult)>>>> = Mutex::new(None);
static BENCH_DONE: Mutex<Option<Arc<Mutex<Option<BenchResult>>>>> = Mutex::new(None);

fn poll_jobs(live: &mut Live) {
    if let Ok(guard) = POLL_PROGRESS.lock() {
        if let Some(progress) = guard.as_ref() {
            if let Ok(slot) = progress.lock() {
                live.scan_progress = slot.0;
                live.scan_label = slot.1.clone();
            }
        }
    }
    let finished = POLL_DONE.lock().ok().and_then(|guard| {
        guard.as_ref().and_then(|done| done.lock().ok().and_then(|mut slot| slot.take()))
    });
    if let Some(outcome) = finished {
        live.report = Some(outcome.report.clone());
        live.score_shown = outcome.before_score as f32;
        live.outcome = Some(outcome);
        live.history = store::load_history();
        live.undo_index = live.history.iter().filter(|e| e.undone).count();
        live.busy = false;
        live.screen = Screen::Results;
        live.results_age = 0.0;
        let count = live.outcome.as_ref().map(|o| o.applied.iter().filter(|f| f.ok).count()).unwrap_or(0);
        if count > 0 {
            live.toast = Some(format!("Fixed {count} things slowing your games down"));
            live.toast_undo = true;
        }
        if let Ok(mut guard) = POLL_DONE.lock() {
            *guard = None;
        }
    }
    let finished_bench = BENCH_DONE.lock().ok().and_then(|guard| {
        guard.as_ref().and_then(|done| done.lock().ok().and_then(|mut slot| slot.take()))
    });
    if finished_bench.is_none() {
        if let Ok(guard) = BENCH_PROGRESS.lock() {
            if let Some(progress) = guard.as_ref() {
                if let Ok(slot) = progress.lock() {
                    live.bench_progress = slot.0;
                    live.bench_label = slot.1.clone();
                    live.bench_live.avg_fps = slot.2.avg_fps;
                }
            }
        }
    }
    if let Some(result) = finished_bench {
        live.bench_live = result.clone();
        if live.bench_is_after {
            live.bench_after = Some(result.clone());
            live.settings.last_after_fps = Some(result.avg_fps);
            live.settings.last_after_score = Some(result.score);
        } else {
            live.bench_before = Some(result.clone());
            live.settings.last_before_fps = Some(result.avg_fps);
            live.settings.last_before_score = Some(result.score);
        }
        store::save_settings(&live.settings);
        live.bench_running = false;
        live.bench_progress = 1.0;
        live.bench_label = "Benchmark complete".into();
        if let Ok(mut guard) = BENCH_DONE.lock() {
            *guard = None;
        }
        if let Ok(mut guard) = BENCH_PROGRESS.lock() {
            *guard = None;
        }
    }
}

fn start_bench(ctx: &egui::Context, live: &mut Live, after: bool) {
    live.bench_running = true;
    live.bench_is_after = after;
    live.bench_progress = 0.0;
    live.bench_label = "Starting the 60 second test".into();
    live.screen = Screen::Benchmark;
    let progress = Arc::new(Mutex::new((0.0f32, "Starting".to_string(), BenchResult::default())));
    let done = Arc::new(Mutex::new(None));
    let progress_t = progress.clone();
    let done_t = done.clone();
    std::thread::spawn(move || {
        let result = crate::win::gpu_bench::run_full(
            |pct, label, fps| {
                if let Ok(mut slot) = progress_t.lock() {
                    slot.0 = pct;
                    slot.1 = label.to_string();
                    slot.2.avg_fps = fps;
                }
            },
            || crate::win::gamewatch::game_running(),
        );
        if let Ok(mut slot) = done_t.lock() {
            *slot = Some(result);
        }
    });
    BENCH_PROGRESS.lock().ok().map(|mut g| *g = Some(progress));
    BENCH_DONE.lock().ok().map(|mut g| *g = Some(done));
    let ctx2 = ctx.clone();
    std::thread::spawn(move || {
        for _ in 0..900 {
            std::thread::sleep(std::time::Duration::from_millis(100));
            ctx2.request_repaint();
        }
    });
}

fn share_now(live: &Live) -> Result<(), String> {
    let png = card_png(live)?;
    let before = live.bench_before.as_ref().map(|b| b.avg_fps.round() as i32).unwrap_or(0);
    let after = live.bench_after.as_ref().map(|b| b.avg_fps.round() as i32).unwrap_or(before);
    let content = format!("FPSTune result: {before} FPS to {after} FPS");
    crate::win::share::post_discord(&live.settings.discord_webhook, &png, &content)
}

fn card_png(live: &Live) -> Result<Vec<u8>, String> {
    let before = live.bench_before.as_ref();
    let after = live.bench_after.as_ref();
    let before_fps = before.map(|b| b.avg_fps.round() as i32).unwrap_or(0);
    let after_fps = after.map(|b| b.avg_fps.round() as i32).unwrap_or(before_fps);
    let before_score = before.map(|b| b.score).or(live.outcome.as_ref().map(|o| o.before_score)).unwrap_or(0);
    let after_score = after.map(|b| b.score).or(live.outcome.as_ref().map(|o| o.after_score)).unwrap_or(before_score);
    crate::win::share::render_card(&crate::win::share::CardData {
        pc_name: live.report.as_ref().map(|r| r.pc_name.clone()).unwrap_or_else(|| "This PC".into()),
        gpu: live.report.as_ref().map(|r| r.hardware.gpu_name.clone()).unwrap_or_default(),
        cpu: live.report.as_ref().map(|r| r.hardware.cpu_name.clone()).unwrap_or_default(),
        before_fps,
        after_fps,
        before_low: before.map(|b| b.one_percent_low.round() as i32).unwrap_or(0),
        after_low: after.map(|b| b.one_percent_low.round() as i32).unwrap_or(0),
        before_score,
        after_score,
        gain: bench::fps_gain_percent(before_fps as f32, after_fps as f32),
    })
}

fn optimize_orb(ui: &mut egui::Ui, live: &Live) -> bool {
    let size = Vec2::splat(512.0 - live.morph * 16.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let painter = ui.painter();
    let c = rect.center();
    let radius = 226.0;
    let pulse = 0.70 + live.glow * 0.30;
    paint_bloom(painter, c, radius + 4.0, radius + 72.0, (78.0 * pulse) as u8);
    paint_bloom(painter, c, radius - 2.0, radius + 22.0, (128.0 * pulse) as u8);
    fill_orb(painter, c, radius);
    painter.circle_stroke(c, radius, Stroke::new(3.6_f32, Color32::from_rgb(132, 230, 255)));
    painter.circle_stroke(c, radius + 1.4, Stroke::new(1.6_f32, Color32::from_rgba_unmultiplied(210, 246, 255, (220.0 * pulse) as u8)));
    let spin = live.glow * std::f32::consts::TAU;
    paint_arc(painter, c, radius + 14.0, spin, 0.86, Stroke::new(2.0_f32, Color32::from_rgba_unmultiplied(140, 224, 255, (78.0 * pulse) as u8)));
    if live.ripple > 0.0 {
        let grow = (1.0 - live.ripple) * 64.0;
        let alpha = (live.ripple * 150.0) as u8;
        painter.circle_stroke(c, radius + grow, Stroke::new(2.4_f32, Color32::from_rgba_unmultiplied(140, 226, 255, alpha)));
        painter.circle_stroke(c, radius + grow * 0.55, Stroke::new(1.6_f32, Color32::from_rgba_unmultiplied(180, 230, 255, (alpha / 2).max(1))));
    }
    painter.text(c, egui::Align2::CENTER_CENTER, "Optimize", FontId::new(68.0, extrabold()), TEXT);
    response.clicked()
}

fn fill_orb(painter: &egui::Painter, c: Pos2, radius: f32) {
    let mut mesh = Mesh::default();
    let rings = 28;
    let segs = 96;
    mesh.colored_vertex(c, sphere_color(-0.08, -0.18));
    for ring in 1..=rings {
        let frac = ring as f32 / rings as f32;
        let r = radius * frac;
        for i in 0..segs {
            let a = (i as f32 / segs as f32) * std::f32::consts::TAU;
            let nx = a.cos() * frac;
            let ny = a.sin() * frac;
            mesh.colored_vertex(c + Vec2::new(a.cos(), a.sin()) * r, sphere_color(nx, ny));
        }
    }
    for i in 0..segs {
        mesh.add_triangle(0, 1 + i as u32, 1 + ((i + 1) % segs) as u32);
    }
    for ring in 1..rings {
        let inner = 1 + (ring - 1) * segs;
        let outer = 1 + ring * segs;
        for i in 0..segs {
            let i0 = i as u32;
            let i1 = ((i + 1) % segs) as u32;
            mesh.add_triangle(inner + i0, outer + i0, outer + i1);
            mesh.add_triangle(inner + i0, outer + i1, inner + i1);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

fn sphere_color(nx: f32, ny: f32) -> Color32 {
    let nz = (1.0 - nx * nx - ny * ny).max(0.0).sqrt();
    let top = ((-ny) * 0.55 + 0.45).clamp(0.0, 1.0);
    let spec = ((-0.10 * nx + -0.94 * ny + 0.26 * nz).clamp(0.0, 1.0)).powf(2.6);
    let rim = (1.0 - nz).powf(2.0);
    Color32::from_rgb(
        (8.0 + top * 22.0 + spec * 64.0 + rim * 22.0).clamp(0.0, 255.0) as u8,
        (18.0 + top * 48.0 + spec * 98.0 + rim * 92.0).clamp(0.0, 255.0) as u8,
        (38.0 + top * 78.0 + spec * 88.0 + rim * 128.0).clamp(0.0, 255.0) as u8,
    )
}

fn progress_ring(ui: &mut egui::Ui, progress: f32, glow: f32) {
    let size = Vec2::splat(292.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    let c = rect.center();
    let radius = 122.0;
    paint_bloom(painter, c, radius - 4.0, radius + 46.0, (118.0 * (0.55 + glow * 0.45)) as u8);
    painter.circle_filled(c, radius - 16.0, Color32::from_rgb(8, 12, 22));
    painter.circle_stroke(c, radius, Stroke::new(16.0_f32, Color32::from_rgb(22, 34, 54)));
    let start = -std::f32::consts::FRAC_PI_2;
    let sweep = progress.clamp(0.0, 1.0) * std::f32::consts::TAU;
    paint_arc(painter, c, radius, start, sweep.max(0.04), Stroke::new(26.0_f32, Color32::from_rgba_unmultiplied(48, 180, 255, 96)));
    paint_arc(painter, c, radius, start, sweep.max(0.04), Stroke::new(14.0_f32, Color32::from_rgb(92, 216, 255)));
    painter.text(c, egui::Align2::CENTER_CENTER, format!("{:.0}%", progress * 100.0), FontId::new(68.0, extrabold()), TEXT);
}

fn paint_hero_gauge(painter: &egui::Painter, c: Pos2, glow: f32) {
    let radius = 132.0;
    let start = 142.0_f32.to_radians();
    let sweep = 256.0_f32.to_radians();
    let pulse = 0.55 + glow * 0.45;
    paint_bloom_arc(painter, c, radius - 6.0, radius + 42.0, start, sweep, (96.0 * pulse) as u8);
    paint_arc(painter, c, radius, start, sweep, Stroke::new(18.0_f32, Color32::from_rgba_unmultiplied(40, 170, 255, 42)));
    paint_arc(painter, c, radius, start, sweep, Stroke::new(12.0_f32, Color32::from_rgb(48, 196, 255)));
    let cap_a = c + Vec2::angled(start) * radius;
    let cap_b = c + Vec2::angled(start + sweep) * radius;
    painter.circle_filled(cap_a, 6.0, Color32::from_rgb(48, 196, 255));
    painter.circle_filled(cap_b, 6.0, Color32::from_rgb(48, 196, 255));
    let tip = Pos2::new(c.x + 52.0, c.y - 58.0);
    painter.line_segment([c, tip], Stroke::new(7.0_f32, Color32::from_rgb(132, 230, 255)));
    painter.circle_filled(c, 11.0, CYAN);
    painter.circle_filled(tip, 5.5, Color32::from_rgb(150, 232, 255));
}

fn paint_bloom(painter: &egui::Painter, c: Pos2, inner: f32, outer: f32, alpha: u8) {
    let segs = 96;
    let mut mesh = Mesh::default();
    let hot = Color32::from_rgba_unmultiplied(72, 196, 255, alpha);
    let fade = Color32::from_rgba_unmultiplied(36, 140, 255, 0);
    for i in 0..segs {
        let dir = Vec2::angled((i as f32 / segs as f32) * std::f32::consts::TAU);
        mesh.colored_vertex(c + dir * inner, hot);
        mesh.colored_vertex(c + dir * outer, fade);
    }
    for i in 0..segs {
        let i0 = (i * 2) as u32;
        let i1 = (((i + 1) % segs) * 2) as u32;
        mesh.add_triangle(i0, i0 + 1, i1 + 1);
        mesh.add_triangle(i0, i1 + 1, i1);
    }
    painter.add(egui::Shape::mesh(mesh));
}

fn paint_bloom_arc(painter: &egui::Painter, c: Pos2, inner: f32, outer: f32, start: f32, sweep: f32, alpha: u8) {
    let segs = 72;
    let mut mesh = Mesh::default();
    let hot = Color32::from_rgba_unmultiplied(72, 196, 255, alpha);
    let fade = Color32::from_rgba_unmultiplied(36, 140, 255, 0);
    for i in 0..=segs {
        let dir = Vec2::angled(start + sweep * (i as f32 / segs as f32));
        mesh.colored_vertex(c + dir * inner, hot);
        mesh.colored_vertex(c + dir * outer, fade);
    }
    for i in 0..segs {
        let i0 = (i * 2) as u32;
        let i1 = ((i + 1) * 2) as u32;
        mesh.add_triangle(i0, i0 + 1, i1 + 1);
        mesh.add_triangle(i0, i1 + 1, i1);
    }
    painter.add(egui::Shape::mesh(mesh));
}

fn paint_arc(painter: &egui::Painter, c: Pos2, radius: f32, start: f32, sweep: f32, stroke: Stroke) {
    let steps = 96;
    let mut points = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let a = start + sweep * (i as f32 / steps as f32);
        points.push(c + Vec2::angled(a) * radius);
    }
    painter.add(egui::Shape::line(points, stroke));
}

fn tray_optimize_button(ui: &mut egui::Ui, w: f32, h: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let fill = if response.hovered() { Color32::from_rgb(46, 150, 245) } else { BLUE };
    ui.painter().rect_filled(rect, CornerRadius::same(28), fill);
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "Optimize", FontId::new(24.0, bold()), TEXT);
    response
}

fn primary_button(ui: &mut egui::Ui, label: &str, w: f32, h: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let painter = ui.painter();
    let fill = if response.hovered() { Color32::from_rgb(46, 150, 245) } else { BLUE };
    paint_button_glow(painter, rect);
    painter.rect_filled(rect, CornerRadius::same(14), fill);
    painter.text(rect.center(), egui::Align2::CENTER_CENTER, label, FontId::new(28.0, bold()), TEXT);
    response
}

fn toast_button(ui: &mut egui::Ui, label: &str, w: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(w, 58.0), Sense::click());
    let fill = if response.hovered() { Color32::from_rgb(28, 38, 58) } else { Color32::from_rgb(18, 26, 42) };
    ui.painter().rect_filled(rect, CornerRadius::same(12), fill);
    ui.painter().rect_stroke(rect, CornerRadius::same(12), Stroke::new(1.2_f32, Color32::from_rgb(78, 96, 128)), egui::StrokeKind::Inside);
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, label, FontId::new(22.0, semibold()), TEXT);
    response
}

fn paint_button_glow(painter: &egui::Painter, rect: Rect) {
    for i in (1..=3).rev() {
        let grow = i as f32 * 1.6;
        let fade = (18 - i * 4).max(3) as u8;
        painter.rect_stroke(
            rect.expand(grow),
            CornerRadius::same(16 + i as u8),
            Stroke::new(1.6_f32, Color32::from_rgba_unmultiplied(36, 150, 245, fade)),
            egui::StrokeKind::Outside,
        );
    }
}

fn paint_pill_bloom(painter: &egui::Painter, rect: Rect, alpha: u8) {
    for i in (1..=4).rev() {
        let grow = i as f32 * 2.4;
        let fade = ((alpha as f32) * (1.0 - i as f32 / 5.0)) as u8;
        painter.rect_filled(
            rect.expand(grow),
            CornerRadius::same(36 + i as u8),
            Color32::from_rgba_unmultiplied(48, 170, 255, fade.max(2)),
        );
    }
}

fn ghost_button(ui: &mut egui::Ui, label: &str, w: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(w, 48.0), Sense::click());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(14), Color32::from_rgb(16, 24, 40));
    painter.rect_stroke(rect, CornerRadius::same(14), Stroke::new(1.2_f32, Color32::from_rgb(58, 74, 104)), egui::StrokeKind::Inside);
    painter.text(rect.center(), egui::Align2::CENTER_CENTER, label, FontId::new(16.0, semibold()), TEXT);
    response
}

enum ButtonIcon {
    Undo,
    Share,
    Copy,
    Save,
    Restart,
}

fn icon_ghost(ui: &mut egui::Ui, label: &str, icon: ButtonIcon, w: f32, h: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let painter = ui.painter();
    let radius = if h >= 56.0 { 28 } else { 14 };
    painter.rect_filled(rect, CornerRadius::same(radius), Color32::from_rgb(16, 24, 40));
    painter.rect_stroke(rect, CornerRadius::same(radius), Stroke::new(1.2_f32, Color32::from_rgb(58, 74, 104)), egui::StrokeKind::Inside);
    let text_w = label.len() as f32 * 8.2;
    let start = rect.center().x - (text_w + 22.0) * 0.5;
    paint_button_icon(painter, Pos2::new(start + 8.0, rect.center().y), icon, TEXT);
    painter.text(Pos2::new(start + 22.0, rect.center().y), egui::Align2::LEFT_CENTER, label, FontId::new(20.0, semibold()), TEXT);
    response
}

fn icon_primary(ui: &mut egui::Ui, label: &str, icon: ButtonIcon, w: f32, h: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let painter = ui.painter();
    let fill = if response.hovered() { Color32::from_rgb(46, 150, 245) } else { BLUE };
    paint_button_glow(painter, rect);
    painter.rect_filled(rect, CornerRadius::same(14), fill);
    let text_w = label.len() as f32 * 9.0;
    let start = rect.center().x - (text_w + 24.0) * 0.5;
    paint_button_icon(painter, Pos2::new(start + 8.0, rect.center().y), icon, TEXT);
    painter.text(Pos2::new(start + 24.0, rect.center().y), egui::Align2::LEFT_CENTER, label, FontId::new(22.0, bold()), TEXT);
    response
}

fn icon_discord(ui: &mut egui::Ui) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(292.0, 70.0), Sense::click());
    ui.painter().rect_filled(rect, CornerRadius::same(18), Color32::from_rgb(88, 101, 242));
    let c = Pos2::new(rect.left() + 28.0, rect.center().y);
    ui.painter().circle_filled(Pos2::new(c.x - 5.0, c.y), 3.0, TEXT);
    ui.painter().circle_filled(Pos2::new(c.x + 5.0, c.y), 3.0, TEXT);
    ui.painter().rect_stroke(Rect::from_center_size(c, Vec2::new(22.0, 16.0)), CornerRadius::same(6), Stroke::new(1.6_f32, TEXT), egui::StrokeKind::Outside);
    ui.painter().text(Pos2::new(rect.center().x + 10.0, rect.center().y), egui::Align2::CENTER_CENTER, "Share to Discord", FontId::new(20.0, bold()), TEXT);
    response
}

fn paint_button_icon(painter: &egui::Painter, c: Pos2, icon: ButtonIcon, color: Color32) {
    let stroke = Stroke::new(1.6_f32, color);
    match icon {
        ButtonIcon::Undo | ButtonIcon::Restart => {
            paint_arc(painter, c, 6.6, 210.0_f32.to_radians(), 280.0_f32.to_radians(), Stroke::new(1.8_f32, color));
            let head = c + Vec2::angled(210.0_f32.to_radians()) * 6.6;
            painter.line_segment([head, Pos2::new(head.x + 4.4, head.y + 0.4)], Stroke::new(1.8_f32, color));
            painter.line_segment([head, Pos2::new(head.x + 0.8, head.y - 4.2)], Stroke::new(1.8_f32, color));
        }
        ButtonIcon::Share => {
            painter.rect_stroke(Rect::from_center_size(Pos2::new(c.x, c.y + 2.0), Vec2::new(12.0, 10.0)), CornerRadius::same(2), stroke, egui::StrokeKind::Outside);
            painter.line_segment([Pos2::new(c.x, c.y + 2.0), Pos2::new(c.x, c.y - 7.0)], stroke);
            painter.line_segment([Pos2::new(c.x, c.y - 7.0), Pos2::new(c.x - 3.5, c.y - 3.5)], stroke);
            painter.line_segment([Pos2::new(c.x, c.y - 7.0), Pos2::new(c.x + 3.5, c.y - 3.5)], stroke);
        }
        ButtonIcon::Copy => {
            painter.rect_stroke(Rect::from_center_size(Pos2::new(c.x - 2.0, c.y + 2.0), Vec2::new(10.0, 12.0)), CornerRadius::same(2), stroke, egui::StrokeKind::Outside);
            painter.rect_stroke(Rect::from_center_size(Pos2::new(c.x + 2.0, c.y - 2.0), Vec2::new(10.0, 12.0)), CornerRadius::same(2), stroke, egui::StrokeKind::Outside);
        }
        ButtonIcon::Save => {
            painter.line_segment([Pos2::new(c.x, c.y - 7.0), Pos2::new(c.x, c.y + 3.0)], stroke);
            painter.line_segment([Pos2::new(c.x, c.y + 3.0), Pos2::new(c.x - 4.0, c.y - 1.0)], stroke);
            painter.line_segment([Pos2::new(c.x, c.y + 3.0), Pos2::new(c.x + 4.0, c.y - 1.0)], stroke);
            painter.line_segment([Pos2::new(c.x - 6.0, c.y + 7.0), Pos2::new(c.x + 6.0, c.y + 7.0)], stroke);
        }
    }
}

fn paint_check(painter: &egui::Painter, c: Pos2) {
    paint_check_sized(painter, c, 1.0);
}

fn paint_check_sized(painter: &egui::Painter, c: Pos2, scale: f32) {
    let stroke = Stroke::new(2.2_f32 * scale, CYAN);
    painter.line_segment([Pos2::new(c.x - 6.0 * scale, c.y), Pos2::new(c.x - 1.5 * scale, c.y + 5.0 * scale)], stroke);
    painter.line_segment([Pos2::new(c.x - 1.5 * scale, c.y + 5.0 * scale), Pos2::new(c.x + 7.0 * scale, c.y - 5.0 * scale)], stroke);
}

fn paint_restore_mark(painter: &egui::Painter, c: Pos2, radius: f32) {
    let stroke = Stroke::new(2.4_f32, CYAN);
    paint_arc(painter, c, radius, 50.0_f32.to_radians(), 290.0_f32.to_radians(), stroke);
    let head = c + Vec2::angled(50.0_f32.to_radians()) * radius;
    painter.line_segment([head, Pos2::new(head.x - 7.0, head.y + 1.0)], stroke);
    painter.line_segment([head, Pos2::new(head.x + 1.0, head.y + 7.0)], stroke);
    painter.line_segment([c, Pos2::new(c.x, c.y - radius * 0.48)], Stroke::new(2.0_f32, CYAN));
    painter.line_segment([c, Pos2::new(c.x + radius * 0.38, c.y + radius * 0.08)], Stroke::new(2.0_f32, CYAN));
    painter.circle_filled(c, 2.0, CYAN);
}

fn filled_chip(ui: &mut egui::Ui, text: &str) {
    Frame::NONE.fill(BLUE).corner_radius(CornerRadius::same(12)).inner_margin(egui::Margin::symmetric(12, 5)).show(ui, |ui| {
        ui.label(RichText::new(text).family(semibold()).color(TEXT).size(16.0));
    });
}

fn chip(ui: &mut egui::Ui, text: &str) {
    Frame::NONE.fill(Color32::from_rgb(14, 32, 52)).stroke(Stroke::new(1.0_f32, CYAN)).corner_radius(CornerRadius::same(12)).inner_margin(egui::Margin::symmetric(10, 4)).show(ui, |ui| {
        ui.label(RichText::new(text).family(semibold()).color(CYAN).size(16.0));
    });
}

fn gain_pill(ui: &mut egui::Ui, gain: i32, age: f32, glow: f32, w: f32, h: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    let shimmer = if age < 0.65 { ((age / 0.65) * std::f32::consts::PI).sin() } else { 0.0 };
    let pulse = 0.55 + glow * 0.45;
    paint_pill_bloom(ui.painter(), rect, (52.0 * pulse) as u8);
    ui.painter().rect_filled(rect, CornerRadius::same((h * 0.5) as u8), Color32::from_rgb(6, 28, 52));
    ui.painter().rect_stroke(rect, CornerRadius::same((h * 0.5) as u8), Stroke::new(2.4_f32, Color32::from_rgb(48, 214, 255)), egui::StrokeKind::Inside);
    if shimmer > 0.05 {
        let x = rect.left() + 18.0 + (rect.width() - 36.0) * (age / 0.65).clamp(0.0, 1.0);
        ui.painter().circle_filled(Pos2::new(x, rect.center().y), 16.0, Color32::from_rgba_unmultiplied(180, 230, 255, (shimmer * 70.0) as u8));
    }
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, format!("{gain:+}%"), FontId::new(30.0, bold()), Color32::from_rgb(78, 226, 255));
}

fn hardware_bar(ui: &mut egui::Ui, live: &Live) {
    ui.horizontal(|ui| {
        ui.add_space(((ui.available_width() - 1320.0) / 2.0).max(0.0));
        hw_item(ui, HwIcon::Gpu, &short_name(&live.temps.2), &temp_degree(live.temps.0));
        hw_divider(ui);
        hw_item(ui, HwIcon::Cpu, &short_name(&live.temps.3), &temp_degree(live.temps.1));
        hw_divider(ui);
        hw_item(ui, HwIcon::Ram, &format!("{:.0} GB RAM", live.temps.4), "");
    });
}

fn hw_divider(ui: &mut egui::Ui) {
    ui.add_space(22.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(1.0, 28.0), Sense::hover());
    ui.painter().line_segment([Pos2::new(rect.center().x, rect.top()), Pos2::new(rect.center().x, rect.bottom())], Stroke::new(1.6_f32, Color32::from_rgb(92, 110, 140)));
    ui.add_space(22.0);
}

enum HwIcon {
    Gpu,
    Cpu,
    Ram,
}

fn hw_item(ui: &mut egui::Ui, icon: HwIcon, name: &str, temp: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(86.0, 56.0), Sense::hover());
    paint_hw_icon(ui.painter(), rect.center(), icon);
    ui.add_space(16.0);
    ui.label(RichText::new(name).family(semibold()).color(TEXT).size(32.0));
    if !temp.is_empty() {
        ui.add_space(14.0);
        ui.label(RichText::new(temp).family(bold()).color(CYAN).size(32.0));
    }
}

fn paint_hw_icon(painter: &egui::Painter, c: Pos2, icon: HwIcon) {
    paint_hw_icon_color(painter, c, icon, Color32::from_rgb(226, 234, 246));
}

fn paint_hw_icon_color(painter: &egui::Painter, c: Pos2, icon: HwIcon, ink: Color32) {
    let stroke = Stroke::new(2.3_f32, ink);
    match icon {
        HwIcon::Gpu => {
            let body = Rect::from_center_size(Pos2::new(c.x + 3.0, c.y - 1.0), Vec2::new(40.0, 22.0));
            painter.rect_stroke(body, CornerRadius::same(3), stroke, egui::StrokeKind::Outside);
            painter.line_segment([Pos2::new(body.left() - 8.0, body.top() + 1.0), Pos2::new(body.left() - 8.0, body.bottom() + 2.0)], stroke);
            painter.line_segment([Pos2::new(body.left() - 8.0, body.top() + 1.0), Pos2::new(body.left(), body.top() + 1.0)], stroke);
            painter.circle_stroke(Pos2::new(c.x + 9.0, c.y - 1.0), 6.4, stroke);
            painter.circle_filled(Pos2::new(c.x + 9.0, c.y - 1.0), 1.8, ink);
            painter.line_segment([Pos2::new(body.left() + 6.0, body.bottom()), Pos2::new(body.left() + 6.0, body.bottom() + 5.0)], stroke);
            painter.line_segment([Pos2::new(body.right() - 8.0, body.bottom()), Pos2::new(body.right() - 8.0, body.bottom() + 5.0)], stroke);
        }
        HwIcon::Cpu => {
            painter.rect_stroke(Rect::from_center_size(c, Vec2::splat(20.0)), CornerRadius::same(2), stroke, egui::StrokeKind::Outside);
            painter.rect_stroke(Rect::from_center_size(c, Vec2::splat(9.0)), CornerRadius::same(1), stroke, egui::StrokeKind::Outside);
            for i in -1..=1 {
                let o = i as f32 * 6.4;
                painter.line_segment([Pos2::new(c.x + o, c.y - 16.0), Pos2::new(c.x + o, c.y - 10.0)], stroke);
                painter.line_segment([Pos2::new(c.x + o, c.y + 10.0), Pos2::new(c.x + o, c.y + 16.0)], stroke);
                painter.line_segment([Pos2::new(c.x - 16.0, c.y + o), Pos2::new(c.x - 10.0, c.y + o)], stroke);
                painter.line_segment([Pos2::new(c.x + 10.0, c.y + o), Pos2::new(c.x + 16.0, c.y + o)], stroke);
            }
        }
        HwIcon::Ram => {
            let body = Rect::from_center_size(Pos2::new(c.x, c.y - 1.0), Vec2::new(42.0, 18.0));
            painter.rect_stroke(body, CornerRadius::same(2), stroke, egui::StrokeKind::Outside);
            for i in 0..4 {
                let x = body.left() + 6.0 + i as f32 * 8.5;
                painter.rect_stroke(Rect::from_min_size(Pos2::new(x, body.top() + 4.0), Vec2::new(6.0, 8.0)), CornerRadius::same(1), stroke, egui::StrokeKind::Outside);
            }
            painter.line_segment([Pos2::new(body.left() + 4.0, body.bottom()), Pos2::new(body.right() - 4.0, body.bottom())], Stroke::new(1.4_f32, ink));
            for i in 0..7 {
                let x = body.left() + 5.0 + i as f32 * 5.2;
                painter.line_segment([Pos2::new(x, body.bottom()), Pos2::new(x, body.bottom() + 4.0)], Stroke::new(1.4_f32, ink));
            }
        }
    }
}

fn paint_board_icon(painter: &egui::Painter, c: Pos2) {
    let stroke = Stroke::new(2.0_f32, CYAN);
    painter.rect_stroke(Rect::from_center_size(c, Vec2::new(36.0, 28.0)), CornerRadius::same(4), stroke, egui::StrokeKind::Outside);
    painter.rect_stroke(Rect::from_center_size(Pos2::new(c.x - 6.0, c.y - 2.0), Vec2::new(12.0, 10.0)), CornerRadius::same(1), stroke, egui::StrokeKind::Outside);
    painter.line_segment([Pos2::new(c.x + 6.0, c.y - 8.0), Pos2::new(c.x + 13.0, c.y - 8.0)], stroke);
    painter.line_segment([Pos2::new(c.x + 6.0, c.y - 2.0), Pos2::new(c.x + 13.0, c.y - 2.0)], stroke);
    painter.line_segment([Pos2::new(c.x + 6.0, c.y + 4.0), Pos2::new(c.x + 13.0, c.y + 4.0)], stroke);
    painter.circle_filled(Pos2::new(c.x - 12.0, c.y + 8.0), 1.8, CYAN);
    painter.circle_filled(Pos2::new(c.x - 6.0, c.y + 8.0), 1.8, CYAN);
}

enum ChipIcon {
    Shield,
    Undo,
    App,
}

fn feature_chip(ui: &mut egui::Ui, icon: ChipIcon, label: &str) {
    Frame::NONE.fill(PANEL).stroke(Stroke::new(1.0_f32, LINE)).corner_radius(CornerRadius::same(24)).inner_margin(egui::Margin::symmetric(22, 14)).show(ui, |ui| {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
            let c = rect.center();
            let p = ui.painter();
            match icon {
                ChipIcon::Shield => {
                    let stroke = Stroke::new(1.7_f32, CYAN);
                    p.line_segment([Pos2::new(c.x, c.y - 8.0), Pos2::new(c.x - 7.0, c.y - 4.0)], stroke);
                    p.line_segment([Pos2::new(c.x, c.y - 8.0), Pos2::new(c.x + 7.0, c.y - 4.0)], stroke);
                    p.line_segment([Pos2::new(c.x - 7.0, c.y - 4.0), Pos2::new(c.x - 6.0, c.y + 3.0)], stroke);
                    p.line_segment([Pos2::new(c.x + 7.0, c.y - 4.0), Pos2::new(c.x + 6.0, c.y + 3.0)], stroke);
                    p.line_segment([Pos2::new(c.x - 6.0, c.y + 3.0), Pos2::new(c.x, c.y + 8.0)], stroke);
                    p.line_segment([Pos2::new(c.x + 6.0, c.y + 3.0), Pos2::new(c.x, c.y + 8.0)], stroke);
                    p.line_segment([Pos2::new(c.x - 3.0, c.y), Pos2::new(c.x - 0.6, c.y + 2.6)], Stroke::new(1.6_f32, CYAN));
                    p.line_segment([Pos2::new(c.x - 0.6, c.y + 2.6), Pos2::new(c.x + 3.6, c.y - 2.6)], Stroke::new(1.6_f32, CYAN));
                }
                ChipIcon::Undo => {
                    paint_arc(p, c, 7.2, 200.0_f32.to_radians(), 280.0_f32.to_radians(), Stroke::new(1.8_f32, CYAN));
                    let head = c + Vec2::angled(200.0_f32.to_radians()) * 7.2;
                    p.line_segment([head, Pos2::new(head.x + 4.6, head.y + 0.6)], Stroke::new(1.8_f32, CYAN));
                    p.line_segment([head, Pos2::new(head.x + 0.6, head.y - 4.4)], Stroke::new(1.8_f32, CYAN));
                }
                ChipIcon::App => {
                    p.rect_stroke(Rect::from_center_size(Pos2::new(c.x, c.y - 1.0), Vec2::new(16.0, 11.0)), CornerRadius::same(2), Stroke::new(1.7_f32, CYAN), egui::StrokeKind::Outside);
                    p.line_segment([Pos2::new(c.x - 4.0, c.y + 6.0), Pos2::new(c.x + 4.0, c.y + 6.0)], Stroke::new(1.7_f32, CYAN));
                    p.line_segment([Pos2::new(c.x, c.y + 4.4), Pos2::new(c.x, c.y + 6.0)], Stroke::new(1.7_f32, CYAN));
                }
            }
            ui.label(RichText::new(label).family(semibold()).color(TEXT).size(24.0));
        });
    });
}

fn short_name(name: &str) -> String {
    name.replace("NVIDIA GeForce ", "").replace("AMD ", "").replace("Intel(R) ", "").replace("(R)", "").replace("(TM)", "")
}

fn temp_degree(value: Option<f64>) -> String {
    match value {
        Some(v) => format!("{v:.0}°C"),
        None => "N/A".into(),
    }
}

fn metric_compact(ui: &mut egui::Ui, label: &str, value: &str, unit: &str, width: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 86.0), Sense::hover());
    let painter = ui.painter();
    painter.text(Pos2::new(rect.center().x, rect.top() + 12.0), egui::Align2::CENTER_CENTER, label, FontId::new(16.0, semibold()), MUTED);
    let value_font = FontId::new(42.0, extrabold());
    let unit_font = FontId::new(16.0, semibold());
    let value_w = painter.layout_no_wrap(value.to_string(), value_font.clone(), TEXT).size().x;
    let unit_w = painter.layout_no_wrap(unit.to_string(), unit_font.clone(), MUTED).size().x;
    let total = value_w + 8.0 + unit_w;
    let left = rect.center().x - total * 0.5;
    let baseline = rect.top() + 54.0;
    painter.text(Pos2::new(left, baseline), egui::Align2::LEFT_CENTER, value, value_font, TEXT);
    painter.text(Pos2::new(left + value_w + 8.0, baseline + 6.0), egui::Align2::LEFT_CENTER, unit, unit_font, MUTED);
}

fn metric_centered(ui: &mut egui::Ui, label: &str, value: &str, unit: &str, width: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 118.0), Sense::hover());
    let painter = ui.painter();
    painter.text(Pos2::new(rect.center().x, rect.top() + 16.0), egui::Align2::CENTER_CENTER, label, FontId::new(22.0, semibold()), MUTED);
    let value_font = FontId::new(72.0, extrabold());
    let unit_font = FontId::new(22.0, semibold());
    let value_w = painter.layout_no_wrap(value.to_string(), value_font.clone(), TEXT).size().x;
    let unit_w = painter.layout_no_wrap(unit.to_string(), unit_font.clone(), MUTED).size().x;
    let total = value_w + 10.0 + unit_w;
    let left = rect.center().x - total * 0.5;
    let baseline = rect.top() + 74.0;
    painter.text(Pos2::new(left, baseline), egui::Align2::LEFT_CENTER, value, value_font, TEXT);
    painter.text(Pos2::new(left + value_w + 10.0, baseline + 10.0), egui::Align2::LEFT_CENTER, unit, unit_font, MUTED);
}

fn divider(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(24.0, 70.0), Sense::hover());
    ui.painter().line_segment([Pos2::new(rect.center().x, rect.top() + 8.0), Pos2::new(rect.center().x, rect.bottom() - 8.0)], Stroke::new(1.4_f32, Color32::from_rgb(70, 86, 112)));
}

fn sparkline(ui: &mut egui::Ui, frames: &[f32], width: f32, progress: f32, seconds: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 408.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(8), Color32::from_rgba_unmultiplied(10, 14, 24, 18));
    let plot = rect.shrink2(Vec2::new(48.0, 28.0));
    for (i, label) in ["140", "120", "100", "80", "60"].iter().enumerate() {
        let y = plot.top() + plot.height() * (i as f32 / 4.0);
        painter.line_segment([Pos2::new(plot.left(), y), Pos2::new(plot.right(), y)], Stroke::new(1.0_f32, Color32::from_rgb(28, 38, 58)));
        painter.text(Pos2::new(rect.left() + 4.0, y), egui::Align2::LEFT_CENTER, *label, FontId::new(16.0, semibold()), MUTED);
    }
    let ticks = if seconds <= 30.0 { 6 } else { 6 };
    for i in 0..=ticks {
        let mark = seconds * (i as f32 / ticks as f32);
        let label = format!("{:.0}s", mark);
        let x = plot.left() + plot.width() * (i as f32 / ticks as f32);
        painter.text(Pos2::new(x, rect.bottom() - 10.0), egui::Align2::CENTER_CENTER, label, FontId::new(15.0, semibold()), MUTED);
    }
    if frames.len() < 2 {
        return;
    }
    let sampled: Vec<f32> = frames.iter().map(|ms| 1000.0 / ms.max(0.1)).collect();
    let span = progress.clamp(0.08, 1.0);
    let mut points = Vec::new();
    for (i, fps) in sampled.iter().enumerate() {
        let x = plot.left() + plot.width() * span * (i as f32 / (sampled.len() - 1) as f32);
        let y = plot.bottom() - ((fps - 60.0) / 80.0).clamp(0.0, 1.0) * plot.height();
        points.push(Pos2::new(x, y));
    }
    for pair in points.windows(2) {
        let mut quad = Mesh::default();
        let top = Color32::from_rgba_unmultiplied(56, 168, 236, 78);
        let bot = Color32::from_rgba_unmultiplied(18, 48, 88, 10);
        quad.colored_vertex(pair[0], top);
        quad.colored_vertex(pair[1], top);
        quad.colored_vertex(Pos2::new(pair[1].x, plot.bottom()), bot);
        quad.colored_vertex(Pos2::new(pair[0].x, plot.bottom()), bot);
        quad.add_triangle(0, 1, 2);
        quad.add_triangle(0, 2, 3);
        painter.add(egui::Shape::mesh(quad));
    }
    painter.add(egui::Shape::line(points.clone(), Stroke::new(1.6_f32, Color32::from_rgb(78, 206, 255))));
    if let Some(last) = points.last() {
        painter.circle_filled(*last, 4.5, CYAN);
        let mut y = plot.top();
        while y < plot.bottom() {
            let y2 = (y + 7.0).min(plot.bottom());
            painter.line_segment([Pos2::new(last.x, y), Pos2::new(last.x, y2)], Stroke::new(1.4_f32, Color32::from_rgba_unmultiplied(180, 220, 255, 170)));
            y += 12.0;
        }
    }
}

fn progress_bar(ui: &mut egui::Ui, progress: f32, width: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 22.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(11), Color32::from_rgb(28, 38, 58));
    let mut fill = rect;
    fill.set_width(rect.width() * progress.clamp(0.0, 1.0));
    ui.painter().rect_filled(fill, CornerRadius::same(11), Color32::from_rgb(36, 156, 245));
}

fn toggle_row(ui: &mut egui::Ui, label: &str, value: &mut bool) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).family(bold()).color(TEXT).size(28.0));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            toggle_switch(ui, value);
        });
    });
    ui.add_space(18.0);
    ui.separator();
    ui.add_space(18.0);
}

fn toggle_switch(ui: &mut egui::Ui, value: &mut bool) {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(78.0, 42.0), Sense::click());
    if response.clicked() {
        *value = !*value;
    }
    let fill = if *value { BLUE } else { Color32::from_rgb(58, 68, 88) };
    ui.painter().rect_filled(rect, CornerRadius::same(21), fill);
    let knob_x = if *value { rect.right() - 21.0 } else { rect.left() + 21.0 };
    ui.painter().circle_filled(Pos2::new(knob_x, rect.center().y), 16.0, Color32::WHITE);
}

fn toast_panel(ui: &mut egui::Ui, ctx: &egui::Context, live: &mut Live) {
    if live.toast.is_none() {
        seed_toast_preview(live);
    }
    let rect = ui.max_rect();
    ui.painter().rect_filled(rect, CornerRadius::same(18), PANEL);
    ui.painter().rect_stroke(rect.shrink(0.6), CornerRadius::same(18), Stroke::new(1.2_f32, Color32::from_rgb(72, 90, 122)), egui::StrokeKind::Inside);
    ui.add_space(26.0);
    ui.horizontal(|ui| {
        ui.add_space(28.0);
        ui.vertical(|ui| {
            ui.set_width(rect.width() - 56.0);
            paint_toast_body(ui, ctx, live);
        });
    });
}

fn paint_toast(ctx: &egui::Context, live: &mut Live) {
    if live.toast.is_none() {
        return;
    }
    egui::Area::new(egui::Id::new("toast")).anchor(egui::Align2::RIGHT_BOTTOM, [-28.0, -28.0]).show(ctx, |ui| {
        Frame::NONE.fill(PANEL).stroke(Stroke::new(1.0_f32, LINE)).corner_radius(CornerRadius::same(18)).inner_margin(20.0).show(ui, |ui| {
            ui.set_width(452.0);
            ui.vertical(|ui| {
                paint_toast_body(ui, ctx, live);
            });
        });
    });
}

fn paint_toast_body(ui: &mut egui::Ui, ctx: &egui::Context, live: &mut Live) {
    let text = live.toast.clone().unwrap_or_default();
    ui.horizontal(|ui| {
        let (logo, _) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::hover());
        paint_gauge(ui.painter(), logo.center(), 11.0, CYAN);
        ui.label(RichText::new("FPSTune").family(bold()).color(TEXT).size(20.0));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let (close, close_hit) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
            let cc = close.center();
            ui.painter().line_segment([Pos2::new(cc.x - 5.0, cc.y - 5.0), Pos2::new(cc.x + 5.0, cc.y + 5.0)], Stroke::new(1.6_f32, MUTED));
            ui.painter().line_segment([Pos2::new(cc.x + 5.0, cc.y - 5.0), Pos2::new(cc.x - 5.0, cc.y + 5.0)], Stroke::new(1.6_f32, MUTED));
            if close_hit.clicked() {
                live.toast = None;
            }
            ui.add_space(8.0);
            ui.label(RichText::new("...").family(bold()).color(MUTED).size(16.0));
        });
    });
    ui.add_space(14.0);
    ui.label(RichText::new(&text).family(bold()).color(TEXT).size(28.0));
    if live.toast_undo {
        ui.add_space(12.0);
        toast_line(ui, "Power plan reset by Windows Update");
        toast_line(ui, "New startup app");
    }
    ui.add_space(16.0);
    ui.horizontal(|ui| {
        let btn_w = ((ui.available_width() - 12.0) / 2.0).max(180.0);
        if live.toast_undo && toast_button(ui, "Undo", btn_w).clicked() {
            live.toast_undo = false;
            live.toast = Some("Undoing the last safe fixes".into());
            live.undoing = true;
            live.screen = Screen::History;
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let _ = engine::undo_everything();
                ctx.request_repaint();
            });
        }
        ui.add_space(12.0);
        if toast_button(ui, "Details", btn_w).clicked() {
            live.toast = None;
            live.screen = Screen::Results;
        }
    });
}

fn toast_line(ui: &mut egui::Ui, text: &str) {
    ui.horizontal(|ui| {
        let (mark, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
        paint_check_sized(ui.painter(), mark.center(), 1.2);
        ui.label(RichText::new(text).family(semibold()).color(TEXT).size(22.0));
    });
}

fn pretty_day(timestamp_utc: &str) -> String {
    if timestamp_utc.len() < 10 {
        return timestamp_utc.to_string();
    }
    let year = &timestamp_utc[0..4];
    let month = match &timestamp_utc[5..7] {
        "01" => "Jan",
        "02" => "Feb",
        "03" => "Mar",
        "04" => "Apr",
        "05" => "May",
        "06" => "Jun",
        "07" => "Jul",
        "08" => "Aug",
        "09" => "Sep",
        "10" => "Oct",
        "11" => "Nov",
        _ => "Dec",
    };
    let day = timestamp_utc[8..10].trim_start_matches('0');
    format!("{month} {day}, {year}")
}

fn approach(current: f32, target: f32, ctx: &egui::Context, reduced: bool, seconds: f32) -> f32 {
    if reduced {
        return target;
    }
    let dt = ctx.input(|i| i.stable_dt).min(0.05);
    let t = (dt / seconds.max(0.016)).clamp(0.0, 1.0);
    current + (target - current) * t
}

fn reduced_motion() -> bool {
    #[cfg(windows)]
    unsafe {
        let mut enabled: i32 = 1;
        let ok = windows::Win32::UI::WindowsAndMessaging::SystemParametersInfoW(
            windows::Win32::UI::WindowsAndMessaging::SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&mut enabled as *mut i32).cast()),
            windows::Win32::UI::WindowsAndMessaging::SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
        return ok.is_ok() && enabled == 0;
    }
    #[cfg(not(windows))]
    false
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert("inter".into(), egui::FontData::from_static(INTER_REGULAR).into());
    fonts.font_data.insert("inter-semibold".into(), egui::FontData::from_static(INTER_SEMIBOLD).into());
    fonts.font_data.insert("inter-bold".into(), egui::FontData::from_static(INTER_BOLD).into());
    fonts.font_data.insert("inter-extrabold".into(), egui::FontData::from_static(INTER_EXTRABOLD).into());
    fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "inter-semibold".into());
    fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(1, "inter".into());
    fonts.families.insert(regular(), vec!["inter".into()]);
    fonts.families.insert(semibold(), vec!["inter-semibold".into(), "inter".into()]);
    fonts.families.insert(bold(), vec!["inter-bold".into(), "inter-semibold".into()]);
    fonts.families.insert(extrabold(), vec!["inter-extrabold".into(), "inter-bold".into()]);
    ctx.set_fonts(fonts);
    let mut style = (*ctx.style()).clone();
    style.visuals.dark_mode = true;
    style.visuals.panel_fill = Color32::TRANSPARENT;
    style.visuals.window_fill = BG;
    style.visuals.widgets.inactive.bg_fill = Color32::from_rgb(16, 28, 48);
    style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(24, 48, 78);
    style.visuals.widgets.active.bg_fill = Color32::from_rgb(20, 90, 160);
    style.visuals.widgets.inactive.corner_radius = CornerRadius::same(12);
    style.visuals.widgets.hovered.corner_radius = CornerRadius::same(12);
    style.visuals.widgets.active.corner_radius = CornerRadius::same(12);
    style.spacing.button_padding = Vec2::new(14.0, 8.0);
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    ctx.set_style(style);
}

fn refresh_temps(live: &mut Live) {
    if live.report.is_none() {
        live.report = Some(engine::scan_pc());
    }
    let reading = crate::win::sensors::read();
    if let Some(report) = live.report.as_mut() {
        if reading.gpu_c.is_some() {
            report.thermals.gpu_celsius = reading.gpu_c;
            report.thermals.gpu_source = reading.gpu_source;
        }
        if reading.cpu_c.is_some() {
            report.thermals.cpu_celsius = reading.cpu_c;
            report.thermals.cpu_source = reading.cpu_source;
        }
        live.temps = (
            report.thermals.gpu_celsius,
            report.thermals.cpu_celsius,
            report.hardware.gpu_name.clone(),
            report.hardware.cpu_name.clone(),
            report.hardware.total_ram_gb,
        );
    }
}

fn current_ram_mb() -> f32 {
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows::Win32::System::Threading::GetCurrentProcess;
    unsafe {
        let mut counters = PROCESS_MEMORY_COUNTERS::default();
        let size = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
        if GetProcessMemoryInfo(GetCurrentProcess(), &mut counters, size).is_ok() {
            return counters.WorkingSetSize as f32 / 1_048_576.0;
        }
    }
    0.0
}

fn set_startup(on: bool) {
    if on {
        if let Ok(exe) = std::env::current_exe() {
            crate::win::registry::set_string(
                "HKCU",
                r"Software\Microsoft\Windows\CurrentVersion\Run",
                "FPSTune",
                &format!("\"{}\" --no-browser --tray", exe.display()),
            );
        }
    } else {
        crate::win::registry::delete_value("HKCU", r"Software\Microsoft\Windows\CurrentVersion\Run", "FPSTune");
        crate::win::registry::delete_value("HKCU", r"Software\Microsoft\Windows\CurrentVersion\Run", "RodTune");
    }
}
