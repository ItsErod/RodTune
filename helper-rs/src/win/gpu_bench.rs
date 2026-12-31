#![cfg(windows)]

use crate::bench::{self, BenchResult};
use std::time::Instant;

pub fn run_full(mut progress: impl FnMut(f32, &str, f32), mut should_pause: impl FnMut() -> bool) -> BenchResult {
    let started = Instant::now();
    let mut result = BenchResult::default();
    progress(0.02, "Warming up the graphics test", 0.0);
    match render_scene(bench::GPU_SECONDS, &mut progress, &mut should_pause) {
        Ok((frames, backend, paused)) => {
            result.frame_times_ms = frames;
            result.gpu_backend = backend;
            result.paused_for_game = paused;
        }
        Err(err) => {
            result.gpu_backend = format!("unavailable: {err}");
        }
    }
    progress(0.70, "Running the CPU check", result.avg_fps);
    let (cpu, cpu_paused) = bench::run_cpu(bench::CPU_SECONDS, &mut should_pause);
    result.cpu_ops_per_sec = cpu;
    result.paused_for_game |= cpu_paused;
    progress(0.86, "Running the memory check", bench::average_fps(&result.frame_times_ms));
    let (gb, ns, mem_paused) = bench::run_memory(bench::MEMORY_SECONDS, &mut should_pause);
    result.memory_gb_s = gb;
    result.memory_latency_ns = ns;
    result.paused_for_game |= mem_paused;
    result.duration_ms = started.elapsed().as_millis() as u64;
    bench::finish(&mut result);
    progress(1.0, "Benchmark complete", result.avg_fps);
    result
}

fn render_scene(
    seconds: f32,
    progress: &mut impl FnMut(f32, &str, f32),
    should_pause: &mut impl FnMut() -> bool,
) -> Result<(Vec<f32>, String, bool), String> {
    pollster::block_on(render_scene_async(seconds, progress, should_pause))
}

async fn render_scene_async(
    seconds: f32,
    progress: &mut impl FnMut(f32, &str, f32),
    should_pause: &mut impl FnMut() -> bool,
) -> Result<(Vec<f32>, String, bool), String> {
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::DX12 | wgpu::Backends::VULKAN | wgpu::Backends::GL,
        ..Default::default()
    });
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: false,
        })
        .await
        .ok_or_else(|| "No graphics adapter was found.".to_string())?;
    let backend = format!("{:?}", adapter.get_info().backend);
    let (device, queue) = adapter
        .request_device(
            &wgpu::DeviceDescriptor {
                label: Some("fpstune-bench"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::downlevel_defaults(),
                memory_hints: wgpu::MemoryHints::Performance,
            },
            None,
        )
        .await
        .map_err(|e| e.to_string())?;

    let width = 1280u32;
    let height = 720u32;
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("bench-color"),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("bench-shader"),
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("bench-pipe"),
        layout: None,
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            buffers: &[],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            targets: &[Some(wgpu::ColorTargetState {
                format: wgpu::TextureFormat::Rgba8Unorm,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview: None,
        cache: None,
    });

    let mut frames = Vec::new();
    let mut paused = false;
    let budget = std::time::Duration::from_secs_f32(seconds);
    let mut active = std::time::Duration::ZERO;
    let mut last = Instant::now();
    while active < budget {
        if should_pause() {
            paused = true;
            last = Instant::now();
            std::thread::sleep(std::time::Duration::from_millis(200));
            continue;
        }
        let frame_start = Instant::now();
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("bench") });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("bench-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.02, g: 0.04, b: 0.08, a: 1.0 }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&pipeline);
            pass.draw(0..96, 0..48);
        }
        queue.submit(Some(encoder.finish()));
        device.poll(wgpu::Maintain::Wait);
        let now = Instant::now();
        let dt = now.duration_since(frame_start).as_secs_f32() * 1000.0;
        frames.push(dt.max(0.01));
        active += now.duration_since(last);
        last = now;
        let pct = 0.05 + 0.62 * (active.as_secs_f32() / seconds).min(1.0);
        let fps = if dt > 0.0 { 1000.0 / dt } else { 0.0 };
        progress(pct, "Rendering the fixed 3D scene", fps);
    }
    Ok((frames, backend, paused))
}

const SHADER: &str = r#"
struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) color: vec3<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vid: u32, @builtin(instance_index) iid: u32) -> VsOut {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 1.0, -1.0),
        vec2<f32>(-1.0,  1.0),
        vec2<f32>(-1.0,  1.0),
        vec2<f32>( 1.0, -1.0),
        vec2<f32>( 1.0,  1.0)
    );
    let gx = f32(iid % 8u) - 3.5;
    let gy = f32(iid / 8u) - 2.5;
    let t = f32(vid) * 0.017 + f32(iid) * 0.11;
    let spin = vec2<f32>(cos(t), sin(t));
    let local = corners[vid % 6u] * 0.12;
    let rotated = vec2<f32>(local.x * spin.x - local.y * spin.y, local.x * spin.y + local.y * spin.x);
    var out: VsOut;
    out.pos = vec4<f32>(rotated.x + gx * 0.22, rotated.y + gy * 0.28, 0.0, 1.0);
    out.color = vec3<f32>(0.15 + 0.1 * gx, 0.55, 0.95);
    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    return vec4<f32>(in.color, 1.0);
}
"#;
