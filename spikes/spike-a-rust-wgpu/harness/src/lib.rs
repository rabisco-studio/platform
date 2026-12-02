//! Spike (a): mede composição de camadas e stamping de dabs com wgpu (experimento, nunca produção).
//! A mesma lógica roda no desktop (binário `spike-a`) e no navegador (WASM, função `run_web`).

use std::borrow::Cow;

use bytemuck::{Pod, Zeroable};
use serde_json::json;

pub async fn list(instance: &wgpu::Instance) -> Vec<String> {
    instance.enumerate_adapters(wgpu::Backends::all()).await.iter().map(|a| format!("{:?}", a.get_info())).collect()
}

const FILL_WGSL: &str = r#"
struct P { layer: u32, size: u32, _a: u32, _b: u32 };
@group(0) @binding(0) var<uniform> p: P;
@group(0) @binding(1) var dst: texture_storage_2d<FMT, write>;
@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) g: vec3<u32>) {
    if (g.x >= p.size || g.y >= p.size) { return; }
    let u = f32(g.x) / f32(p.size);
    let v = f32(g.y) / f32(p.size);
    let h = f32(p.layer) * 0.2137;
    let a = 0.35 + 0.15 * sin(h * 7.0 + u * 20.0);
    let rgb = vec3<f32>(0.5 + 0.5 * sin(h + u * 6.0), 0.5 + 0.5 * sin(h * 1.7 + v * 6.0), 0.5 + 0.5 * sin(h * 2.3 + (u + v) * 4.0));
    textureStore(dst, vec2<i32>(g.xy), vec4<f32>(rgb * a, a));
}
"#;

const DAB_WGSL: &str = r#"
struct Dab { x: f32, y: f32, r: f32, a: f32 };
struct P { count: u32, size: u32, _a: u32, _b: u32 };
@group(0) @binding(0) var<uniform> p: P;
@group(0) @binding(1) var<storage, read> dabs: array<Dab>;
@group(0) @binding(2) var dst: texture_storage_2d<FMT, write>;
@compute @workgroup_size(16, 16)
fn main(@builtin(workgroup_id) w: vec3<u32>, @builtin(local_invocation_id) l: vec3<u32>) {
    if (w.x >= p.count) { return; }
    let d = dabs[w.x];
    for (var iy = 0u; iy < 4u; iy = iy + 1u) {
        for (var ix = 0u; ix < 4u; ix = ix + 1u) {
            let ox = l.x * 4u + ix;
            let oy = l.y * 4u + iy;
            let dx = f32(ox) - 32.0;
            let dy = f32(oy) - 32.0;
            let k = clamp(1.0 - sqrt(dx * dx + dy * dy) / d.r, 0.0, 1.0) * d.a;
            let px = i32(d.x) + i32(ox) - 32;
            let py = i32(d.y) + i32(oy) - 32;
            if (px >= 0 && py >= 0 && px < i32(p.size) && py < i32(p.size) && k > 0.0) {
                textureStore(dst, vec2<i32>(px, py), vec4<f32>(0.9 * k, 0.2 * k, 0.1 * k, k));
            }
        }
    }
}
"#;

const DRAW_WGSL: &str = r#"
struct V { pan: vec2<f32>, zoom: f32, aspect: f32 };
@group(0) @binding(0) var<uniform> v: V;
@group(0) @binding(1) var tex: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;
struct O { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex
fn vs(@builtin(vertex_index) i: u32) -> O {
    var p = array<vec2<f32>, 3>(vec2<f32>(-1.0, -1.0), vec2<f32>(3.0, -1.0), vec2<f32>(-1.0, 3.0));
    var o: O;
    let q = p[i];
    o.pos = vec4<f32>(q, 0.0, 1.0);
    let n = (q * 0.5 + vec2<f32>(0.5, 0.5));
    o.uv = v.pan + (n - vec2<f32>(0.5, 0.5)) * vec2<f32>(v.aspect, 1.0) / v.zoom + vec2<f32>(0.5, 0.5);
    return o;
}
@fragment
fn fs(i: O) -> @location(0) vec4<f32> {
    return textureSample(tex, samp, i.uv);
}
"#;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct FillParams { layer: u32, size: u32, a: u32, b: u32 }

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct DabParams { count: u32, size: u32, a: u32, b: u32 }

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Dab { x: f32, y: f32, r: f32, a: f32 }

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct View { pan: [f32; 2], zoom: f32, aspect: f32 }

#[derive(Clone, Debug)]
pub struct Config {
    pub backend: String,
    pub format16: bool,
    pub layers: u32,
    pub size: u32,
    pub frames: usize,
    pub scenario: String,
    pub view: (u32, u32),
    pub dabs: u32,
    pub mips: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config { backend: "all".into(), format16: false, layers: 30, size: 4096, frames: 600, scenario: "both".into(), view: (1920, 1080), dabs: 200, mips: false }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn now_ms() -> f64 {
    use std::sync::OnceLock;
    use std::time::Instant;
    static T0: OnceLock<Instant> = OnceLock::new();
    T0.get_or_init(Instant::now).elapsed().as_secs_f64() * 1000.0
}

#[cfg(target_arch = "wasm32")]
fn now_ms() -> f64 {
    web_sys::window().and_then(|w| w.performance()).map(|p| p.now()).unwrap_or(0.0)
}

fn backends_of(s: &str) -> wgpu::Backends {
    match s {
        "dx12" => wgpu::Backends::DX12,
        "vulkan" => wgpu::Backends::VULKAN,
        "metal" => wgpu::Backends::METAL,
        _ => wgpu::Backends::all(),
    }
}

fn pct(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() { return 0.0; }
    sorted[((sorted.len() as f64 - 1.0) * p).round() as usize]
}

fn stats(mut ms: Vec<f64>) -> serde_json::Value {
    ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mean = ms.iter().sum::<f64>() / ms.len().max(1) as f64;
    json!({ "frames": ms.len(), "mean_ms": mean, "p50_ms": pct(&ms, 0.5), "p95_ms": pct(&ms, 0.95), "p99_ms": pct(&ms, 0.99), "max_ms": ms.last().copied().unwrap_or(0.0) })
}

async fn wait_gpu(device: &wgpu::Device, queue: &wgpu::Queue) -> Result<(), String> {
    let (tx, rx) = futures_channel::oneshot::channel::<()>();
    queue.on_submitted_work_done(move || { let _ = tx.send(()); });
    #[cfg(not(target_arch = "wasm32"))]
    device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| format!("poll: {e:?}"))?;
    #[cfg(target_arch = "wasm32")]
    let _ = device;
    rx.await.map_err(|_| "canal fechado".to_string())
}

pub async fn run(cfg: &Config) -> Result<serde_json::Value, String> {
    let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
    #[cfg(not(target_arch = "wasm32"))]
    {
        desc.backends = backends_of(&cfg.backend);
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = backends_of(&cfg.backend);
        let _ = &mut desc;
    }
    let instance = wgpu::Instance::new(desc);
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, force_fallback_adapter: false, compatible_surface: None, ..Default::default() })
        .await
        .map_err(|e| format!("sem adaptador: {e}"))?;
    let info = adapter.get_info();
    let limits = adapter.limits();
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor { label: Some("spike-a"), required_features: wgpu::Features::empty(), required_limits: limits.clone(), ..Default::default() })
        .await
        .map_err(|e| format!("sem dispositivo: {e}"))?;

    let (tex_fmt, fmt_name, wgsl_fmt, bytes_px) = if cfg.format16 {
        (wgpu::TextureFormat::Rgba16Float, "rgba16float", "rgba16float", 8u64)
    } else {
        (wgpu::TextureFormat::Rgba8Unorm, "rgba8unorm", "rgba8unorm", 4u64)
    };
    let size = cfg.size;
    let mip_count = if cfg.mips { 32 - size.leading_zeros() } else { 1 };
    let mut layer_bytes = 0u64;
    for l in 0..mip_count { let s = (size >> l).max(1) as u64; layer_bytes += s * s * bytes_px; }
    let total_bytes = layer_bytes * cfg.layers as u64;

    let t_alloc = now_ms();
    let mut layers = Vec::new();
    for i in 0..cfg.layers {
        layers.push(device.create_texture(&wgpu::TextureDescriptor {
            label: Some(&format!("layer{i}")),
            size: wgpu::Extent3d { width: size, height: size, depth_or_array_layers: 1 },
            mip_level_count: mip_count, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: tex_fmt,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::STORAGE_BINDING, view_formats: &[],
        }));
    }

    let fill_src = FILL_WGSL.replace("FMT", wgsl_fmt);
    let fill_mod = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("fill"), source: wgpu::ShaderSource::Wgsl(Cow::Owned(fill_src)) });
    let fill_pipe = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: Some("fill"), layout: None, module: &fill_mod, entry_point: Some("main"), compilation_options: Default::default(), cache: None });
    let fill_bgl = fill_pipe.get_bind_group_layout(0);
    for (i, t) in layers.iter().enumerate() {
        for l in 0..mip_count {
            let lvl_size = (size >> l).max(1);
            let ub = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: 16, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
            queue.write_buffer(&ub, 0, bytemuck::bytes_of(&FillParams { layer: i as u32, size: lvl_size, a: 0, b: 0 }));
            let view = t.create_view(&wgpu::TextureViewDescriptor { base_mip_level: l, mip_level_count: Some(1), ..Default::default() });
            let bg = device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &fill_bgl, entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: ub.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&view) },
            ] });
            let mut enc = device.create_command_encoder(&Default::default());
            {
                let mut pass = enc.begin_compute_pass(&Default::default());
                pass.set_pipeline(&fill_pipe);
                pass.set_bind_group(0, &bg, &[]);
                pass.dispatch_workgroups(lvl_size.div_ceil(8), lvl_size.div_ceil(8), 1);
            }
            queue.submit(Some(enc.finish()));
        }
        wait_gpu(&device, &queue).await?;
    }
    let alloc_fill_s = (now_ms() - t_alloc) / 1000.0;

    let draw_mod = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("draw"), source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(DRAW_WGSL)) });
    let blend_c = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha, operation: wgpu::BlendOperation::Add };
    let draw_pipe = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("draw"), layout: None,
        vertex: wgpu::VertexState { module: &draw_mod, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
        fragment: Some(wgpu::FragmentState { module: &draw_mod, entry_point: Some("fs"), compilation_options: Default::default(), targets: &[Some(wgpu::ColorTargetState { format: tex_fmt, blend: Some(wgpu::BlendState { color: blend_c, alpha: blend_c }), write_mask: wgpu::ColorWrites::ALL })] }),
        primitive: wgpu::PrimitiveState::default(), depth_stencil: None, multisample: wgpu::MultisampleState::default(), multiview_mask: None, cache: None,
    });
    let draw_bgl = draw_pipe.get_bind_group_layout(0);
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: if cfg.mips { wgpu::MipmapFilterMode::Linear } else { wgpu::MipmapFilterMode::Nearest },
        address_mode_u: wgpu::AddressMode::ClampToEdge, address_mode_v: wgpu::AddressMode::ClampToEdge, ..Default::default()
    });
    let view_ub = device.create_buffer(&wgpu::BufferDescriptor { label: Some("view"), size: 16, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
    let ident_ub = device.create_buffer(&wgpu::BufferDescriptor { label: Some("ident"), size: 16, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
    queue.write_buffer(&ident_ub, 0, bytemuck::bytes_of(&View { pan: [0.5, 0.5], zoom: 1.0, aspect: 1.0 }));
    let make_bg = |ub: &wgpu::Buffer, t: &wgpu::Texture| {
        let view = t.create_view(&Default::default());
        device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &draw_bgl, entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: ub.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&view) },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&sampler) },
        ] })
    };
    let bind_groups: Vec<_> = layers.iter().map(|t| make_bg(&view_ub, t)).collect();
    let ident_groups: Vec<_> = layers.iter().map(|t| make_bg(&ident_ub, t)).collect();

    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("target"), size: wgpu::Extent3d { width: cfg.view.0, height: cfg.view.1, depth_or_array_layers: 1 },
        mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: tex_fmt,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC, view_formats: &[],
    });
    let target_view = target.create_view(&Default::default());

    // Cache de composição de grupo (cenário "cache"): camadas 0..n-2 pré-compostas em resolução do documento.
    let want_cache = cfg.scenario == "cache" || cfg.scenario == "all";
    let mut cache_bg = None;
    let mut cache_bytes = 0u64;
    let mut cache_build_ms: Vec<f64> = Vec::new();
    if want_cache && cfg.layers > 2 {
        let cache_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("cache"), size: wgpu::Extent3d { width: size, height: size, depth_or_array_layers: 1 },
            mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: tex_fmt,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING, view_formats: &[],
        });
        cache_bytes = (size as u64) * (size as u64) * bytes_px;
        let cview = cache_tex.create_view(&Default::default());
        for _ in 0..6 {
            let t0 = now_ms();
            let mut enc = device.create_command_encoder(&Default::default());
            {
                let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("cache-build"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &cview, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store } })],
                    depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None, multiview_mask: None,
                });
                pass.set_pipeline(&draw_pipe);
                for bg in ident_groups.iter().take(layers.len() - 2) { pass.set_bind_group(0, bg, &[]); pass.draw(0..3, 0..1); }
            }
            queue.submit(Some(enc.finish()));
            wait_gpu(&device, &queue).await?;
            cache_build_ms.push(now_ms() - t0);
        }
        let mut enc = device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("cache"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &cview, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store } })],
                depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None, multiview_mask: None,
            });
            pass.set_pipeline(&draw_pipe);
            for bg in ident_groups.iter().take(layers.len() - 2) { pass.set_bind_group(0, bg, &[]); pass.draw(0..3, 0..1); }
        }
        queue.submit(Some(enc.finish()));
        wait_gpu(&device, &queue).await?;
        cache_bg = Some(make_bg(&view_ub, &cache_tex));
        std::mem::forget(cache_tex);
    }

    let dab_src = DAB_WGSL.replace("FMT", wgsl_fmt);
    let dab_mod = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("dab"), source: wgpu::ShaderSource::Wgsl(Cow::Owned(dab_src)) });
    let dab_pipe = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: Some("dab"), layout: None, module: &dab_mod, entry_point: Some("main"), compilation_options: Default::default(), cache: None });
    let dab_bgl = dab_pipe.get_bind_group_layout(0);
    let dab_ub = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: 16, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
    let dab_buf = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (cfg.dabs.max(1) as u64) * 16, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
    let paint_view = layers[0].create_view(&wgpu::TextureViewDescriptor { base_mip_level: 0, mip_level_count: Some(1), ..Default::default() });
    let dab_bg = device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &dab_bgl, entries: &[
        wgpu::BindGroupEntry { binding: 0, resource: dab_ub.as_entire_binding() },
        wgpu::BindGroupEntry { binding: 1, resource: dab_buf.as_entire_binding() },
        wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&paint_view) },
    ] });

    let aspect = cfg.view.0 as f32 / cfg.view.1 as f32;
    let n_layers = bind_groups.len();
    let mut results = serde_json::Map::new();
    for mode in ["pan", "paint", "cache"] {
        let selected = match mode { "pan" => cfg.scenario == "pan" || cfg.scenario == "both" || cfg.scenario == "all",
            "paint" => cfg.scenario == "paint" || cfg.scenario == "both" || cfg.scenario == "all",
            _ => cache_bg.is_some() };
        if !selected { continue; }
        let mut ms = Vec::new();
        for i in 0..(30 + cfg.frames) {
            let t = i as f32 * 0.016;
            let start = now_ms();
            let zoom = 1.0 + 1.5 * (0.5 + 0.5 * (t * 0.7).sin());
            let view = View { pan: [0.5 + 0.2 * (t * 0.5).sin(), 0.5 + 0.2 * (t * 0.31).cos()], zoom, aspect };
            queue.write_buffer(&view_ub, 0, bytemuck::bytes_of(&view));
            let mut enc = device.create_command_encoder(&Default::default());
            if mode == "paint" {
                let dabs: Vec<Dab> = (0..cfg.dabs).map(|k| {
                    let f = k as f32 / cfg.dabs as f32;
                    Dab { x: 2048.0 + 800.0 * (t * 2.0 + f * 6.28).cos(), y: 2048.0 + 800.0 * (t * 1.3 + f * 6.28).sin(), r: 30.0, a: 0.6 }
                }).collect();
                queue.write_buffer(&dab_buf, 0, bytemuck::cast_slice(&dabs));
                queue.write_buffer(&dab_ub, 0, bytemuck::bytes_of(&DabParams { count: cfg.dabs, size, a: 0, b: 0 }));
                let mut pass = enc.begin_compute_pass(&Default::default());
                pass.set_pipeline(&dab_pipe);
                pass.set_bind_group(0, &dab_bg, &[]);
                pass.dispatch_workgroups(cfg.dabs, 1, 1);
            }
            {
                let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("frame"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &target_view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store } })],
                    depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None, multiview_mask: None,
                });
                pass.set_pipeline(&draw_pipe);
                if mode == "cache" {
                    pass.set_bind_group(0, cache_bg.as_ref().unwrap(), &[]);
                    pass.draw(0..3, 0..1);
                    for bg in &bind_groups[n_layers - 2..] { pass.set_bind_group(0, bg, &[]); pass.draw(0..3, 0..1); }
                } else {
                    for bg in &bind_groups { pass.set_bind_group(0, bg, &[]); pass.draw(0..3, 0..1); }
                }
            }
            queue.submit(Some(enc.finish()));
            wait_gpu(&device, &queue).await?;
            let dt = now_ms() - start;
            if i >= 30 { ms.push(dt); }
        }
        let key = match mode { "pan" => "pan_zoom", "paint" => "pan_zoom_e_dabs", _ => "cache_de_grupo_e_2_camadas_vivas" };
        results.insert(key.into(), stats(ms));
    }
    Ok(json!({
        "adaptador": { "nome": info.name, "backend": format!("{:?}", info.backend), "tipo": format!("{:?}", info.device_type), "driver": info.driver, "driver_info": info.driver_info },
        "limites": { "max_texture_dimension_2d": limits.max_texture_dimension_2d },
        "config": { "formato": fmt_name, "camadas": cfg.layers, "lado_px": size, "mips": cfg.mips, "viewport": [cfg.view.0, cfg.view.1], "dabs_por_quadro": cfg.dabs, "quadros": cfg.frames, "cenario": cfg.scenario },
        "memoria_camadas_mib": total_bytes as f64 / 1048576.0,
        "memoria_cache_mib": cache_bytes as f64 / 1048576.0,
        "reconstrucao_do_cache_ms": cache_build_ms,
        "tempo_alocar_e_preencher_s": alloc_fill_s,
        "resultados": results,
    }))
}

#[cfg(target_arch = "wasm32")]
mod web {
    use super::*;
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    pub async fn run_web(layers: u32, size: u32, frames: u32, format16: bool, scenario: String, mips: bool) -> Result<String, JsValue> {
        console_error_panic_hook::set_once();
        let cfg = Config { layers, size, frames: frames as usize, format16, scenario, mips, view: (1920, 1080), ..Default::default() };
        match run(&cfg).await {
            Ok(v) => Ok(serde_json::to_string(&v).unwrap()),
            Err(e) => Err(JsValue::from_str(&e)),
        }
    }
}
