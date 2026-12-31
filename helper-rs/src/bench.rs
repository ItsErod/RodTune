//! Repeatable before and after benchmark scoring.
//!
//! Combined score weights, also documented in the README:
//! GPU average FPS 40 percent, GPU 1 percent low 25 percent,
//! frame-time consistency 15 percent, CPU 10 percent, memory 10 percent.

use serde::{Deserialize, Serialize};

pub const GPU_SECONDS: f32 = 40.0;
pub const CPU_SECONDS: f32 = 10.0;
pub const MEMORY_SECONDS: f32 = 10.0;
pub const TOTAL_SECONDS: f32 = GPU_SECONDS + CPU_SECONDS + MEMORY_SECONDS;

pub const WEIGHT_GPU_AVG: f32 = 0.40;
pub const WEIGHT_GPU_LOW: f32 = 0.25;
pub const WEIGHT_CONSISTENCY: f32 = 0.15;
pub const WEIGHT_CPU: f32 = 0.10;
pub const WEIGHT_MEMORY: f32 = 0.10;

const REF_AVG_FPS: f32 = 120.0;
const REF_LOW_FPS: f32 = 80.0;
const REF_CPU_OPS: f32 = 70_000_000_000.0;
const REF_MEM_GBS: f32 = 18.0;
const REF_MEM_NS: f32 = 90.0;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct BenchResult {
    pub avg_fps: f32,
    pub one_percent_low: f32,
    pub consistency: f32,
    pub stutter_ms: f32,
    pub cpu_ops_per_sec: f32,
    pub memory_gb_s: f32,
    pub memory_latency_ns: f32,
    pub gpu_avg_score: i32,
    pub gpu_low_score: i32,
    pub consistency_score: i32,
    pub cpu_score: i32,
    pub memory_score: i32,
    pub score: i32,
    pub paused_for_game: bool,
    pub gpu_backend: String,
    pub duration_ms: u64,
    pub frame_times_ms: Vec<f32>,
}

pub fn percentile_low_fps(frame_times_ms: &[f32], percent: f32) -> f32 {
    if frame_times_ms.is_empty() {
        return 0.0;
    }
    let mut sorted = frame_times_ms.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let idx = (((sorted.len() as f32) * (1.0 - percent / 100.0)).floor() as usize).min(sorted.len() - 1);
    let worst = sorted[idx].max(0.001);
    1000.0 / worst
}

pub fn average_fps(frame_times_ms: &[f32]) -> f32 {
    if frame_times_ms.is_empty() {
        return 0.0;
    }
    let total: f32 = frame_times_ms.iter().sum();
    if total <= 0.0 {
        return 0.0;
    }
    (frame_times_ms.len() as f32) * 1000.0 / total
}

pub fn consistency_from_frames(frame_times_ms: &[f32]) -> (f32, f32) {
    if frame_times_ms.len() < 4 {
        return (0.0, 0.0);
    }
    let mut sorted = frame_times_ms.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let p50 = sorted[sorted.len() / 2].max(0.001);
    let p99 = sorted[((sorted.len() as f32) * 0.99).floor() as usize].max(p50);
    let stutter = (p99 - p50).max(0.0);
    let ratio = (stutter / p50).min(2.0);
    let consistency = (1.0 - ratio / 2.0).clamp(0.0, 1.0);
    (consistency, stutter)
}

fn scale(value: f32, reference: f32) -> i32 {
    if reference <= 0.0 {
        return 0;
    }
    ((value / reference) * 100.0).round().clamp(0.0, 100.0) as i32
}

pub fn finish(result: &mut BenchResult) {
    result.avg_fps = average_fps(&result.frame_times_ms);
    result.one_percent_low = percentile_low_fps(&result.frame_times_ms, 1.0);
    let (consistency, stutter) = consistency_from_frames(&result.frame_times_ms);
    result.consistency = consistency;
    result.stutter_ms = stutter;
    result.gpu_avg_score = scale(result.avg_fps, REF_AVG_FPS);
    result.gpu_low_score = scale(result.one_percent_low, REF_LOW_FPS);
    result.consistency_score = (consistency * 100.0).round() as i32;
    result.cpu_score = scale(result.cpu_ops_per_sec, REF_CPU_OPS);
    let bandwidth = scale(result.memory_gb_s, REF_MEM_GBS) as f32;
    let latency = if result.memory_latency_ns <= 0.0 {
        0.0
    } else {
        (REF_MEM_NS / result.memory_latency_ns * 100.0).clamp(0.0, 100.0)
    };
    result.memory_score = ((bandwidth * 0.6) + (latency * 0.4)).round() as i32;
    let combined = result.gpu_avg_score as f32 * WEIGHT_GPU_AVG
        + result.gpu_low_score as f32 * WEIGHT_GPU_LOW
        + result.consistency_score as f32 * WEIGHT_CONSISTENCY
        + result.cpu_score as f32 * WEIGHT_CPU
        + result.memory_score as f32 * WEIGHT_MEMORY;
    result.score = combined.round().clamp(0.0, 100.0) as i32;
}

pub fn run_cpu(seconds: f32, mut should_pause: impl FnMut() -> bool) -> (f32, bool) {
    let start = std::time::Instant::now();
    let budget = std::time::Duration::from_secs_f32(seconds.max(0.2));
    let mut ops = 0u64;
    let mut paused = false;
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    let mut last_pause_check = std::time::Instant::now() - std::time::Duration::from_secs(1);
    let mut pause_now = false;
    while start.elapsed() < budget {
        if last_pause_check.elapsed() >= std::time::Duration::from_millis(250) {
            pause_now = should_pause();
            last_pause_check = std::time::Instant::now();
        }
        if pause_now {
            paused = true;
            std::thread::sleep(std::time::Duration::from_millis(200));
            continue;
        }
        for _ in 0..4096 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            ops += 1;
        }
    }
    let elapsed = start.elapsed().as_secs_f32().max(0.001);
    let _ = state;
    (ops as f32 / elapsed, paused)
}

pub fn run_memory(seconds: f32, mut should_pause: impl FnMut() -> bool) -> (f32, f32, bool) {
    let bytes = 32 * 1024 * 1024;
    let mut src = vec![0u8; bytes];
    let mut dst = vec![0u8; bytes];
    for (i, slot) in src.iter_mut().enumerate() {
        *slot = (i % 251) as u8;
    }
    let start = std::time::Instant::now();
    let budget = std::time::Duration::from_secs_f32(seconds.max(0.2));
    let mut copied = 0u64;
    let mut paused = false;
    let mut last_pause_check = std::time::Instant::now() - std::time::Duration::from_secs(1);
    let mut pause_now = false;
    while start.elapsed() < budget / 2 {
        if last_pause_check.elapsed() >= std::time::Duration::from_millis(250) {
            pause_now = should_pause();
            last_pause_check = std::time::Instant::now();
        }
        if pause_now {
            paused = true;
            std::thread::sleep(std::time::Duration::from_millis(200));
            continue;
        }
        dst.copy_from_slice(&src);
        copied += bytes as u64;
        src[0] = dst[bytes - 1];
    }
    let bandwidth_elapsed = start.elapsed().as_secs_f32().max(0.001);
    let gb_s = (copied as f32 / bandwidth_elapsed) / 1_000_000_000.0;

    let hops = 8 << 20;
    let mut next = vec![0usize; hops];
    let mut idx = 0usize;
    for i in 0..hops {
        idx = idx.wrapping_mul(1_103_515_245).wrapping_add(12_345) % hops;
        next[i] = idx;
    }
    let mut cursor = 0usize;
    let mut walks = 0u64;
    let latency_start = std::time::Instant::now();
    while latency_start.elapsed() < budget / 2 {
        if last_pause_check.elapsed() >= std::time::Duration::from_millis(250) {
            pause_now = should_pause();
            last_pause_check = std::time::Instant::now();
        }
        if pause_now {
            paused = true;
            std::thread::sleep(std::time::Duration::from_millis(200));
            continue;
        }
        for _ in 0..4096 {
            cursor = next[cursor];
            walks += 1;
        }
    }
    let latency_elapsed = latency_start.elapsed().as_secs_f32().max(0.001);
    let latency_ns = (latency_elapsed * 1_000_000_000.0) / walks.max(1) as f32;
    let _ = cursor;
    (gb_s, latency_ns, paused)
}

pub fn fps_gain_percent(before: f32, after: f32) -> i32 {
    if before <= 0.0 {
        return 0;
    }
    (((after - before) / before) * 100.0).round() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weights_sum_to_one() {
        let sum = WEIGHT_GPU_AVG + WEIGHT_GPU_LOW + WEIGHT_CONSISTENCY + WEIGHT_CPU + WEIGHT_MEMORY;
        assert!((sum - 1.0).abs() < 0.0001);
        assert!((TOTAL_SECONDS - 60.0).abs() < 0.01);
    }

    #[test]
    fn one_percent_low_uses_slow_frames() {
        let mut frames = vec![8.0; 99];
        frames.push(20.0);
        let avg = average_fps(&frames);
        let low = percentile_low_fps(&frames, 1.0);
        assert!(avg > 100.0);
        assert!(low < avg);
        assert!((low - 50.0).abs() < 1.0);
    }

    #[test]
    fn combined_score_uses_documented_weights() {
        let mut result = BenchResult {
            frame_times_ms: vec![8.333; 120],
            cpu_ops_per_sec: REF_CPU_OPS,
            memory_gb_s: REF_MEM_GBS,
            memory_latency_ns: REF_MEM_NS,
            ..BenchResult::default()
        };
        finish(&mut result);
        assert!(result.avg_fps > 119.0 && result.avg_fps < 121.0);
        assert!(result.score >= 90);
        assert_eq!(fps_gain_percent(112.0, 138.0), 23);
    }

    #[test]
    fn cpu_and_memory_checks_return_positive_numbers() {
        let (cpu, paused) = run_cpu(0.2, || false);
        assert!(cpu > 0.0);
        assert!(!paused);
        let (gb, ns, paused) = run_memory(0.2, || false);
        assert!(gb > 0.0);
        assert!(ns > 0.0);
        assert!(!paused);
    }
}
