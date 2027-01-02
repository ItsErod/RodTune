//! In-game session log, hitch causes, and the after-game summary.
//! The logger only records. It never applies fixes.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Sample {
    pub t_ms: u64,
    pub frame_ms: Option<f32>,
    pub ping_ms: Option<f32>,
    pub packet_loss: bool,
    pub cpu_percent: f32,
    pub other_cpu_percent: f32,
    pub disk_busy: bool,
    pub avail_ram_mb: f32,
    pub gpu_c: Option<f32>,
    pub cpu_c: Option<f32>,
    pub dpc_hint: bool,
    #[serde(default)]
    pub gpu_percent: f32,
    #[serde(default)]
    pub vram_used_mb: f32,
    #[serde(default)]
    pub vram_total_mb: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Hitch {
    pub t_ms: u64,
    pub frame_ms: f32,
    pub cause: String,
    pub explanation: String,
    pub fix: Option<String>,
    #[serde(default)]
    pub blame: String,
    #[serde(default)]
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SessionReport {
    pub game: String,
    pub started_utc: String,
    pub ended_utc: String,
    pub duration_s: u64,
    pub avg_fps: f32,
    pub one_percent_low: f32,
    pub stutter_count: u32,
    pub gpu_c: Option<f32>,
    pub cpu_c: Option<f32>,
    pub avg_ping_ms: Option<f32>,
    pub ping_spikes: u32,
    pub packet_loss_count: u32,
    pub frame_source: String,
    pub hitches: Vec<Hitch>,
    pub samples: Vec<Sample>,
}

pub fn is_hitch(frame_ms: f32, median_ms: f32) -> bool {
    if frame_ms <= 0.0 {
        return false;
    }
    let threshold = (median_ms * 2.0).max(median_ms + 8.0).max(33.0);
    frame_ms >= threshold
}

pub fn median_frame_ms(frames: &[f32]) -> f32 {
    if frames.is_empty() {
        return 16.7;
    }
    let mut sorted = frames.to_vec();
    let mid = sorted.len() / 2;
    sorted.select_nth_unstable_by(mid, |a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    sorted[mid].max(0.1)
}

pub fn classify_hitch(sample: &Sample, session_age_s: u64) -> Hitch {
    let frame_ms = sample.frame_ms.unwrap_or(0.0);
    let (cause, explanation, fix) = if sample.gpu_c.unwrap_or(0.0) >= 83.0 || sample.cpu_c.unwrap_or(0.0) >= 90.0 {
        (
            "thermal throttling",
            "The CPU or GPU was hot enough that clocks likely dropped, so a frame took longer.",
            Some("Clean dust, raise the fan curve, and keep the case intake clear."),
        )
    } else if sample.avail_ram_mb > 0.0 && sample.avail_ram_mb < 1024.0 {
        (
            "memory pressure",
            "Windows was short on free RAM, so the game waited while memory was shuffled.",
            Some("Close unused browsers before the next match. FPSTune never closes Discord or apps you use."),
        )
    } else if sample.disk_busy {
        (
            "disk I/O",
            "The disk was busy, often from a shader cache write, an update, or a background scan.",
            Some("Pause large downloads while you play. Shader caches settle after a few matches."),
        )
    } else if sample.other_cpu_percent >= 25.0 {
        (
            "background process CPU spike",
            "Another process took a large slice of CPU at the same moment as the hitch.",
            Some("Check the after-game report and close the heavy background app yourself if you do not need it."),
        )
    } else if sample.dpc_hint {
        (
            "driver or DPC latency",
            "A driver deferred procedure call ran long, which often points at network, audio, or GPU driver work.",
            Some("Update or roll back the GPU driver from Driver watch if this keeps happening."),
        )
    } else if session_age_s < 180 {
        (
            "shader compile",
            "The hitch landed early in the session, which is the usual window for shader compiling.",
            Some("Play the same map once so the cache can finish. Later sessions should hitch less."),
        )
    } else {
        (
            "frame time spike",
            "A frame took much longer than the recent median. The nearby samples did not name a clearer cause.",
            None,
        )
    };
    let (blame, reason) = blame_hitch(sample, None);
    Hitch {
        t_ms: sample.t_ms,
        frame_ms,
        cause: cause.into(),
        explanation: explanation.into(),
        fix: fix.map(|s| s.into()),
        blame,
        reason,
    }
}

pub fn blame_hitch(sample: &Sample, prev_ping_ms: Option<f32>) -> (String, String) {
    let jitter = match (prev_ping_ms, sample.ping_ms) {
        (Some(prev), Some(now)) => (now - prev).abs() >= 40.0,
        _ => false,
    };
    let ping_spike = sample.ping_ms.unwrap_or(0.0) >= 120.0 || sample.packet_loss || jitter;
    if let Some(reason) = pc_pressure_reason(sample) {
        return ("pc".into(), reason);
    }
    if ping_spike {
        let reason = if sample.packet_loss {
            "Packet loss showed up on the local network path.".into()
        } else if jitter {
            format!("Ping jumped by {:.0} ms, which is local network jitter.", (sample.ping_ms.unwrap_or(0.0) - prev_ping_ms.unwrap_or(0.0)).abs())
        } else {
            format!("Ping hit {:.0} ms.", sample.ping_ms.unwrap_or(0.0))
        };
        return ("network".into(), reason);
    }
    if sample.frame_ms.unwrap_or(0.0) >= 33.0 && sample.ping_ms.is_some() {
        return (
            "server".into(),
            "Frame time spiked while the PC and local network looked fine, which usually means the game server was late.".into(),
        );
    }
    ("unknown".into(), "A hitch landed, but the nearby samples did not name the PC, the network, or the game server.".into())
}

fn pc_pressure_reason(sample: &Sample) -> Option<String> {
    let vram_full = sample.vram_total_mb > 0.0 && sample.vram_used_mb / sample.vram_total_mb >= 0.95;
    if sample.gpu_percent >= 97.0 && vram_full {
        return Some(format!("GPU hit {:.0}% and VRAM was full.", sample.gpu_percent));
    }
    if sample.gpu_c.unwrap_or(0.0) >= 83.0 {
        return Some(format!("GPU hit {:.0} C, hot enough that clocks likely dropped.", sample.gpu_c.unwrap_or(0.0)));
    }
    if sample.cpu_c.unwrap_or(0.0) >= 90.0 {
        return Some(format!("CPU hit {:.0} C, hot enough that clocks likely dropped.", sample.cpu_c.unwrap_or(0.0)));
    }
    if sample.avail_ram_mb > 0.0 && sample.avail_ram_mb < 1024.0 {
        return Some("Free RAM dropped under 1 GB.".into());
    }
    if sample.disk_busy {
        return Some("The disk was busy while the frame stalled.".into());
    }
    if sample.cpu_percent >= 92.0 {
        return Some(format!("CPU hit {:.0}%.", sample.cpu_percent));
    }
    if sample.other_cpu_percent >= 25.0 {
        return Some("Another process took a large slice of CPU.".into());
    }
    if sample.gpu_percent >= 97.0 {
        return Some(format!("GPU hit {:.0}%.", sample.gpu_percent));
    }
    if sample.dpc_hint {
        return Some("Driver or disk latency ran long on this PC.".into());
    }
    None
}

pub fn summarize(game: &str, started_utc: &str, ended_utc: &str, frame_source: &str, samples: Vec<Sample>) -> SessionReport {
    summarize_with_frames(game, started_utc, ended_utc, frame_source, samples, &[])
}

pub fn summarize_with_frames(
    game: &str,
    started_utc: &str,
    ended_utc: &str,
    frame_source: &str,
    samples: Vec<Sample>,
    frames_in: &[f32],
) -> SessionReport {
    let frames: Vec<f32> = if frames_in.is_empty() {
        samples.iter().filter_map(|s| s.frame_ms).filter(|v| *v > 0.0).collect()
    } else {
        frames_in.iter().copied().filter(|v| *v > 0.0).collect()
    };
    let median = median_frame_ms(&frames);
    let mut hitches = Vec::new();
    let mut prev_ping: Option<f32> = None;
    for sample in &samples {
        let frame_hitch = sample.frame_ms.map(|frame| is_hitch(frame, median)).unwrap_or(false);
        let network_hitch = sample.ping_ms.unwrap_or(0.0) >= 120.0 || sample.packet_loss || match (prev_ping, sample.ping_ms) {
            (Some(prev), Some(now)) => (now - prev).abs() >= 40.0,
            _ => false,
        };
        if frame_hitch || (sample.frame_ms.is_none() && network_hitch) {
            let mut hitch = classify_hitch(sample, sample.t_ms / 1000);
            let (blame, reason) = blame_hitch(sample, prev_ping);
            hitch.blame = blame;
            hitch.reason = reason;
            if !frame_hitch {
                hitch.cause = if sample.packet_loss { "packet loss".into() } else { "ping spike".into() };
                hitch.explanation = "Network delay jumped during the match. This is logged only. FPSTune does not change the game while it is open.".into();
                hitch.fix = Some("Run Ping watch after the game and pick the fastest DNS if lookups are slow.".into());
            }
            hitches.push(hitch);
        }
        if sample.ping_ms.is_some() {
            prev_ping = sample.ping_ms;
        }
    }
    let avg_fps = if frames.is_empty() {
        0.0
    } else {
        let total: f32 = frames.iter().sum();
        (frames.len() as f32) * 1000.0 / total.max(0.1)
    };
    let one_percent_low = crate::bench::percentile_low_fps(&frames, 1.0);
    let pings: Vec<f32> = samples.iter().filter_map(|s| s.ping_ms).collect();
    let avg_ping = if pings.is_empty() { None } else { Some(pings.iter().sum::<f32>() / pings.len() as f32) };
    let gpu_c = samples.iter().filter_map(|s| s.gpu_c).last();
    let cpu_c = samples.iter().filter_map(|s| s.cpu_c).last();
    let duration_s = samples.last().map(|s| s.t_ms / 1000).unwrap_or(0);
    SessionReport {
        game: game.into(),
        started_utc: started_utc.into(),
        ended_utc: ended_utc.into(),
        duration_s,
        avg_fps,
        one_percent_low,
        stutter_count: hitches.len() as u32,
        gpu_c,
        cpu_c,
        avg_ping_ms: avg_ping,
        ping_spikes: samples.iter().filter(|s| s.ping_ms.unwrap_or(0.0) >= 120.0).count() as u32,
        packet_loss_count: samples.iter().filter(|s| s.packet_loss).count() as u32,
        frame_source: frame_source.into(),
        hitches,
        samples,
    }
}

pub fn plain_summary(report: &SessionReport) -> String {
    let fps = if report.avg_fps > 0.0 {
        format!("{:.0} FPS average, {:.0} FPS 1 percent low", report.avg_fps, report.one_percent_low)
    } else {
        "Frame times were not available for this session".into()
    };
    let temps = match (report.gpu_c, report.cpu_c) {
        (Some(g), Some(c)) => format!("GPU {g:.0} C, CPU {c:.0} C"),
        (Some(g), None) => format!("GPU {g:.0} C"),
        (None, Some(c)) => format!("CPU {c:.0} C"),
        _ => "Temps were not available".into(),
    };
    let ping = report.avg_ping_ms.map(|p| {
        if p < 10.0 { format!("ping {p:.1} ms") } else { format!("ping {p:.0} ms") }
    }).unwrap_or_else(|| "ping not sampled".into());
    format!("{fps}. {} stutter events. {temps}. {ping}.", report.stutter_count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hitch_needs_a_clear_spike() {
        assert!(!is_hitch(16.0, 16.0));
        assert!(is_hitch(40.0, 16.0));
    }

    #[test]
    fn thermal_cause_wins() {
        let sample = Sample {
            t_ms: 5000,
            frame_ms: Some(48.0),
            gpu_c: Some(86.0),
            ..Sample::default()
        };
        let hitch = classify_hitch(&sample, 5);
        assert_eq!(hitch.cause, "thermal throttling");
        assert!(hitch.explanation.contains("hot"));
    }

    #[test]
    fn early_hitch_without_other_signals_is_shader_compile() {
        let sample = Sample { t_ms: 20_000, frame_ms: Some(50.0), avail_ram_mb: 8000.0, ..Sample::default() };
        assert_eq!(classify_hitch(&sample, 20).cause, "shader compile");
    }

    #[test]
    fn summary_counts_stutters_and_keeps_celsius() {
        let samples = vec![
            Sample { t_ms: 0, frame_ms: Some(16.0), gpu_c: Some(70.0), ping_ms: Some(20.0), avail_ram_mb: 8000.0, ..Sample::default() },
            Sample { t_ms: 1000, frame_ms: Some(16.5), gpu_c: Some(71.0), ping_ms: Some(22.0), avail_ram_mb: 8000.0, ..Sample::default() },
            Sample { t_ms: 2000, frame_ms: Some(55.0), gpu_c: Some(72.0), ping_ms: Some(21.0), avail_ram_mb: 8000.0, disk_busy: true, ..Sample::default() },
        ];
        let report = summarize("cs2", "start", "end", "etw", samples);
        assert!(report.avg_fps > 0.0);
        assert_eq!(report.stutter_count, 1);
        assert_eq!(report.hitches[0].cause, "disk I/O");
        assert_eq!(report.hitches[0].blame, "pc");
        assert_eq!(report.gpu_c, Some(72.0));
        assert!(plain_summary(&report).contains(" C"));
        assert!(plain_summary(&report).contains("ping"));
    }

    #[test]
    fn blame_marks_gpu_and_full_vram_as_pc() {
        let sample = Sample {
            frame_ms: Some(48.0),
            gpu_percent: 99.0,
            vram_used_mb: 7800.0,
            vram_total_mb: 8000.0,
            ping_ms: Some(20.0),
            avail_ram_mb: 8000.0,
            ..Sample::default()
        };
        let (blame, reason) = blame_hitch(&sample, Some(18.0));
        assert_eq!(blame, "pc");
        assert!(reason.contains("VRAM was full"));
    }

    #[test]
    fn blame_marks_ping_spike_as_network_when_pc_is_fine() {
        let sample = Sample {
            frame_ms: Some(40.0),
            ping_ms: Some(160.0),
            avail_ram_mb: 8000.0,
            gpu_percent: 70.0,
            cpu_percent: 40.0,
            ..Sample::default()
        };
        let (blame, reason) = blame_hitch(&sample, Some(22.0));
        assert_eq!(blame, "network");
        assert!(reason.to_ascii_lowercase().contains("ping"));
    }

    #[test]
    fn blame_marks_clean_local_hitch_as_server() {
        let sample = Sample {
            frame_ms: Some(50.0),
            ping_ms: Some(24.0),
            avail_ram_mb: 8000.0,
            gpu_percent: 72.0,
            cpu_percent: 45.0,
            ..Sample::default()
        };
        let (blame, _) = blame_hitch(&sample, Some(22.0));
        assert_eq!(blame, "server");
    }

    #[test]
    fn blame_stays_unknown_without_ping_or_pressure() {
        let sample = Sample {
            frame_ms: Some(50.0),
            avail_ram_mb: 8000.0,
            ..Sample::default()
        };
        assert_eq!(blame_hitch(&sample, None).0, "unknown");
    }
}
