//! Monitor-Ausgänge: Luma-Key (Grafik auf Wunschfarbe).
//!
//! Bildsynchron:
//! * In jedem Takt wird genau EIN Bild vom Renderer geholt und EINMAL auf die GPU geladen.
//! * Alle Ausgänge werden im selben Durchgang aus dieser einen Textur gerechnet (Shader) –
//!   kein Fenster rechnet selbst, keine Seite, kein CSS, kein JavaScript je Fenster.
//! * Alle Fenster holen erst ihr Zielbild, dann wird alles mit einem Submit gezeichnet und alle werden
//!   direkt hintereinander präsentiert. Jedes Fenster zeigt in jedem Takt dieselbe Bildnummer.
//! * Takt des Monitors: Die Seite zeichnet nicht nach eigener Uhr, sondern genau dann, wenn die Ausgabe es
//!   anstößt (Renderer mit Takt von außen) – alle `pace` Bildwiederholungen ein Bild, so nah an 60 fps wie
//!   möglich (120 Hz: jedes 2., 60 Hz/50 Hz: jedes). Jedes Bild steht gleich lange, keine Drift zwischen zwei
//!   Uhren. Ein Bild wartet höchstens einen Bildabstand.
//!   Zum Vergleich mit der eigenen Uhr des Renderers (immer das neueste Bild): BB_OUTPUT_PACING=off.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::window::{Fullscreen, Window, WindowId};

use crate::renderer::Renderer;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Luma,
}

impl Kind {
    fn code(self) -> u32 {
        match self {
            Kind::Luma => 2,
        }
    }
    fn title(self) -> &'static str {
        match self {
            Kind::Luma => "Bauchbinder – Luma-Key",
        }
    }
}

#[derive(Clone, Debug)]
pub struct OutputSpec {
    pub kind: Kind,
    /// Monitor-Nummer (Vollbild) oder None = Fenster zum Testen.
    pub monitor: Option<usize>,
    /// Monitor nach Namen (bleibt richtig, wenn Monitore umgesteckt werden); hat Vorrang vor der Nummer.
    /// Ist der Monitor nicht da, öffnet die Ausgabe ein Fenster.
    pub monitor_name: Option<String>,
}

pub struct Config {
    pub outputs: Vec<OutputSpec>,
    /// Hintergrundfarbe für Luma-Key (RGB 0..1).
    pub luma_bg: [f32; 3],
    /// Zusatz im Fenstertitel, z. B. „Luma“
    pub title: Option<String>,
    pub width: u32,
    pub height: u32,
    /// vom Hauptprogramm gestartet
    pub managed: bool,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Params {
    mode: u32,
    _pad: [u32; 3],
    bg: [f32; 4],
}

const SHADER: &str = r#"
struct Params { mode: u32, bg: vec4<f32> };
@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var smp: sampler;
@group(0) @binding(2) var<uniform> p: Params;

struct VOut { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };

@vertex
fn vs_main(@builtin(vertex_index) i: u32) -> VOut {
    // ein Dreieck, das den ganzen Bildschirm deckt
    var xy = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0));
    var o: VOut;
    o.pos = vec4(xy[i], 0.0, 1.0);
    o.uv = vec2((xy[i].x + 1.0) * 0.5, 1.0 - (xy[i].y + 1.0) * 0.5);
    return o;
}


@fragment
fn fs_main(v: VOut) -> @location(0) vec4<f32> {
    let c = textureSample(tex, smp, v.uv);
    // Luma-Key: Grafik auf Wunschfarbe
    return vec4(mix(p.bg.rgb, c.rgb, c.a), 1.0);
}
"#;

struct Win {
    spec: OutputSpec,
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    bind: wgpu::BindGroup,
    presented: u64,
}

struct Gpu {
    instance: wgpu::Instance,
    adapter: wgpu::Adapter,
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: Option<wgpu::RenderPipeline>,
    layout: wgpu::BindGroupLayout,
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    sampler: wgpu::Sampler,
}

pub struct App {
    cfg: Config,
    renderer: Renderer,
    gpu: Option<Gpu>,
    wins: Vec<Win>,
    ids: HashMap<WindowId, usize>,
    uploaded_seq: u64,
    /// Takte je Bild im festen Takt (0 = immer das neueste Bild)
    pace: u32,
    /// Takte bis zum nächsten Anstoß an den Renderer (Takt von außen)
    begin_in: u32,
    hold: u32,
    pending: std::collections::VecDeque<Arc<crate::renderer::Frame>>,
    // Statistik
    ticks: u64,
    repeats: u64,
    skipped: u64,
    last_report: Instant,
    last_ticks: u64,
    last_in: u64,
}

impl App {
    pub fn new(cfg: Config, renderer: Renderer) -> Self {
        Self {
            cfg,
            renderer,
            gpu: None,
            wins: Vec::new(),
            ids: HashMap::new(),
            uploaded_seq: 0,
            pace: 0,
            begin_in: 0,
            hold: 0,
            pending: Default::default(),
            ticks: 0,
            repeats: 0,
            skipped: 0,
            last_report: Instant::now(),
            last_ticks: 0,
            last_in: 0,
        }
    }

    fn init_gpu(&mut self, first: &wgpu::Surface<'static>, instance: wgpu::Instance) -> Gpu {
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(first),
            force_fallback_adapter: false,
        }))
        .expect("keine passende Grafikkarte");
        eprintln!("[ausgabe] GPU: {}", adapter.get_info().name);
        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("bauchbinder"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                memory_hints: wgpu::MemoryHints::Performance,
            },
            None,
        ))
        .expect("GPU-Gerät nicht verfügbar");
        let (w, h) = (self.cfg.width, self.cfg.height);
        // Rgba8Unorm (nicht sRGB): die Werte gehen unverändert durch, gemischt wird wie im Browser
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("frame"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        Gpu {
            instance,
            adapter,
            device,
            queue,
            pipeline: None,
            layout,
            texture,
            view,
            sampler,
        }
    }

    fn pipeline(gpu: &mut Gpu, format: wgpu::TextureFormat) {
        if gpu.pipeline.is_some() {
            return;
        }
        let module = gpu
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: None,
                source: wgpu::ShaderSource::Wgsl(SHADER.into()),
            });
        let pl = gpu
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[&gpu.layout],
                push_constant_ranges: &[],
            });
        gpu.pipeline = Some(
            gpu.device
                .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some("ausgabe"),
                    layout: Some(&pl),
                    vertex: wgpu::VertexState {
                        module: &module,
                        entry_point: Some("vs_main"),
                        buffers: &[],
                        compilation_options: Default::default(),
                    },
                    fragment: Some(wgpu::FragmentState {
                        module: &module,
                        entry_point: Some("fs_main"),
                        targets: &[Some(wgpu::ColorTargetState {
                            format,
                            blend: None,
                            write_mask: wgpu::ColorWrites::ALL,
                        })],
                        compilation_options: Default::default(),
                    }),
                    primitive: Default::default(),
                    depth_stencil: None,
                    multisample: Default::default(),
                    multiview: None,
                    cache: None,
                }),
        );
    }

    fn open_windows(&mut self, el: &ActiveEventLoop) {
        let monitors: Vec<_> = el.available_monitors().collect();
        for (i, m) in monitors.iter().enumerate() {
            let s = m.size();
            eprintln!(
                "[ausgabe] Monitor {i}: {} {}x{} {} Hz",
                m.name().unwrap_or_default(),
                s.width,
                s.height,
                m.refresh_rate_millihertz().unwrap_or(0) / 1000
            );
        }
        let mut instance = Some(wgpu::Instance::new(wgpu::InstanceDescriptor::default()));
        let specs = self.cfg.outputs.clone();
        for (n, spec) in specs.into_iter().enumerate() {
            let title = match &self.cfg.title {
                Some(t) => format!("{} · {t}", spec.kind.title()),
                None => spec.kind.title().to_string(),
            };
            let mut attrs = Window::default_attributes().with_title(title).with_window_icon(window_icon());
            let by_name = spec.monitor_name.as_ref().and_then(|n| {
                monitors
                    .iter()
                    .find(|m| m.name().as_deref() == Some(n.as_str()))
                    .cloned()
            });
            if spec.monitor_name.is_some() && by_name.is_none() {
                eprintln!(
                    "[ausgabe] Monitor {:?} nicht gefunden – Ausgabe im Fenster",
                    spec.monitor_name
                );
            }
            let target = if spec.monitor_name.is_some() {
                by_name
            } else {
                spec.monitor.and_then(|i| monitors.get(i).cloned())
            };
            match target {
                Some(m) => attrs = attrs.with_fullscreen(Some(Fullscreen::Borderless(Some(m)))),
                None => {
                    #[allow(unused_mut)]
                    let mut size = (640.0, 360.0);
                    attrs = attrs
                        .with_inner_size(winit::dpi::LogicalSize::new(size.0, size.1))
                        .with_position(winit::dpi::LogicalPosition::new(
                            40.0 + n as f64 * 660.0,
                            80.0,
                        ));
                }
            }
            let window = Arc::new(el.create_window(attrs).expect("Fenster"));
            let surface = match &self.gpu {
                Some(g) => g.instance.create_surface(window.clone()),
                None => instance.as_ref().unwrap().create_surface(window.clone()),
            }
            .expect("Zeichenfläche");
            if self.gpu.is_none() {
                let g = self.init_gpu(&surface, instance.take().unwrap());
                self.gpu = Some(g);
            }
            let gpu = self.gpu.as_mut().unwrap();
            // alle Fenster auf derselben GPU (ein Gerät, eine Textur)
            let adapter_caps = surface.get_capabilities(&gpu.adapter);
            // Format ohne sRGB-Umrechnung (Werte 1:1 wie im Browser)
            let format = adapter_caps
                .formats
                .iter()
                .copied()
                .find(|f| !f.is_srgb())
                .unwrap_or(adapter_caps.formats[0]);
            let size = window.inner_size();
            #[allow(unused_mut)]
            let mut usage = wgpu::TextureUsages::RENDER_ATTACHMENT;
            let config = wgpu::SurfaceConfiguration {
                usage,
                format,
                width: size.width.max(1),
                height: size.height.max(1),
                present_mode: wgpu::PresentMode::Fifo, // VSync
                desired_maximum_frame_latency: 1,
                alpha_mode: adapter_caps.alpha_modes[0],
                view_formats: vec![],
            };
            surface.configure(&gpu.device, &config);
            Self::pipeline(gpu, format);
            let params = Params {
                mode: spec.kind.code(),
                _pad: [0; 3],
                bg: [
                    self.cfg.luma_bg[0],
                    self.cfg.luma_bg[1],
                    self.cfg.luma_bg[2],
                    1.0,
                ],
            };
            let buf = wgpu::util::DeviceExt::create_buffer_init(
                &gpu.device,
                &wgpu::util::BufferInitDescriptor {
                    label: None,
                    contents: bytemuck::bytes_of(&params),
                    usage: wgpu::BufferUsages::UNIFORM,
                },
            );
            let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &gpu.layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&gpu.view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&gpu.sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: buf.as_entire_binding(),
                    },
                ],
            });
            eprintln!(
                "[ausgabe] {:?} auf {} ({}x{}, {:?})",
                spec.kind,
                spec.monitor
                    .map(|m| format!("Monitor {m}"))
                    .unwrap_or("Fenster".into()),
                config.width,
                config.height,
                format
            );
            // Takt nach der Wiederholrate des ersten Ausgangs
            if self.wins.is_empty() && self.renderer.is_external() {
                let hz = window.current_monitor().and_then(|m| m.refresh_rate_millihertz()).unwrap_or(0) as f64 / 1000.0;
                self.pace = ((hz / 60.0).round() as u32).max(1);
                self.renderer.keep_all();
                eprintln!(
                    "[ausgabe] Takt des Monitors: {hz:.2} Hz, ein Bild je {} Bildwiederholung(en) = {:.2} fps",
                    self.pace,
                    hz / self.pace as f64
                );
            }
            self.ids.insert(window.id(), self.wins.len());
            self.wins.push(Win {
                spec,
                window,
                surface,
                config,
                bind,
                presented: 0,
            });
        }
    }

    /// Ein Takt: ein Bild holen, einmal hochladen, alle Ausgänge daraus zeichnen und gemeinsam präsentieren.
    fn tick(&mut self) {
        if self.gpu.is_none() {
            return;
        }
        let next = self.next_frame();
        let Some(gpu) = self.gpu.as_ref() else { return };
        match next {
            Some(frame) => {
                if frame.width == self.cfg.width && frame.height == self.cfg.height {
                    if self.uploaded_seq != 0 && frame.seq > self.uploaded_seq + 1 {
                        self.skipped += frame.seq - self.uploaded_seq - 1;
                    }
                    gpu.queue.write_texture(
                        wgpu::ImageCopyTexture {
                            texture: &gpu.texture,
                            mip_level: 0,
                            origin: wgpu::Origin3d::ZERO,
                            aspect: wgpu::TextureAspect::All,
                        },
                        &frame.rgba,
                        wgpu::ImageDataLayout {
                            offset: 0,
                            bytes_per_row: Some(4 * frame.width),
                            rows_per_image: Some(frame.height),
                        },
                        wgpu::Extent3d {
                            width: frame.width,
                            height: frame.height,
                            depth_or_array_layers: 1,
                        },
                    );
                    self.uploaded_seq = frame.seq;
                }
            }
            None => self.repeats += 1,
        }
        // 1. alle Zielbilder holen
        let mut targets = Vec::with_capacity(self.wins.len());
        for (i, w) in self.wins.iter().enumerate() {
            match w.surface.get_current_texture() {
                Ok(t) => targets.push((i, t)),
                Err(wgpu::SurfaceError::Outdated | wgpu::SurfaceError::Lost) => {
                    w.surface.configure(&gpu.device, &w.config);
                }
                Err(e) => eprintln!("[ausgabe] {:?}: {e}", w.spec.kind),
            }
        }
        // 2. alles in EINEM Submit zeichnen
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        let views: Vec<_> = targets
            .iter()
            .map(|(_, t)| t.texture.create_view(&Default::default()))
            .collect();
        for ((i, _), view) in targets.iter().zip(&views) {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(gpu.pipeline.as_ref().unwrap());
            pass.set_bind_group(0, &self.wins[*i].bind, &[]);
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit(Some(enc.finish()));
        // 3. alle direkt hintereinander präsentieren
        for (i, t) in targets {
            self.wins[i].window.pre_present_notify();
            t.present();
            self.wins[i].presented += 1;
        }
        self.ticks += 1;
        self.report();
    }

    /// Bild für diesen Takt: None = das bisherige bleibt stehen
    fn next_frame(&mut self) -> Option<Arc<crate::renderer::Frame>> {
        if self.pace == 0 {
            return self.renderer.latest().filter(|f| f.seq != self.uploaded_seq);
        }
        // nächstes Bild anstoßen; es kommt bis zum übernächsten Wechsel an
        if self.begin_in == 0 {
            self.renderer.send(crate::renderer::Command::BeginFrame);
            self.begin_in = self.pace;
        }
        self.begin_in -= 1;
        self.pending.extend(self.renderer.take_frames());
        self.hold = self.hold.saturating_add(1);
        if self.hold < self.pace && self.uploaded_seq != 0 {
            return None;
        }
        let mut f = self.pending.pop_front()?;
        // höchstens ein Bild wartet – sonst wächst die Verzögerung (ältere fallen weg)
        while self.pending.len() > 1 {
            f = self.pending.pop_front()?;
        }
        self.hold = 0;
        Some(f)
    }

    fn report(&mut self) {
        let dt = self.last_report.elapsed();
        if dt < Duration::from_secs(2) {
            return;
        }
        let fin = self
            .renderer
            .frames_in
            .load(std::sync::atomic::Ordering::Relaxed);
        let secs = dt.as_secs_f64();
        let per: Vec<String> = self
            .wins
            .iter()
            .map(|w| format!("{:?}={}", w.spec.kind, w.presented))
            .collect();
        eprintln!(
            "[takt] Ausgabe {:.1} fps · Renderer {:.1} fps · Bild Nr. {} · wiederholt {} · übersprungen {} · präsentiert je Ausgang: {}",
            (self.ticks - self.last_ticks) as f64 / secs, (fin - self.last_in) as f64 / secs, self.uploaded_seq, self.repeats, self.skipped, per.join(" ")
        );
        self.last_report = Instant::now();
        self.last_ticks = self.ticks;
        self.last_in = fin;
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.wins.is_empty() {
            #[cfg(target_os = "macos")]
            crate::macos::set_dock_icon();
            self.open_windows(el);
        }
        el.set_control_flow(ControlFlow::Poll);
    }

    fn window_event(&mut self, el: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => el.exit(),
            // Esc beendet nur, wenn das Programm nicht vom Hauptprogramm gesteuert wird (sonst wäre ein Tastendruck im Vollbild die Sendung)
            WindowEvent::KeyboardInput { event, .. }
                if !self.cfg.managed
                    && event.logical_key
                        == winit::keyboard::Key::Named(winit::keyboard::NamedKey::Escape) =>
            {
                el.exit()
            }
            WindowEvent::Resized(size) => {
                if let (Some(&i), Some(gpu)) = (self.ids.get(&id), self.gpu.as_ref()) {
                    let w = &mut self.wins[i];
                    w.config.width = size.width.max(1);
                    w.config.height = size.height.max(1);
                    w.surface.configure(&gpu.device, &w.config);
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _el: &ActiveEventLoop) {
        // VSync (Fifo) bremst den Takt auf die Bildwiederholrate
        self.tick();
    }
}

/// Angeschlossene Monitore als JSON-Zeile auf stdout (für die Einstellungen im Hauptprogramm).
pub fn list_monitors() {
    struct L;
    impl ApplicationHandler for L {
        fn resumed(&mut self, el: &ActiveEventLoop) {
            let list: Vec<serde_json::Value> = el
                .available_monitors()
                .map(|m| {
                    let s = m.size();
                    serde_json::json!({ "name": m.name().unwrap_or_default(), "width": s.width, "height": s.height,
                        "hz": m.refresh_rate_millihertz().unwrap_or(0) as f64 / 1000.0 })
                })
                .collect();
            println!("{}", serde_json::Value::Array(list));
            el.exit();
        }
        fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {}
    }
    let el = winit::event_loop::EventLoop::new().expect("Event-Loop");
    let _ = el.run_app(&mut L);
}

/// Programmsymbol für die Ausgabe-Fenster (Windows/Linux; macOS nimmt das Symbol des Programms)
fn window_icon() -> Option<winit::window::Icon> {
    let i = image::load_from_memory(crate::APP_ICON_PNG).ok()?.resize(64, 64, image::imageops::FilterType::Lanczos3).to_rgba8();
    let (w, h) = (i.width(), i.height());
    winit::window::Icon::from_rgba(i.into_raw(), w, h).ok()
}
