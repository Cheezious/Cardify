use crate::own::{Design, Kind};
use eframe::egui;
use eframe::egui_glow;
use eframe::glow::{self, HasContext};
use rodio::Source;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const NAMES: [&str; 31] = [
    "Liquid chrome", "Neon tunnel", "Glow orb", "Gradient mesh", "Spectrum halo", "Voice ribbons", "Spectral hills",
    "Metaballs", "Glass cells", "Fluid smoke", "Kaleido bloom", "Ripples", "Pill equalizer", "Glow scope", "Silk",
    "Hex pulse", "Gyroid flight", "Orbit rings", "Halftone", "Lava lamp", "Lissajous", "Laser fan", "Dunes",
    "Sound bubble", "Flow field", "Crystal", "Pulse ring", "Particle sphere", "Flow sphere", "Neon sphere", "Spectrum trails",
];

pub const PULSE_RING: usize = 26;
pub const PARTICLE_SPHERE: usize = 27;
const SPECTRUM_TRAILS: usize = 30;

const DOTS: &str = include_str!("../assets/visualizers/particles.vert");
const DOT: &str = "#version 300 es\nprecision highp float;\nin float lit;out vec4 o;\nvoid main(){vec2 q=gl_PointCoord-.5;o=vec4(lit*.16*smoothstep(.55,.3,length(q)));}\n";
const OWN_DESIGN: &str = include_str!("../assets/visualizers/own-design.frag");

const SOURCES: [&str; 31] = [
    include_str!("../assets/visualizers/01-liquid-chrome.frag"), include_str!("../assets/visualizers/02-neon-tunnel.frag"),
    include_str!("../assets/visualizers/03-glow-orb.frag"), include_str!("../assets/visualizers/04-gradient-mesh.frag"),
    include_str!("../assets/visualizers/05-spectrum-halo.frag"), include_str!("../assets/visualizers/06-voice-ribbons.frag"),
    include_str!("../assets/visualizers/07-spectral-hills.frag"), include_str!("../assets/visualizers/08-metaballs.frag"),
    include_str!("../assets/visualizers/09-glass-cells.frag"), include_str!("../assets/visualizers/10-fluid-smoke.frag"),
    include_str!("../assets/visualizers/11-kaleido-bloom.frag"), include_str!("../assets/visualizers/12-ripples.frag"),
    include_str!("../assets/visualizers/13-pill-equalizer.frag"), include_str!("../assets/visualizers/14-glow-scope.frag"),
    include_str!("../assets/visualizers/15-silk.frag"), include_str!("../assets/visualizers/16-hex-pulse.frag"),
    include_str!("../assets/visualizers/17-gyroid-flight.frag"), include_str!("../assets/visualizers/18-orbit-rings.frag"),
    include_str!("../assets/visualizers/19-halftone.frag"), include_str!("../assets/visualizers/20-lava-lamp.frag"),
    include_str!("../assets/visualizers/21-lissajous.frag"), include_str!("../assets/visualizers/22-laser-fan.frag"),
    include_str!("../assets/visualizers/23-dunes.frag"), include_str!("../assets/visualizers/24-sound-bubble.frag"),
    include_str!("../assets/visualizers/25-flow-field.frag"), include_str!("../assets/visualizers/26-crystal.frag"),
    include_str!("../assets/visualizers/27-pulse-ring.frag"), include_str!("../assets/visualizers/28-particle-sphere.frag"),
    include_str!("../assets/visualizers/29-flow-sphere.frag"), include_str!("../assets/visualizers/30-neon-sphere.frag"),
    include_str!("../assets/visualizers/31-spectrum-trails.frag"),
];

const VERTEX: &str = "#version 300 es\nvoid main(){vec2 p=vec2((gl_VertexID<<1)&2,gl_VertexID&2);gl_Position=vec4(p*2.-1.,0.,1.);}\n";
const COPY: &str = "#version 300 es\nprecision highp float;\nuniform sampler2D C;uniform vec4 V;out vec4 o;\nvoid main(){o=vec4(texture(C,(gl_FragCoord.xy-V.xy)/V.zw).rgb,1.);}\n";

const RING: usize = 4096;
const FFT: usize = 2048;
const BANDS: usize = 128;

pub struct Ring { samples: Vec<f32>, at: usize, written: u64, rate: u32 }

pub type Tap = Arc<Mutex<Ring>>;

pub fn tap() -> Tap {
    Arc::new(Mutex::new(Ring { samples: vec![0.0; RING], at: 0, written: 0, rate: 44100 }))
}

pub struct Tapped<S: Source> where S::Item: rodio::Sample {
    inner: S,
    ring: Tap,
    frame: f32,
    filled: u16,
    batch: Vec<f32>,
}

pub fn tapped<S: Source>(inner: S, ring: Tap) -> Tapped<S> where S::Item: rodio::Sample {
    Tapped { inner, ring, frame: 0.0, filled: 0, batch: Vec::with_capacity(512) }
}

impl<S: Source> Iterator for Tapped<S> where S::Item: rodio::Sample {
    type Item = S::Item;
    fn next(&mut self) -> Option<S::Item> {
        let sample = self.inner.next()?;
        let channels = self.inner.channels().max(1);
        self.frame += rodio::Sample::to_f32(sample);
        self.filled += 1;
        if self.filled >= channels {
            self.batch.push(self.frame / channels as f32);
            self.frame = 0.0;
            self.filled = 0;
            if self.batch.len() >= 512 {
                if let Ok(mut ring) = self.ring.lock() {
                    ring.rate = self.inner.sample_rate();
                    for &s in &self.batch {
                        let at = ring.at;
                        ring.samples[at] = s;
                        ring.at = (at + 1) % RING;
                    }
                    ring.written += self.batch.len() as u64;
                }
                self.batch.clear();
            }
        }
        Some(sample)
    }
}

impl<S: Source> Source for Tapped<S> where S::Item: rodio::Sample {
    fn current_frame_len(&self) -> Option<usize> { self.inner.current_frame_len() }
    fn channels(&self) -> u16 { self.inner.channels() }
    fn sample_rate(&self) -> u32 { self.inner.sample_rate() }
    fn total_duration(&self) -> Option<Duration> { self.inner.total_duration() }
    fn try_seek(&mut self, pos: Duration) -> Result<(), rodio::source::SeekError> {
        self.batch.clear();
        self.inner.try_seek(pos)
    }
}

const TOY: usize = 512;

#[derive(Clone, Copy)]
struct Inputs {
    t: f32, e: f32, b: f32, m: f32, h: f32, l: f32, k: f32, swell: f32, flow: f32, dt: f32, frame: i32, rate: f32,
    data: [u8; BANDS * 2], toy: [u8; TOY * 2],
}

#[derive(Clone, Default)]
pub struct Stage {
    pub cover: Option<egui::TextureId>,
    pub own: Option<Kind>,
    pub middle: Option<(egui::TextureId, egui::Vec2)>,
    pub ground: Option<(u64, Arc<egui::ColorImage>)>,
    pub title: Option<(String, String)>,
    pub editing: bool,
}

#[derive(Clone)]
enum Code { Ours(usize), Design, Theirs(Arc<str>, bool) }

impl Code {
    fn key(&self) -> u64 {
        match self {
            Code::Ours(n) => *n as u64,
            Code::Design => 1000,
            Code::Theirs(text, _) => {
                use std::hash::{Hash, Hasher};
                let mut h = std::collections::hash_map::DefaultHasher::new();
                text.hash(&mut h);
                h.finish() | 1 << 63
            }
        }
    }
}

struct Scene { code: Code, design: Option<Design>, middle: bool, ground: Option<(u64, Arc<egui::ColorImage>)>, dots: Option<(i32, i32, f32)>, editing: bool }

fn scene(index: usize, stage: &Stage) -> Scene {
    let ours = |code| Scene { code, design: None, middle: false, ground: None, dots: match index { 27 => Some((0, 400, 1.0)), 28 => Some((1, 322, 1.0)), 29 => Some((2, 220, 1.0)), _ => None }, editing: false };
    match &stage.own {
        None => ours(Code::Ours(index)),
        Some(Kind::Shader { code, toy, .. }) => Scene { code: Code::Theirs(code.clone(), *toy), design: None, middle: false, ground: None, dots: None, editing: stage.editing },
        Some(Kind::Design(d)) => Scene {
            code: Code::Design, design: Some(d.clone()), middle: stage.middle.is_some(), ground: stage.ground.clone(),
            dots: (d.style == 0).then(|| (0, 400, d.size / 0.2)), editing: stage.editing,
        },
    }
}

pub struct Visualizer {
    gpu: Arc<Mutex<Option<Gpu>>>,
    pub current: usize,
    start: Instant,
    last: Instant,
    seen: u64,
    energy: f32,
    bands: [f32; BANDS],
    bass_avg: f32,
    kick: f32,
    swell: (f32, f32),
    flow: f32,
    frame: i32,
    toy: [f32; TOY],
}

impl Visualizer {
    pub fn new(current: usize) -> Self {
        Visualizer {
            gpu: Arc::new(Mutex::new(None)), current: current.min(NAMES.len() - 1), start: Instant::now(), last: Instant::now(),
            seen: 0, energy: 0.0, bands: [0.0; BANDS], bass_avg: 0.0, kick: 0.0, swell: (0.0, 0.0), flow: 0.0, frame: 0, toy: [0.0; TOY],
        }
    }

    pub fn failed(&self, stage: &Stage) -> Option<String> {
        let key = scene(self.current, stage).code.key();
        self.gpu.lock().ok().and_then(|g| g.as_ref().and_then(|g| g.failed.get(&key).cloned()))
    }

    fn listen(&mut self, ring: &Tap, smooth: f32) -> Inputs {
        let now = Instant::now();
        let dt = now.duration_since(self.last).as_secs_f32().clamp(0.0, 0.1);
        self.last = now;
        let (mut samples, rate, fresh) = {
            let ring = ring.lock().map_err(|_| ()).ok();
            match ring {
                Some(r) => {
                    let fresh = r.written != self.seen;
                    self.seen = r.written;
                    let mut out = Vec::with_capacity(FFT);
                    for n in 0..FFT { out.push(r.samples[(r.at + RING - FFT + n) % RING]); }
                    (out, r.rate.max(8000), fresh)
                }
                None => (vec![0.0; FFT], 44100, false),
            }
        };
        if !fresh { samples.iter_mut().for_each(|s| *s *= 0.0); }
        let mut wave = [128u8; BANDS];
        let step = FFT / 2 / BANDS;
        for (n, w) in wave.iter_mut().enumerate() {
            let s = samples[FFT / 2 + n * step];
            *w = ((0.5 + s.clamp(-1.0, 1.0) * 0.5) * 255.0) as u8;
        }
        let mut re: Vec<f32> = samples.iter().enumerate()
            .map(|(n, s)| s * (0.5 - 0.5 * (std::f32::consts::TAU * n as f32 / (FFT - 1) as f32).cos()))
            .collect();
        let mut im = vec![0.0; FFT];
        fft(&mut re, &mut im);
        let scale = 4.0 / FFT as f32;
        let (lo_hz, hi_hz) = (30.0_f32, 16000.0_f32.min(rate as f32 / 2.0));
        let ratio = hi_hz / lo_hz;
        for b in 0..BANDS {
            let f0 = lo_hz * ratio.powf(b as f32 / BANDS as f32);
            let f1 = lo_hz * ratio.powf((b + 1) as f32 / BANDS as f32);
            let i0 = ((f0 * FFT as f32 / rate as f32) as usize).clamp(1, FFT / 2 - 1);
            let i1 = ((f1 * FFT as f32 / rate as f32) as usize).clamp(i0, FFT / 2 - 1);
            let peak = (i0..=i1).map(|i| (re[i] * re[i] + im[i] * im[i]).sqrt() * scale).fold(0.0_f32, f32::max);
            let db = 20.0 * peak.max(1e-6).log10();
            let level = (((db + 62.0) / 62.0).clamp(0.0, 1.0)).powf(1.6) * 1.25;
            let level = level.min(1.0);
            let s = &mut self.bands[b];
            if level > *s { *s += (level - *s) * 0.7; } else { *s -= (*s - level) * (dt * (18.0 - 15.0 * smooth)).min(1.0); }
        }
        let mut toy = [0u8; TOY * 2];
        for n in 0..TOY {
            let db = 20.0 * ((re[n] * re[n] + im[n] * im[n]).sqrt() / FFT as f32).max(1e-7).log10();
            self.toy[n] += (((db + 100.0) / 70.0).clamp(0.0, 1.0) - self.toy[n]) * (dt * 14.0).min(1.0);
            toy[n] = (self.toy[n] * 255.0) as u8;
            toy[TOY + n] = ((0.5 + samples[FFT - TOY + n].clamp(-1.0, 1.0) * 0.5) * 255.0) as u8;
        }
        let mean = |r: std::ops::Range<usize>| r.clone().map(|i| self.bands[i]).sum::<f32>() / r.len() as f32;
        let (b, m, h) = (mean(0..32), mean(32..88), mean(88..BANDS));
        let l = (b + m + h) / 3.0;
        if b > self.bass_avg * 1.3 + 0.06 && b > 0.15 { self.kick = 1.0; }
        self.kick *= (-dt * 5.0).exp();
        self.bass_avg += (b - self.bass_avg) * (dt * 1.5).min(1.0);
        self.energy += dt * (0.5 + l * 1.6 + self.kick * 0.6);
        let push = if fresh { (b * 0.8 + self.kick * 0.45 + 0.05).min(1.2) } else { 0.05 };
        for _ in 0..4 {
            self.swell.1 += (220.0 * (push - self.swell.0) - 14.0 * self.swell.1) * dt / 4.0;
            self.swell.0 = (self.swell.0 + self.swell.1 * dt / 4.0).clamp(0.0, 1.5);
        }
        self.flow += dt * (0.3 + self.swell.0 * 1.5);
        self.frame = self.frame.wrapping_add(1);
        let mut data = [0u8; BANDS * 2];
        for i in 0..BANDS {
            data[i] = (self.bands[i].clamp(0.0, 1.0) * 255.0) as u8;
            data[BANDS + i] = wave[i];
        }
        Inputs {
            t: self.start.elapsed().as_secs_f32(), e: self.energy, b, m, h, l, k: self.kick, swell: self.swell.0, flow: self.flow,
            dt, frame: self.frame, rate: rate as f32, data, toy,
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, rect: egui::Rect, ring: &Tap, stage: &Stage) {
        let scene = scene(self.current, stage);
        let inputs = self.listen(ring, scene.design.as_ref().map_or(0.6, |d| d.smooth));
        let gpu = self.gpu.clone();
        let across = rect.size().min_elem();
        let round = match (&scene.code, &scene.design) {
            (Code::Ours(PULSE_RING), _) => stage.cover.map(|t| (t, egui::Vec2::splat(0.5), egui::Vec2::ZERO, 0.19 + inputs.b * 0.02 + inputs.k * 0.025)),
            (Code::Ours(SPECTRUM_TRAILS), _) => {
                let sway = egui::vec2((inputs.t * 0.3).sin(), -(inputs.t * 0.39).cos()) * 0.009;
                stage.cover.map(|t| (t, egui::Vec2::splat(0.5), sway, (0.19 + inputs.b * 0.016 + inputs.k * 0.03) * 0.9))
            }
            (_, Some(d)) => stage.middle.map(|(t, uv)| (t, uv, egui::Vec2::ZERO, d.size + (inputs.b * d.react).min(1.2) * 0.02 + (inputs.k * d.react).min(1.2) * 0.03)),
            _ => None,
        };
        let callback = egui_glow::CallbackFn::new(move |info, painter| {
            if let Ok(mut slot) = gpu.lock() {
                let gpu = slot.get_or_insert_with(|| Gpu::new(painter.gl()));
                unsafe { gpu.draw(painter, &info, &scene, &inputs) };
            }
        });
        ui.painter().add(egui::PaintCallback { rect, callback: Arc::new(callback) });
        if let Some((texture, half, sway, radius)) = round {
            ui.painter().add(round_cover(texture, half, rect.center() + sway * across, radius * across));
        }
        if let Some((name, artist)) = &stage.title {
            let painter = ui.painter().with_clip_rect(rect);
            let size = (across * 0.052).clamp(11.0, 44.0);
            let at = rect.left_bottom() + egui::vec2(across * 0.055, -across * 0.055);
            for (shift, name_ink, artist_ink) in [(1.5, egui::Color32::from_black_alpha(170), egui::Color32::from_black_alpha(170)), (0.0, egui::Color32::WHITE, egui::Color32::from_white_alpha(190))] {
                let at = at + egui::Vec2::splat(shift);
                let under = painter.text(at, egui::Align2::LEFT_BOTTOM, artist, egui::FontId::proportional(size * 0.62), artist_ink);
                painter.text(egui::pos2(at.x, under.min.y - size * 0.1), egui::Align2::LEFT_BOTTOM, name, crate::ui::strong(size), name_ink);
            }
        }
        ui.ctx().request_repaint();
    }
}

fn round_cover(texture: egui::TextureId, half: egui::Vec2, centre: egui::Pos2, radius: f32) -> egui::Mesh {
    let mut mesh = egui::Mesh::with_texture(texture);
    let white = egui::Color32::WHITE;
    mesh.vertices.push(egui::epaint::Vertex { pos: centre, uv: egui::pos2(0.5, 0.5), color: white });
    let steps = 96u32;
    for n in 0..=steps {
        let (sin, cos) = (n as f32 / steps as f32 * std::f32::consts::TAU).sin_cos();
        mesh.vertices.push(egui::epaint::Vertex { pos: centre + egui::vec2(cos, sin) * radius, uv: egui::pos2(0.5 + cos * half.x, 0.5 + sin * half.y), color: white });
    }
    for n in 0..steps { mesh.indices.extend([0, n + 1, n + 2]); }
    mesh
}

fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 { j ^= bit; bit >>= 1; }
        j |= bit;
        if i < j { re.swap(i, j); im.swap(i, j); }
    }
    let mut len = 2;
    while len <= n {
        let angle = -std::f32::consts::TAU / len as f32;
        let (wr, wi) = (angle.cos(), angle.sin());
        for start in (0..n).step_by(len) {
            let (mut cr, mut ci) = (1.0_f32, 0.0_f32);
            for k in 0..len / 2 {
                let (a, b) = (start + k, start + k + len / 2);
                let (tr, ti) = (re[b] * cr - im[b] * ci, re[b] * ci + im[b] * cr);
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
                let next = cr * wr - ci * wi;
                ci = cr * wi + ci * wr;
                cr = next;
            }
        }
        len <<= 1;
    }
}

struct Gpu {
    version: &'static str,
    supported: bool,
    vao: Option<glow::VertexArray>,
    programs: std::collections::HashMap<u64, glow::Program>,
    failed: std::collections::HashMap<u64, String>,
    copy: Option<glow::Program>,
    dots: Option<glow::Program>,
    ground: Option<(u64, glow::Texture)>,
    worked: Option<(u64, bool)>,
    data: Option<glow::Texture>,
    targets: Vec<(glow::Framebuffer, glow::Texture)>,
    size: (i32, i32),
    flip: usize,
    showing: Option<u64>,
}

impl Gpu {
    fn new(gl: &glow::Context) -> Self {
        let version = egui_glow::ShaderVersion::get(gl);
        let supported = version.is_new_shader_interface();
        let mut gpu = Gpu {
            version: version.version_declaration(), supported, vao: None, programs: Default::default(), failed: Default::default(),
            copy: None, dots: None, ground: None, worked: None, data: None, targets: vec![], size: (0, 0), flip: 0, showing: None,
        };
        if supported {
            unsafe {
                gpu.vao = gl.create_vertex_array().ok();
                gpu.copy = gpu.compile(gl, VERTEX, COPY).ok();
                gpu.dots = gpu.compile(gl, DOTS, DOT).ok();
                gpu.data = gl.create_texture().ok();
                gl.bind_texture(glow::TEXTURE_2D, gpu.data);
                gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
                gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
                gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
                gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);
            }
        }
        gpu
    }

    fn adapt(&self, source: &str) -> String {
        let body = source.split_once('\n').map_or(source, |(_, rest)| rest);
        let body = if self.version.contains("es") { body.to_string() } else { body.replacen("#line 1\n", "#line 0\n", 1) };
        format!("{}{}", self.version, body)
    }

    unsafe fn compile(&self, gl: &glow::Context, vertex: &str, fragment: &str) -> Result<glow::Program, String> {
        let program = gl.create_program()?;
        let mut shaders = vec![];
        for (kind, source) in [(glow::VERTEX_SHADER, vertex),(glow::FRAGMENT_SHADER, fragment)] {
            let shader = gl.create_shader(kind)?;
            gl.shader_source(shader, &self.adapt(source));
            gl.compile_shader(shader);
            if !gl.get_shader_compile_status(shader) {
                let log = gl.get_shader_info_log(shader);
                gl.delete_shader(shader);
                gl.delete_program(program);
                return Err(log);
            }
            gl.attach_shader(program, shader);
            shaders.push(shader);
        }
        gl.link_program(program);
        let linked = gl.get_program_link_status(program);
        for shader in shaders {
            gl.detach_shader(program, shader);
            gl.delete_shader(shader);
        }
        if !linked {
            let log = gl.get_program_info_log(program);
            gl.delete_program(program);
            return Err(log);
        }
        Ok(program)
    }

    unsafe fn resize(&mut self, gl: &glow::Context, w: i32, h: i32) {
        if self.size == (w, h) && self.targets.len() == 2 { return; }
        for (fb, tex) in self.targets.drain(..) {
            gl.delete_framebuffer(fb);
            gl.delete_texture(tex);
        }
        for _ in 0..2 {
            let (Ok(fb), Ok(tex)) = (gl.create_framebuffer(), gl.create_texture()) else { return };
            gl.bind_texture(glow::TEXTURE_2D, Some(tex));
            gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, w, h, 0, glow::RGBA, glow::UNSIGNED_BYTE, None);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
            gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(tex), 0);
            gl.clear_color(0.0, 0.0, 0.0, 1.0);
            gl.clear(glow::COLOR_BUFFER_BIT);
            self.targets.push((fb, tex));
        }
        self.size = (w, h);
    }

    unsafe fn set_ground(&mut self, gl: &glow::Context, scene: &Scene) {
        let Some((key, picture)) = &scene.ground else { return };
        gl.active_texture(glow::TEXTURE2);
        if let Some((held, texture)) = self.ground {
            if held == *key {
                gl.bind_texture(glow::TEXTURE_2D, Some(texture));
                return;
            }
            gl.delete_texture(texture);
            self.ground = None;
        }
        let Ok(texture) = gl.create_texture() else { return };
        gl.bind_texture(glow::TEXTURE_2D, Some(texture));
        let bytes: Vec<u8> = picture.pixels.iter().flat_map(|p| p.to_array()).collect();
        gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, picture.size[0] as i32, picture.size[1] as i32, 0, glow::RGBA, glow::UNSIGNED_BYTE, Some(&bytes));
        for (name, value) in [(glow::TEXTURE_MIN_FILTER, glow::LINEAR), (glow::TEXTURE_MAG_FILTER, glow::LINEAR), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE)] {
            gl.tex_parameter_i32(glow::TEXTURE_2D, name, value as i32);
        }
        self.ground = Some((*key, texture));
    }

    unsafe fn draw_dots(&self, gl: &glow::Context, onto: (glow::Framebuffer, glow::Texture), (w, h): (i32, i32), (kind, side, zoom): (i32, i32, f32), inputs: &Inputs, react: f32) {
        const POINT_SPRITE: u32 = 0x8861;
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(onto.0));
        gl.viewport(0, 0, w, h);
        gl.clear_color(0.0, 0.0, 0.0, 1.0);
        gl.clear(glow::COLOR_BUFFER_BIT);
        if let Some(program) = self.dots {
            let desktop = !self.version.contains("es");
            if desktop {
                gl.enable(glow::PROGRAM_POINT_SIZE);
                gl.enable(POINT_SPRITE);
                gl.get_error();
            }
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.enable(glow::BLEND);
            gl.blend_equation(glow::FUNC_ADD);
            gl.blend_func(glow::ONE, glow::ONE);
            gl.use_program(Some(program));
            let at = |name: &str| gl.get_uniform_location(program, name);
            gl.uniform_2_f32(at("R").as_ref(), w as f32, h as f32);
            for (name, value) in [("T", inputs.t), ("L", inputs.l * react), ("W", (inputs.swell * react).min(1.6)), ("F", inputs.flow), ("Z", zoom)] {
                gl.uniform_1_f32(at(name).as_ref(), value);
            }
            gl.uniform_1_i32(at("N").as_ref(), side);
            gl.uniform_1_i32(at("V").as_ref(), kind);
            gl.draw_arrays(glow::POINTS, 0, side * side);
            gl.disable(glow::BLEND);
            if desktop {
                gl.disable(glow::PROGRAM_POINT_SIZE);
                gl.disable(POINT_SPRITE);
                gl.get_error();
            }
            gl.bind_texture(glow::TEXTURE_2D, Some(onto.1));
        }
        gl.generate_mipmap(glow::TEXTURE_2D);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR as i32);
    }

    unsafe fn draw(&mut self, painter: &egui_glow::Painter, info: &egui::PaintCallbackInfo, scene: &Scene, inputs: &Inputs) {
        let index = scene.code.key();
        if !self.supported {
            self.failed.entry(index).or_insert_with(|| "This computer's OpenGL is too old for the visualizers.".into());
            return;
        }
        let gl = painter.gl().clone();
        let gl = gl.as_ref();
        if !self.programs.contains_key(&index) && !self.failed.contains_key(&index) {
            let source = match &scene.code { Code::Ours(n) => SOURCES[*n], Code::Design => OWN_DESIGN, Code::Theirs(text, _) => text };
            match self.compile(gl, VERTEX, source) {
                Ok(program) => {
                    if let Code::Theirs(..) = scene.code {
                        for old in self.programs.keys().copied().filter(|k| k >> 63 == 1).collect::<Vec<_>>() {
                            if let Some(p) = self.programs.remove(&old) { gl.delete_program(p); }
                        }
                    }
                    self.programs.insert(index, program);
                }
                Err(log) => {
                    if self.failed.len() > 64 { self.failed.clear(); }
                    let lines: Vec<&str> = log.lines().filter(|l| !l.trim().is_empty()).take(4).collect();
                    self.failed.insert(index, if lines.is_empty() { "it did not compile".into() } else { lines.join("\n") });
                }
            }
        }
        let mut toy = matches!(scene.code, Code::Theirs(_, true));
        let mut index = index;
        if let Code::Theirs(..) = scene.code {
            if self.programs.contains_key(&index) {
                self.worked = Some((index, toy));
            } else if let (true, Some(worked)) = (scene.editing, self.worked) {
                (index, toy) = worked;
            }
        } else {
            self.worked = None;
        }
        let (Some(&program), Some(copy)) = (self.programs.get(&index), self.copy) else { return };
        let view = info.viewport_in_pixels();
        if view.width_px <= 0 || view.height_px <= 0 { return; }
        let shrink = (if scene.dots.is_some() { 1920.0 } else { 1280.0 } / view.width_px as f32).min(1.0);
        let (w, h) = (((view.width_px as f32) * shrink) as i32, ((view.height_px as f32) * shrink) as i32);
        self.resize(gl, w.max(1), h.max(1));
        if self.targets.len() < 2 { return; }
        if self.showing != Some(index) && !(scene.editing && self.showing.is_some_and(|k| k >> 63 == 1)) {
            for &(fb, _) in &self.targets {
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
                gl.clear_color(0.0, 0.0, 0.0, 1.0);
                gl.clear(glow::COLOR_BUFFER_BIT);
            }
        }
        self.showing = Some(index);
        gl.disable(glow::SCISSOR_TEST);
        gl.disable(glow::BLEND);
        gl.bind_vertex_array(self.vao);
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D, self.data);
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
        let (sound, wide): (&[u8], usize) = if toy { (&inputs.toy, TOY) } else { (&inputs.data, BANDS) };
        gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::R8 as i32, wide as i32, 2, 0, glow::RED, glow::UNSIGNED_BYTE, Some(sound));
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 4);
        self.set_ground(gl, scene);
        let (target, previous) = (self.targets[self.flip], self.targets[1 - self.flip]);
        gl.active_texture(glow::TEXTURE1);
        gl.bind_texture(glow::TEXTURE_2D, Some(previous.1));
        if let Some(dots) = scene.dots { self.draw_dots(gl, previous, (w, h), dots, inputs, scene.design.as_ref().map_or(1.0, |d| d.react)); }
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(target.0));
        gl.viewport(0, 0, w, h);
        gl.use_program(Some(program));
        let at = |name: &str| gl.get_uniform_location(program, name);
        gl.uniform_2_f32(at("R").as_ref(), w as f32, h as f32);
        for (name, value) in [("T", inputs.t), ("E", inputs.e), ("B", inputs.b), ("M", inputs.m), ("H", inputs.h), ("L", inputs.l), ("K", inputs.k)] {
            gl.uniform_1_f32(at(name).as_ref(), value);
        }
        gl.uniform_1_i32(at("S").as_ref(), 0);
        gl.uniform_1_i32(at("P").as_ref(), 1);
        if let Some(d) = &scene.design {
            let part = |c: [u8; 3]| c.map(|n| (n as f32 / 255.0).powf(1.25));
            let ([r, g, b], [r2, g2, b2]) = (part(d.low), part(d.high));
            gl.uniform_3_f32(at("DA").as_ref(), r, g, b);
            gl.uniform_3_f32(at("DB").as_ref(), r2, g2, b2);
            gl.uniform_4_f32(at("D1").as_ref(), d.style as f32, d.react, d.length, d.glow);
            gl.uniform_4_f32(at("D2").as_ref(), d.size, d.count, d.turn.to_radians(), d.thick);
            let shape = scene.ground.as_ref().map(|(_, p)| p.size[0] as f32 / p.size[1].max(1) as f32);
            gl.uniform_4_f32(at("D3").as_ref(), d.dust, d.dim, if shape.is_some() { 1.0 } else { 0.0 }, shape.unwrap_or(1.0));
            gl.uniform_1_f32(at("DC").as_ref(), if scene.middle { 1.0 } else { 0.0 });
            gl.uniform_1_i32(at("G").as_ref(), 2);
        }
        if let Code::Theirs(..) = scene.code {
            for name in ["iTime", "time", "u_time"] { gl.uniform_1_f32(at(name).as_ref(), inputs.t); }
            for name in ["resolution", "u_resolution"] { gl.uniform_2_f32(at(name).as_ref(), w as f32, h as f32); }
            gl.uniform_3_f32(at("iResolution").as_ref(), w as f32, h as f32, 1.0);
            gl.uniform_1_f32(at("iTimeDelta").as_ref(), inputs.dt);
            gl.uniform_1_f32(at("iFrameRate").as_ref(), 1.0 / inputs.dt.max(0.001));
            gl.uniform_1_f32(at("iSampleRate").as_ref(), inputs.rate);
            gl.uniform_1_i32(at("iFrame").as_ref(), inputs.frame);
            gl.uniform_1_i32(at("iChannel0").as_ref(), 0);
            for name in ["iChannel1", "iChannel2", "iChannel3"] { gl.uniform_1_i32(at(name).as_ref(), 1); }
            for n in 0..4 {
                let (cw, ch) = if n == 0 { (TOY as f32, 2.0) } else { (w as f32, h as f32) };
                gl.uniform_3_f32(at(&format!("iChannelResolution[{n}]")).as_ref(), cw, ch, 1.0);
            }
        }
        gl.draw_arrays(glow::TRIANGLES, 0, 3);
        if scene.dots.is_some() { gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32); }
        gl.bind_framebuffer(glow::FRAMEBUFFER, painter.intermediate_fbo());
        gl.viewport(view.left_px, view.from_bottom_px, view.width_px, view.height_px);
        gl.use_program(Some(copy));
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D, Some(target.1));
        gl.uniform_1_i32(gl.get_uniform_location(copy, "C").as_ref(), 0);
        gl.uniform_4_f32(gl.get_uniform_location(copy, "V").as_ref(), view.left_px as f32, view.from_bottom_px as f32, view.width_px as f32, view.height_px as f32);
        gl.draw_arrays(glow::TRIANGLES, 0, 3);
        gl.bind_vertex_array(None);
        gl.use_program(None);
        gl.active_texture(glow::TEXTURE2);
        gl.bind_texture(glow::TEXTURE_2D, None);
        gl.active_texture(glow::TEXTURE1);
        gl.bind_texture(glow::TEXTURE_2D, None);
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D, None);
        self.flip = 1 - self.flip;
    }
}
