#![cfg(windows)]

use crate::bench::{self, BenchResult};
use crate::guide_steps;
use crate::history_log::HistoryEntry;
use crate::models::ScanReport;
use crate::policy;
use crate::settings::AppSettings;
use crate::win::engine::{self, OptimizeOutcome};
use crate::win::store;
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Frame, Layout, Pos2, RichText, Sense, Stroke, Vec2,
};
use std::sync::{Arc, Mutex};
use std::time::Instant;

const BG: Color32 = Color32::from_rgb(7, 11, 22);
const PANEL: Color32 = Color32::from_rgb(14, 20, 36);
const CYAN: Color32 = Color32::from_rgb(62, 203, 255);
const MUTED: Color32 = Color32::from_rgb(156, 170, 196);
const TEXT: Color32 = Color32::from_rgb(236, 242, 255);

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
    bench_label: String,
    bench_running: bool,
    bench_is_after: bool,
    scan_progress: f32,
    scan_label: String,
    morph: f32,
    glow: f32,
    score_shown: f32,
    toast: Option<String>,
    toast_undo: bool,
    posted: bool,
    share_fly: f32,
    undo_index: usize,
    undoing: bool,
    qr: Option<egui::TextureHandle>,
    bios_topic: String,
    reduced_motion: bool,
    busy: bool,
    temps: (Option<f64>, Option<f64>, String, String, f64),
    webhook_draft: String,
    status: String,
    play_note: String,
    confirm_move: Option<String>,
}

impl Live {
    fn new() -> Self {
        let settings = store::load_settings();
        let screen = if settings.onboarding_done { Screen::Home } else { Screen::Onboarding };
        Self::with_screen(screen)
    }

    fn with_screen(screen: Screen) -> Self {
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
            bench_label: String::new(),
            bench_running: false,
            bench_is_after: false,
            scan_progress: 0.0,
            scan_label: "Checking your power plan".into(),
            morph: 0.0,
            glow: 0.0,
            score_shown: 0.0,
            toast: None,
            toast_undo: false,
            posted: false,
            share_fly: 0.0,
            undo_index: 0,
            undoing: false,
            qr: None,
            bios_topic: "xmp".into(),
            reduced_motion: reduced_motion(),
            busy: false,
            temps: (None, None, "Unknown GPU".into(), "Unknown CPU".into(), 0.0),
            status: String::new(),
            play_note: String::new(),
            confirm_move: None,
        }
    }
}

pub fn run(start_hidden: bool) {
    run_on(start_hidden, Screen::Home);
}

pub fn run_report() {
    run_on(false, Screen::Report);
}

fn run_on(start_hidden: bool, screen: Screen) {
    if try_run(start_hidden, screen, eframe::Renderer::Wgpu).is_ok() {
        return;
    }
    if let Err(err) = try_run(start_hidden, screen, eframe::Renderer::Glow) {
        let path = std::env::temp_dir().join("fpstune-ui-error.txt");
        let _ = std::fs::write(path, format!("{err}"));
    }
}

fn try_run(start_hidden: bool, screen: Screen, renderer: eframe::Renderer) -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([960.0, 640.0])
            .with_min_inner_size([880.0, 600.0])
            .with_decorations(false)
            .with_transparent(false)
            .with_visible(!start_hidden)
            .with_title("FPSTune"),
        renderer,
        ..Default::default()
    };
    eframe::run_native(
        "FPSTune",
        options,
        Box::new(|cc| {
            install_fonts(&cc.egui_ctx);
            let mut live = if screen == Screen::Report { Live::with_screen(Screen::Report) } else { Live::new() };
            if screen == Screen::Report {
                live.screen = Screen::Report;
            }
            Ok(Box::new(App { live, started: Instant::now(), tray_ready: false }))
        }),
    )
}

struct App {
    live: Live,
    started: Instant,
    tray_ready: bool,
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.tray_ready {
            self.tray_ready = true;
            refresh_temps(&mut self.live);
        }
        if !self.live.reduced_motion {
            self.live.glow = (self.started.elapsed().as_secs_f32() * std::f32::consts::TAU / 2.4).sin() * 0.5 + 0.5;
            ctx.request_repaint();
        }
        if self.live.screen == Screen::Scanning {
            let target = 1.0;
            self.live.morph = approach(self.live.morph, target, ctx, self.live.reduced_motion, 0.32);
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
        paint_chrome(ctx, &mut self.live);
        egui::CentralPanel::default().frame(Frame::NONE.fill(BG)).show(ctx, |ui| {
            ui.add_space(18.0);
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
            }
        });
        if let Some(text) = self.live.toast.clone() {
            egui::Area::new(egui::Id::new("toast")).anchor(egui::Align2::RIGHT_BOTTOM, [-24.0, -24.0]).show(ctx, |ui| {
                Frame::NONE.fill(PANEL).stroke(Stroke::new(1.0, CYAN)).corner_radius(CornerRadius::same(14)).inner_margin(14.0).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(text).color(TEXT).size(15.0));
                        if self.live.toast_undo && pill_button(ui, "Undo").clicked() {
                            self.live.toast_undo = false;
                            self.live.toast = Some("Undoing the last safe fixes".into());
                            self.live.undoing = true;
                            self.live.screen = Screen::History;
                            let ctx = ctx.clone();
                            std::thread::spawn(move || {
                                let _ = engine::undo_everything();
                                ctx.request_repaint();
                            });
                        }
                    });
                });
            });
        }
    }
}

fn paint_chrome(ctx: &egui::Context, live: &mut Live) {
    egui::TopBottomPanel::top("title").exact_height(42.0).frame(Frame::NONE.fill(BG)).show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            ui.label(RichText::new("FPSTune").color(TEXT).size(15.0).strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(egui::Button::new(RichText::new("X").color(MUTED)).frame(false)).clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                if ui.add(egui::Button::new(RichText::new("□").color(MUTED)).frame(false)).clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
                }
                if ui.add(egui::Button::new(RichText::new("-").color(MUTED)).frame(false)).clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                }
                ui.add_space(8.0);
                nav(ui, live, "Settings", Screen::Settings);
                nav(ui, live, "Play", Screen::Play);
                nav(ui, live, "History", Screen::History);
                nav(ui, live, "Home", Screen::Home);
            });
        });
        let rect = ui.max_rect();
        let drag = ui.interact(rect, ui.id().with("drag"), Sense::drag());
        if drag.dragged() {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
    });
}

fn nav(ui: &mut egui::Ui, live: &mut Live, label: &str, screen: Screen) {
    if ui.add(egui::Button::new(RichText::new(label).color(if live.screen == screen { CYAN } else { MUTED }).size(13.0)).frame(false)).clicked() {
        live.screen = screen;
        if screen == Screen::History {
            live.history = store::load_history();
        }
    }
}

fn onboarding(ui: &mut egui::Ui, live: &mut Live) {
    ui.vertical_centered(|ui| {
        ui.add_space(36.0);
        ui.label(RichText::new("FPSTune").color(TEXT).size(56.0).strong());
        ui.add_space(8.0);
        ui.label(RichText::new("We'll check your PC, make a restore point, then apply only safe fixes.").color(MUTED).size(16.0));
        ui.add_space(28.0);
        if glow_button(ui, "Get started", 220.0, 52.0, live.glow).clicked() {
            live.settings.onboarding_done = true;
            store::save_settings(&live.settings);
            live.screen = Screen::Home;
        }
        ui.add_space(28.0);
        ui.horizontal(|ui| {
            chip(ui, "Restore point first");
            chip(ui, "Undo anytime");
            chip(ui, "Never closes your apps");
        });
    });
}

fn home(ui: &mut egui::Ui, ctx: &egui::Context, live: &mut Live) {
    ui.vertical_centered(|ui| {
        ui.add_space(12.0);
        ui.label(RichText::new("Make your games run smoother.").color(TEXT).size(40.0).strong());
        ui.add_space(28.0);
        let clicked = optimize_orb(ui, live);
        if clicked && !live.busy {
            start_optimize(ctx, live);
        }
        ui.add_space(22.0);
        ui.label(RichText::new("Scans your PC, automatically creates a restore point, then applies only safe fixes.").color(MUTED).size(15.0));
        ui.add_space(28.0);
        hardware_bar(ui, live);
        ui.add_space(16.0);
        ui.vertical_centered(|ui| {
          ui.horizontal(|ui| {
            if pill_button(ui, "Benchmark").clicked() {
                live.screen = Screen::Benchmark;
            }
            if pill_button(ui, "Play tools").clicked() {
                live.screen = Screen::Play;
            }
            if pill_button(ui, "Fix in BIOS").clicked() {
                live.bios_topic = if live.report.as_ref().is_some_and(|r| r.hardware.xmp_likely_off) {
                    "xmp".into()
                } else if live.report.as_ref().is_some_and(|r| r.hardware.resizable_bar_disabled) {
                    "rebar".into()
                } else {
                    "xmp".into()
                };
                live.qr = None;
                live.screen = Screen::Bios;
            }
          });
        });
    });
}

fn scanning(ui: &mut egui::Ui, live: &mut Live) {
    ui.vertical_centered(|ui| {
        ui.add_space(8.0);
        ui.label(RichText::new("Scanning and fixing").color(TEXT).size(36.0).strong());
        ui.add_space(18.0);
        progress_ring(ui, live.scan_progress, live.glow);
        ui.add_space(16.0);
        ui.label(RichText::new(&live.scan_label).color(MUTED).size(16.0));
        ui.add_space(12.0);
        for step in policy::scan_steps() {
            ui.label(RichText::new(format!("  {step}")).color(if live.scan_label.contains(step) { CYAN } else { MUTED }).size(14.0));
        }
    });
}

fn results(ui: &mut egui::Ui, ctx: &egui::Context, live: &mut Live) {
    let Some(outcome) = live.outcome.clone() else {
        live.screen = Screen::Home;
        return;
    };
    ui.vertical_centered(|ui| {
        ui.label(RichText::new("Optimization complete").color(TEXT).size(36.0).strong());
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("{}", outcome.before_score)).color(TEXT).size(52.0).strong());
            ui.label(RichText::new("  to  ").color(MUTED).size(22.0));
            ui.label(RichText::new(format!("{}", live.score_shown.round() as i32)).color(TEXT).size(52.0).strong());
        });
        ui.label(RichText::new("Performance score").color(MUTED).size(16.0));
        if let (Some(before), Some(after)) = (&live.bench_before, &live.bench_after) {
            let before_fps = before.avg_fps.round() as i32;
            let after_fps = after.avg_fps.round() as i32;
            let gain = bench::fps_gain_percent(before.avg_fps, after.avg_fps);
            ui.label(RichText::new(format!("{before_fps} FPS to {after_fps} FPS  {gain:+}%")).color(CYAN).size(18.0));
            ui.label(RichText::new(format!("1% low {:.0} to {:.0}, bench score {} to {}", before.one_percent_low, after.one_percent_low, before.score, after.score)).color(MUTED).size(15.0));
        }
        ui.add_space(12.0);
        ui.label(RichText::new("What changed").color(TEXT).size(20.0).strong());
    });
    egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
        for fix in &outcome.applied {
            ui.horizontal(|ui| {
                ui.label(RichText::new(if fix.ok { "OK" } else { ".." }).color(CYAN));
                ui.label(RichText::new(&fix.line).color(TEXT).size(16.0));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    chip(ui, if fix.safe { "Safe" } else { "Needs a tap" });
                });
            });
        }
        if outcome.applied.is_empty() {
            ui.label(RichText::new("No safe fixes were waiting. Your PC already had those settings.").color(MUTED));
        }
        if !outcome.restore_ok {
            ui.label(RichText::new(&outcome.restore_message).color(MUTED).size(13.0));
        }
        if let Some(report) = &live.report {
            for finding in report.findings.iter().filter(|f| f.bios_only && f.severity != crate::models::FindingSeverity::Good) {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&finding.title).color(TEXT));
                    if pill_button(ui, "Fix in BIOS").clicked() {
                        live.bios_topic = if finding.id == "rebar" { "rebar".into() } else if finding.id == "secure-boot" { "secureboot".into() } else { "xmp".into() };
                        live.qr = None;
                        live.screen = Screen::Bios;
                    }
                });
            }
            for finding in report.findings.iter().filter(|f| policy::is_tap(f.fix) && f.severity != crate::models::FindingSeverity::Good) {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(policy::plain_line(finding.fix)).color(TEXT));
                    chip(ui, "Needs a tap");
                    if pill_button(ui, "Apply").clicked() {
                        let report = report.clone();
                        let kind = finding.fix;
                        std::thread::spawn(move || {
                            let _ = engine::apply_one(kind, &report);
                        });
                    }
                });
            }
        }
    });
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        if pill_button(ui, "Undo everything").clicked() {
            live.undoing = true;
            live.undo_index = 0;
            live.screen = Screen::History;
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let _ = engine::undo_everything();
                ctx.request_repaint();
            });
        }
        if pill_button(ui, "Share result").clicked() {
            live.posted = false;
            live.share_fly = 0.0;
            live.screen = Screen::Share;
        }
        if pill_button(ui, "Run after benchmark").clicked() {
            live.screen = Screen::Benchmark;
            start_bench(ctx, live, true);
        }
    });
}

fn benchmark(ui: &mut egui::Ui, ctx: &egui::Context, live: &mut Live) {
    ui.horizontal(|ui| {
        let title = if live.bench_running { "Running benchmark" } else { "Benchmark" };
        ui.label(RichText::new(title).color(TEXT).size(32.0).strong());
        if live.bench_is_after {
            chip(ui, "After");
        } else {
            chip(ui, "Before");
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(temp_text(live.temps.1, "CPU")).color(MUTED));
            ui.add_space(12.0);
            ui.label(RichText::new(temp_text(live.temps.0, "GPU")).color(MUTED));
        });
    });
    ui.add_space(12.0);
    let current = live.bench_live.avg_fps;
    let shown = if live.bench_running { current } else { live.bench_before.as_ref().or(live.bench_after.as_ref()).map(|b| b.avg_fps).unwrap_or(0.0) };
    ui.columns(3, |cols| {
        metric(&mut cols[0], "Current", &format!("{:.0}", shown), "FPS");
        metric(&mut cols[1], "Average", &format!("{:.0}", live.bench_live.avg_fps.max(shown)), "FPS");
        metric(&mut cols[2], "1% low", &format!("{:.0}", live.bench_live.one_percent_low), "FPS");
    });
    ui.add_space(8.0);
    sparkline(ui, &live.bench_live.frame_times_ms);
    ui.add_space(8.0);
    ui.label(RichText::new(&live.bench_label).color(MUTED));
    ui.add(egui::ProgressBar::new(live.bench_progress).desired_width(ui.available_width()));
    ui.label(RichText::new(format!("{:.0}s / 60s", live.bench_progress * 60.0)).color(MUTED));
    ui.add_space(10.0);
    ui.columns(5, |cols| {
        metric(&mut cols[0], "GPU avg", &format!("{}", live.bench_live.gpu_avg_score), "score");
        metric(&mut cols[1], "GPU 1% low", &format!("{}", live.bench_live.gpu_low_score), "score");
        metric(&mut cols[2], "Consistency", &format!("{}", live.bench_live.consistency_score), "score");
        metric(&mut cols[3], "CPU", &format!("{}", live.bench_live.cpu_score), "score");
        metric(&mut cols[4], "Memory", &format!("{}", live.bench_live.memory_score), "score");
    });
    ui.label(RichText::new(format!(
        "Memory {:.1} GB/s, latency {:.0} ns. Combined score {}.",
        live.bench_live.memory_gb_s, live.bench_live.memory_latency_ns, live.bench_live.score
    )).color(MUTED).size(13.0));
    if crate::win::gamewatch::game_running() {
        ui.label(RichText::new("A game is running, so the benchmark is paused.").color(CYAN));
    }
    ui.horizontal(|ui| {
        if pill_button(ui, "Run before test").clicked() && !live.bench_running {
            start_bench(ctx, live, false);
        }
        if pill_button(ui, "Run after test").clicked() && !live.bench_running {
            start_bench(ctx, live, true);
        }
        if pill_button(ui, "Back").clicked() {
            live.screen = if live.outcome.is_some() { Screen::Results } else { Screen::Home };
        }
    });
}

fn share(ui: &mut egui::Ui, ctx: &egui::Context, live: &mut Live) {
    let fly = live.share_fly;
    ui.add_space(12.0 - fly * 40.0);
    Frame::NONE.fill(PANEL).stroke(Stroke::new(1.0, Color32::from_rgb(40, 54, 82))).corner_radius(CornerRadius::same(18)).inner_margin(22.0).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("FPSTune").color(TEXT).size(22.0).strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let pc = live.report.as_ref().map(|r| r.pc_name.clone()).unwrap_or_else(|| "This PC".into());
                ui.label(RichText::new(pc).color(TEXT).size(18.0).strong());
            });
        });
        let gpu = live.report.as_ref().map(|r| r.hardware.gpu_name.clone()).unwrap_or_default();
        let cpu = live.report.as_ref().map(|r| r.hardware.cpu_name.clone()).unwrap_or_default();
        ui.label(RichText::new(format!("{gpu}  ·  {cpu}")).color(MUTED));
        ui.add_space(12.0);
        let before = live.bench_before.as_ref();
        let after = live.bench_after.as_ref();
        let bfps = before.map(|b| b.avg_fps.round() as i32).unwrap_or(0);
        let afps = after.map(|b| b.avg_fps.round() as i32).unwrap_or(bfps);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new("Before").color(MUTED));
                ui.label(RichText::new(format!("{bfps} FPS")).color(TEXT).size(42.0).strong());
                if let Some(b) = before {
                    ui.label(RichText::new(format!("1% low {:.0}  ·  score {}", b.one_percent_low, b.score)).color(MUTED).size(13.0));
                }
            });
            ui.label(RichText::new("   to   ").color(MUTED).size(22.0));
            ui.vertical(|ui| {
                ui.label(RichText::new("After").color(MUTED));
                ui.label(RichText::new(format!("{afps} FPS")).color(TEXT).size(42.0).strong());
                if let Some(a) = after {
                    ui.label(RichText::new(format!("1% low {:.0}  ·  score {}", a.one_percent_low, a.score)).color(MUTED).size(13.0));
                }
            });
            chip(ui, &format!("{:+}%", bench::fps_gain_percent(bfps as f32, afps as f32)));
        });
        ui.add_space(8.0);
        let bs = live.outcome.as_ref().map(|o| o.before_score).or(live.settings.last_before_score).unwrap_or(0);
        let ascore = live.outcome.as_ref().map(|o| o.after_score).or(live.settings.last_after_score).unwrap_or(bs);
        ui.label(RichText::new(format!("Performance score   {bs}   to   {ascore}")).color(TEXT).size(18.0));
    });
    ui.add_space(18.0);
    ui.horizontal(|ui| {
        if pill_button(ui, "Share to Discord").clicked() {
            match share_now(live) {
                Ok(()) => {
                    live.posted = true;
                    live.toast_undo = false;
                    live.toast = Some("Posted".into());
                }
                Err(err) => live.toast = Some(err),
            }
        }
        if pill_button(ui, "Copy image").clicked() {
            if let Ok(png) = card_png(live) {
                let _ = crate::win::share::copy_png(&png);
                live.toast = Some("Image copied".into());
            }
        }
        if pill_button(ui, "Save image").clicked() {
            if let Ok(png) = card_png(live) {
                let _ = crate::win::share::save_png(&png);
            }
        }
        if pill_button(ui, "Back").clicked() {
            live.screen = Screen::Results;
        }
    });
    if live.posted {
        ui.add_space(16.0);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new("Posted").color(CYAN).size(22.0).strong());
        });
    }
    let _ = ctx;
}

fn history(ui: &mut egui::Ui, ctx: &egui::Context, live: &mut Live) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("History and undo").color(TEXT).size(34.0).strong());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if live.undoing {
                ui.label(RichText::new(format!("Undoing {} of {}", live.undo_index + 1, live.history.len().max(1))).color(CYAN));
            }
        });
    });
    ui.add_space(8.0);
    egui::ScrollArea::vertical().max_height(460.0).show(ui, |ui| {
        if live.history.is_empty() {
            ui.label(RichText::new("No fixes yet. Optimize once and they will show up here.").color(MUTED));
        }
        for (i, entry) in live.history.clone().iter().enumerate() {
            ui.horizontal(|ui| {
                ui.label(RichText::new(if entry.undone { "Undone" } else { "Active" }).color(if entry.undone { MUTED } else { CYAN }).size(13.0));
                ui.label(RichText::new(&entry.title).color(TEXT).size(16.0));
                if entry.safe {
                    chip(ui, "Safe");
                }
                ui.label(RichText::new(if entry.auto { "Auto" } else { "Manual" }).color(MUTED).size(13.0));
                if !entry.undone {
                    if let Some(id) = entry.backup_id.clone() {
                        if pill_button(ui, "Undo").clicked() {
                            let ctx = ctx.clone();
                            std::thread::spawn(move || {
                                let _ = engine::undo_backup(&id);
                                ctx.request_repaint();
                            });
                        }
                    }
                }
            });
            let _ = i;
        }
    });
    ui.horizontal(|ui| {
        if pill_button(ui, "Undo everything").clicked() {
            live.undoing = true;
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let _ = engine::undo_everything();
                ctx.request_repaint();
            });
        }
        if pill_button(ui, "Restore to before FPSTune").clicked() {
            live.status = "Use a restore point from Windows Recovery if you need a full rollback. Per-fix Undo is ready here.".into();
        }
    });
    if !live.status.is_empty() {
        ui.label(RichText::new(&live.status).color(MUTED).size(13.0));
    }
}

fn settings(ui: &mut egui::Ui, live: &mut Live) {
    ui.label(RichText::new("Settings").color(TEXT).size(34.0).strong());
    ui.add_space(12.0);
    toggle(ui, "Auto-fix safe issues in the background", &mut live.settings.auto_fix_background);
    toggle(ui, "Never apply fixes while a game is open", &mut live.settings.never_run_in_game);
    toggle(ui, "Notifications", &mut live.settings.notifications);
    toggle(ui, "Share score and FPS on the friends leaderboard", &mut live.settings.leaderboard_opt_in);
    toggle(ui, "Start with Windows", &mut live.settings.start_with_windows);
    toggle(ui, "Advanced fixes", &mut live.settings.advanced_fixes);
    ui.label(RichText::new("These changes may affect system stability.").color(MUTED).size(13.0));
    ui.horizontal(|ui| {
        ui.label(RichText::new("Temperature units").color(TEXT));
        ui.label(RichText::new("C").color(CYAN).strong());
    });
    ui.add_space(10.0);
    ui.label(RichText::new("Discord webhook for Share to Discord").color(TEXT));
    ui.text_edit_singleline(&mut live.webhook_draft);
    ui.label(RichText::new("One-time setup. After that, Share to Discord posts the card in one tap.").color(MUTED).size(13.0));
    if pill_button(ui, "Save settings").clicked() {
        live.settings.discord_webhook = live.webhook_draft.trim().to_string();
        live.settings.temperature_unit = "C".into();
        live.settings.never_run_in_game = true;
        store::save_settings(&live.settings);
        set_startup(live.settings.start_with_windows);
        live.toast = Some("Settings saved".into());
    }
    ui.add_space(16.0);
    Frame::NONE.fill(PANEL).corner_radius(CornerRadius::same(14)).inner_margin(16.0).show(ui, |ui| {
        ui.label(RichText::new("Background helper").color(CYAN));
        let mb = current_ram_mb();
        ui.label(RichText::new(format!("{mb:.1} MB")).color(TEXT).size(32.0).strong());
        ui.label(RichText::new("Idle target is a small tray helper with near-zero CPU while a game is open.").color(MUTED).size(13.0));
    });
}

fn bios(ui: &mut egui::Ui, ctx: &egui::Context, live: &mut Live) {
    if live.report.is_none() {
        refresh_temps(live);
    }
    let board = live.report.as_ref().map(|r| r.hardware.motherboard.clone()).unwrap_or_else(|| "Unknown motherboard".into());
    let brand = live.report.as_ref().map(|r| r.bios_vendor.clone()).unwrap_or_else(|| "generic".into());
    ui.vertical_centered(|ui| {
        ui.label(RichText::new(if live.bios_topic == "rebar" { "Fix Resizable BAR in BIOS" } else if live.bios_topic == "secureboot" { "Check Secure Boot in BIOS" } else { "Fix XMP in BIOS" }).color(TEXT).size(34.0).strong());
        ui.label(RichText::new(format!("Detected board: {board}")).color(MUTED).size(16.0));
        if let Some(report) = &live.report {
            ui.label(RichText::new(format!("RAM now: {}", report.hardware.ram_speed_display)).color(MUTED));
        }
        ui.add_space(12.0);
        if live.qr.is_none() {
            if let Ok(png) = crate::win::share::qr_png(&guide_steps::guide_url(&live.bios_topic, &brand)) {
                if let Ok(img) = image::load_from_memory(&png) {
                    let rgba = img.to_rgba8();
                    let size = [rgba.width() as usize, rgba.height() as usize];
                    let color = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                    live.qr = Some(ctx.load_texture("bios-qr", color, egui::TextureOptions::LINEAR));
                }
            }
        }
        if let Some(tex) = &live.qr {
            ui.image((tex.id(), Vec2::splat(220.0)));
        }
        ui.label(RichText::new("Scan with your phone, then tap Restart to BIOS").color(MUTED).size(16.0));
        ui.add_space(10.0);
        if glow_button(ui, "Restart to BIOS", 240.0, 48.0, live.glow).clicked() {
            let _ = crate::win::restore::restart_to_firmware();
        }
        if pill_button(ui, "Back").clicked() {
            live.screen = Screen::Home;
        }
    });
}

fn start_optimize(ctx: &egui::Context, live: &mut Live) {
    live.busy = true;
    live.screen = Screen::Scanning;
    live.scan_progress = 0.02;
    live.scan_label = "Creating a restore point".into();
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
    // Polling is handled in start_optimize_poll via a leaked static for simplicity.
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
    let size = Vec2::splat(220.0 - live.morph * 20.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let painter = ui.painter();
    let glow = 18.0 + live.glow * 16.0;
    painter.circle_filled(rect.center(), size.x * 0.52 + glow, Color32::from_rgba_unmultiplied(62, 203, 255, 28));
    painter.circle_stroke(rect.center(), size.x * 0.46, Stroke::new(3.0, CYAN));
    painter.circle_filled(rect.center(), size.x * 0.44, Color32::from_rgb(8, 16, 32));
    painter.text(rect.center(), egui::Align2::CENTER_CENTER, "Optimize", FontId::proportional(32.0), TEXT);
    response.clicked()
}

fn progress_ring(ui: &mut egui::Ui, progress: f32, glow: f32) {
    let size = Vec2::splat(210.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    painter.circle_stroke(rect.center(), 86.0, Stroke::new(10.0, Color32::from_rgb(28, 38, 58)));
    let steps = 64;
    let count = ((progress.clamp(0.0, 1.0) * steps as f32).round() as i32).max(1);
    for i in 0..count {
        let a0 = -std::f32::consts::FRAC_PI_2 + (i as f32 / steps as f32) * std::f32::consts::TAU;
        let a1 = -std::f32::consts::FRAC_PI_2 + ((i + 1) as f32 / steps as f32) * std::f32::consts::TAU;
        let p0 = rect.center() + Vec2::angled(a0) * 86.0;
        let p1 = rect.center() + Vec2::angled(a1) * 86.0;
        painter.line_segment([p0, p1], Stroke::new(10.0, CYAN));
    }
    painter.circle_filled(rect.center(), 70.0 + glow * 4.0, Color32::from_rgba_unmultiplied(62, 203, 255, 18));
    painter.text(rect.center(), egui::Align2::CENTER_CENTER, format!("{:.0}%", progress * 100.0), FontId::proportional(42.0), TEXT);
}

fn pill_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).color(TEXT).size(15.0))
            .fill(Color32::from_rgb(16, 28, 48))
            .stroke(Stroke::new(1.0, Color32::from_rgb(42, 64, 96)))
            .corner_radius(CornerRadius::same(12))
            .min_size(Vec2::new(0.0, 36.0)),
    )
}

fn glow_button(ui: &mut egui::Ui, label: &str, w: f32, h: f32, glow: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let painter = ui.painter();
    painter.rect_filled(rect.expand(6.0 + glow * 4.0), CornerRadius::same(16), Color32::from_rgba_unmultiplied(62, 203, 255, 30));
    painter.rect_filled(rect, CornerRadius::same(14), Color32::from_rgb(20, 120, 210));
    painter.text(rect.center(), egui::Align2::CENTER_CENTER, label, FontId::proportional(20.0), TEXT);
    response
}

fn chip(ui: &mut egui::Ui, text: &str) {
    Frame::NONE.fill(Color32::from_rgb(16, 32, 52)).stroke(Stroke::new(1.0, CYAN)).corner_radius(CornerRadius::same(12)).inner_margin(egui::Margin::symmetric(10, 4)).show(ui, |ui| {
        ui.label(RichText::new(text).color(CYAN).size(13.0));
    });
}

fn hardware_bar(ui: &mut egui::Ui, live: &Live) {
    let gpu = format!("{}  {}", live.temps.2, temp_short(live.temps.0));
    let cpu = format!("{}  {}", live.temps.3, temp_short(live.temps.1));
    let ram = format!("{:.0} GB RAM", live.temps.4);
    ui.vertical_centered(|ui| {
        ui.label(RichText::new(format!("{gpu}    |    {cpu}    |    {ram}")).color(TEXT).size(15.0));
    });
}

fn metric(ui: &mut egui::Ui, label: &str, value: &str, unit: &str) {
    ui.vertical_centered(|ui| {
        ui.label(RichText::new(label).color(MUTED).size(14.0));
        ui.label(RichText::new(value).color(TEXT).size(36.0).strong());
        ui.label(RichText::new(unit).color(MUTED).size(13.0));
    });
}

fn sparkline(ui: &mut egui::Ui, frames: &[f32]) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 140.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(10), PANEL);
    if frames.len() < 2 {
        return;
    }
    let step = (frames.len() / 240).max(1);
    let sampled: Vec<f32> = frames.iter().step_by(step).map(|ms| 1000.0 / ms.max(0.1)).collect();
    if sampled.len() < 2 {
        return;
    }
    let max = sampled.iter().cloned().fold(30.0, f32::max);
    let mut points = Vec::new();
    for (i, fps) in sampled.iter().enumerate() {
        let x = rect.left() + rect.width() * (i as f32 / (sampled.len() - 1) as f32);
        let y = rect.bottom() - 8.0 - (fps / max).clamp(0.0, 1.0) * (rect.height() - 16.0);
        points.push(Pos2::new(x, y));
    }
    painter.add(egui::Shape::line(points, Stroke::new(2.0, CYAN)));
}

fn toggle(ui: &mut egui::Ui, label: &str, value: &mut bool) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).color(TEXT).size(16.0));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let _ = ui.checkbox(value, "");
        });
    });
    ui.separator();
}

fn temp_text(value: Option<f64>, label: &str) -> String {
    match value {
        Some(v) => format!("{label} {v:.0} C"),
        None => format!("{label} N/A"),
    }
}

fn temp_short(value: Option<f64>) -> String {
    match value {
        Some(v) => format!("{v:.0} C"),
        None => "N/A".into(),
    }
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
    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf") {
        fonts.font_data.insert("segoe".into(), egui::FontData::from_owned(bytes).into());
        fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "segoe".into());
    }
    ctx.set_fonts(fonts);
    let mut style = (*ctx.style()).clone();
    style.visuals.dark_mode = true;
    style.visuals.panel_fill = BG;
    style.visuals.window_fill = BG;
    style.visuals.widgets.inactive.bg_fill = Color32::from_rgb(16, 28, 48);
    style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(24, 48, 78);
    style.visuals.widgets.active.bg_fill = Color32::from_rgb(20, 90, 160);
    style.visuals.widgets.inactive.corner_radius = CornerRadius::same(12);
    style.visuals.widgets.hovered.corner_radius = CornerRadius::same(12);
    style.visuals.widgets.active.corner_radius = CornerRadius::same(12);
    style.spacing.button_padding = Vec2::new(14.0, 8.0);
    ctx.set_style(style);
}

fn refresh_temps(live: &mut Live) {
    let report = live.report.clone().unwrap_or_else(engine::scan_pc);
    live.temps = (
        report.thermals.gpu_celsius,
        report.thermals.cpu_celsius,
        report.hardware.gpu_name.clone(),
        report.hardware.cpu_name.clone(),
        report.hardware.total_ram_gb,
    );
    if live.report.is_none() {
        live.report = Some(report);
    }
}

fn current_ram_mb() -> f32 {
    let pid = std::process::id();
    let output = crate::win::process::run("powershell", &format!("(Get-Process -Id {pid}).WorkingSet64"), 4000);
    output.trim().parse::<f64>().map(|v| (v / 1_048_576.0) as f32).unwrap_or(0.0)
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

fn report(ui: &mut egui::Ui, live: &mut Live) {
    ui.label(RichText::new("After-game report").color(TEXT).size(34.0).strong());
    ui.add_space(10.0);
    match crate::win::logger::load_last_report() {
        Some(session) => {
            ui.label(RichText::new(&session.game).color(CYAN).size(20.0));
            ui.label(RichText::new(crate::session::plain_summary(&session)).color(TEXT).size(16.0));
            ui.add_space(8.0);
            ui.label(RichText::new(format!("Stutter events: {}", session.stutter_count)).color(MUTED));
            if session.frame_source != "etw present" {
                ui.label(RichText::new("Frame times need a Windows trace session. Ping and system samples were still logged.").color(MUTED).size(13.0));
            }
            egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                for hitch in session.hitches.iter().take(12) {
                    ui.label(RichText::new(format!("{:.0} ms, {}", hitch.frame_ms, hitch.cause)).color(TEXT).size(15.0));
                    ui.label(RichText::new(&hitch.explanation).color(MUTED).size(13.0));
                    if let Some(fix) = &hitch.fix {
                        ui.label(RichText::new(fix).color(CYAN).size(13.0));
                    }
                    ui.add_space(6.0);
                }
            });
        }
        None => {
            ui.label(RichText::new("No game session is saved yet. Leave FPSTune in the tray while you play.").color(MUTED));
        }
    }
    if pill_button(ui, "Open Play tools").clicked() {
        live.screen = Screen::Play;
    }
}

fn play(ui: &mut egui::Ui, live: &mut Live) {
    ui.label(RichText::new("Play tools").color(TEXT).size(34.0).strong());
    ui.label(RichText::new("Logging stays light during a match. Fixes wait until the game closes.").color(MUTED).size(14.0));
    ui.add_space(8.0);
    egui::ScrollArea::vertical().max_height(470.0).show(ui, |ui| {
        ui.label(RichText::new("Stutter detective").color(CYAN).size(18.0));
        if let Some(session) = crate::win::logger::load_last_report() {
            ui.label(RichText::new(crate::session::plain_summary(&session)).color(TEXT));
            for hitch in session.hitches.iter().take(6) {
                ui.label(RichText::new(format!("{}: {}", hitch.cause, hitch.explanation)).color(MUTED).size(13.0));
            }
        } else {
            ui.label(RichText::new("No hitch log yet.").color(MUTED));
        }
        ui.add_space(10.0);
        ui.label(RichText::new("Per-game profiles").color(CYAN).size(18.0));
        for profile in crate::win::profiles::list() {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{}: {}", profile.title, profile.summary)).color(TEXT).size(14.0));
                if pill_button(ui, "Apply").clicked() {
                    live.play_note = crate::win::profiles::apply(profile.id).unwrap_or_else(|e| e);
                }
                if pill_button(ui, "Undo").clicked() {
                    live.play_note = crate::win::profiles::undo(profile.id).unwrap_or_else(|e| e);
                }
            });
        }
        ui.add_space(10.0);
        ui.label(RichText::new("Input lag check").color(CYAN).size(18.0));
        if pill_button(ui, "Check input lag").clicked() {
            live.play_note = crate::win::inputlag::check().summary;
        }
        if pill_button(ui, "Apply safe tweaks").clicked() {
            live.play_note = crate::win::inputlag::apply_safe().unwrap_or_else(|e| e);
        }
        if pill_button(ui, "Undo input tweaks").clicked() {
            live.play_note = crate::win::inputlag::undo().unwrap_or_else(|e| e);
        }
        ui.add_space(10.0);
        ui.label(RichText::new("Ping watch").color(CYAN).size(18.0));
        if let Some(session) = crate::win::pingwatch::last_session_network() {
            ui.label(RichText::new(format!("Last match ping spikes: {}, packet loss samples: {}", session.ping_spikes, session.packet_loss_count)).color(TEXT));
        }
        if pill_button(ui, "Test DNS resolvers").clicked() {
            let results = crate::win::pingwatch::benchmark_dns();
            live.play_note = crate::win::pingwatch::best_dns(&results)
                .map(|best| format!("Fastest DNS: {} ({}) at {:.0} ms", best.name, best.server, best.ms.unwrap_or(0.0)))
                .unwrap_or_else(|| "DNS tests did not return a time.".into());
        }
        if pill_button(ui, "Use fastest DNS").clicked() {
            let results = crate::win::pingwatch::benchmark_dns();
            live.play_note = crate::win::pingwatch::best_dns(&results)
                .map(|best| crate::win::pingwatch::apply_dns(&best.server).unwrap_or_else(|e| e))
                .unwrap_or_else(|| "No DNS result to apply.".into());
        }
        if pill_button(ui, "Undo DNS").clicked() {
            live.play_note = crate::win::pingwatch::undo_dns().unwrap_or_else(|e| e);
        }
        ui.add_space(10.0);
        ui.label(RichText::new("Driver watch").color(CYAN).size(18.0));
        if pill_button(ui, "Check GPU driver").clicked() {
            live.play_note = crate::win::drivers::check().summary;
        }
        if pill_button(ui, "Roll back driver").clicked() {
            live.play_note = crate::win::drivers::rollback().unwrap_or_else(|e| e);
        }
        ui.add_space(10.0);
        ui.label(RichText::new("Smart cleanup").color(CYAN).size(18.0));
        if pill_button(ui, "Find junk and old games").clicked() {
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
        if !live.status.is_empty() && live.screen == Screen::Play {
            ui.label(RichText::new(format!("Clean {}?", live.status)).color(TEXT));
            if pill_button(ui, "Tap to clean junk").clicked() {
                live.play_note = crate::win::cleanup::clean_junk(&live.status).unwrap_or_else(|e| e);
            }
            if pill_button(ui, "Undo junk clean").clicked() {
                live.play_note = crate::win::cleanup::undo_junk(&live.status).unwrap_or_else(|e| e);
            }
        }
        if let Some(path) = live.confirm_move.clone() {
            ui.label(RichText::new(format!("Move {path} to {}?", crate::win::cleanup::fastest_drive())).color(TEXT));
            if pill_button(ui, "Tap to move").clicked() {
                live.play_note = crate::win::cleanup::move_game(&path).unwrap_or_else(|e| e);
                live.confirm_move = None;
            }
        }
        if pill_button(ui, "Undo last move").clicked() {
            live.play_note = crate::win::cleanup::undo_move().unwrap_or_else(|e| e);
        }
        ui.add_space(10.0);
        ui.label(RichText::new("Weekly recap").color(CYAN).size(18.0));
        let recap = crate::win::recap::weekly();
        ui.label(RichText::new(&recap.summary).color(TEXT));
        if pill_button(ui, "Share to leaderboard").clicked() {
            let score = live.settings.last_after_score.unwrap_or(0);
            live.play_note = crate::win::recap::submit(score, recap.avg_fps).unwrap_or_else(|e| e);
        }
        if pill_button(ui, "Load leaderboard").clicked() {
            let rows = crate::win::recap::fetch();
            live.play_note = if rows.is_empty() {
                "Leaderboard is empty or offline.".into()
            } else {
                rows.iter().take(5).map(|r| format!("{} {:.0} FPS", r.display_name, r.avg_fps)).collect::<Vec<_>>().join(", ")
            };
        }
        if !live.play_note.is_empty() {
            ui.add_space(8.0);
            ui.label(RichText::new(&live.play_note).color(MUTED).size(13.0));
        }
    });
}

