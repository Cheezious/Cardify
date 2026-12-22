use eframe::egui;
use eframe::egui_glow;
use eframe::glow::{self, HasContext};
use rodio::Source;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const NAMES: [&str; 27] = [
    "Liquid chrome", "Neon tunnel", "Glow orb", "Gradient mesh", "Spectrum halo", "Voice ribbons", "Spectral hills",
    "Metaballs", "Glass cells", "Fluid smoke", "Kaleido bloom", "Ripples", "Pill equalizer", "Glow scope", "Silk",
    "Hex pulse", "Gyroid flight", "Orbit rings", "Halftone", "Lava lamp", "Lissajous", "Laser fan", "Dunes",
    "Sound bubble", "Flow field", "Crystal", "Pulse ring",
];

pub const PULSE_RING: usize = 26;

const SOURCES: [&str; 27] = [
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
    include_str!("../assets/visualizers/27-pulse-ring.frag"),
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

#[derive(Clone, Copy)]
struct Inputs { t: f32, e: f32, b: f32, m: f32, h: f32, l: f32, k: f32, data: [u8; BANDS * 2] }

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
}

impl Visualizer {
    pub fn new(current: usize) -> Self {
        Visualizer {
            gpu: Arc::new(Mutex::new(None)), current: current.min(NAMES.len() - 1), start: Instant::now(), last: Instant::now(),
            seen: 0, energy: 0.0, bands: [0.0; BANDS], bass_avg: 0.0, kick: 0.0,
        }
    }

    pub fn failed(&self) -> Option<String> {
        self.gpu.lock().ok().and_then(|g| g.as_ref().and_then(|g| g.failed.get(&self.current).cloned()))
    }

    fn listen(&mut self, ring: &Tap) -> Inputs {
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
            if level > *s { *s += (level - *s) * 0.7; } else { *s -= (*s - level) * (dt * 9.0).min(1.0); }
        }
        let mean = |r: std::ops::Range<usize>| r.clone().map(|i| self.bands[i]).sum::<f32>() / r.len() as f32;
        let (b, m, h) = (mean(0..32), mean(32..88), mean(88..BANDS));
        let l = (b + m + h) / 3.0;
        if b > self.bass_avg * 1.3 + 0.06 && b > 0.15 { self.kick = 1.0; }
        self.kick *= (-dt * 5.0).exp();
        self.bass_avg += (b - self.bass_avg) * (dt * 1.5).min(1.0);
        self.energy += dt * (0.5 + l * 1.6 + self.kick * 0.6);
        let mut data = [0u8; BANDS * 2];
        for i in 0..BANDS {
            data[i] = (self.bands[i].clamp(0.0, 1.0) * 255.0) as u8;
            data[BANDS + i] = wave[i];
        }
        Inputs { t: self.start.elapsed().as_secs_f32(), e: self.energy, b, m, h, l, k: self.kick, data }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, rect: egui::Rect, ring: &Tap, cover: Option<egui::TextureId>) {
        let inputs = self.listen(ring);
        let (bass, kick) = (inputs.b, inputs.k);
        let gpu = self.gpu.clone();
        let index = self.current;
        let callback = egui_glow::CallbackFn::new(move |info, painter| {
            if let Ok(mut slot) = gpu.lock() {
                let gpu = slot.get_or_insert_with(|| Gpu::new(painter.gl()));
                unsafe { gpu.draw(painter, &info, index, &inputs) };
            }
        });
        ui.painter().add(egui::PaintCallback { rect, callback: Arc::new(callback) });
        if let (Some(texture), PULSE_RING) = (cover, index) {
            ui.painter().add(round_cover(texture, rect.center(), (0.19 + bass * 0.02 + kick * 0.025) * rect.size().min_elem()));
        }
        ui.ctx().request_repaint();
    }
}

fn round_cover(texture: egui::TextureId, centre: egui::Pos2, radius: f32) -> egui::Mesh {
    let mut mesh = egui::Mesh::with_texture(texture);
    let white = egui::Color32::WHITE;
    mesh.vertices.push(egui::epaint::Vertex { pos: centre, uv: egui::pos2(0.5, 0.5), color: white });
    let steps = 96u32;
    for n in 0..=steps {
        let (sin, cos) = (n as f32 / steps as f32 * std::f32::consts::TAU).sin_cos();
        mesh.vertices.push(egui::epaint::Vertex { pos: centre + egui::vec2(cos, sin) * radius, uv: egui::pos2(0.5 + cos * 0.5, 0.5 + sin * 0.5), color: white });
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
    programs: std::collections::HashMap<usize, glow::Program>,
    failed: std::collections::HashMap<usize, String>,
    copy: Option<glow::Program>,
    data: Option<glow::Texture>,
    targets: Vec<(glow::Framebuffer, glow::Texture)>,
    size: (i32, i32),
    flip: usize,
    showing: Option<usize>,
}

impl Gpu {
    fn new(gl: &glow::Context) -> Self {
        let version = egui_glow::ShaderVersion::get(gl);
        let supported = version.is_new_shader_interface();
        let mut gpu = Gpu {
            version: version.version_declaration(), supported, vao: None, programs: Default::default(), failed: Default::default(),
            copy: None, data: None, targets: vec![], size: (0, 0), flip: 0, showing: None,
        };
        if supported {
            unsafe {
                gpu.vao = gl.create_vertex_array().ok();
                gpu.copy = gpu.compile(gl, COPY).ok();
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
        format!("{}{}", self.version, body)
    }

    unsafe fn compile(&self, gl: &glow::Context, fragment: &str) -> Result<glow::Program, String> {
        let program = gl.create_program()?;
        let mut shaders = vec![];
        for (kind, source) in [(glow::VERTEX_SHADER, VERTEX), (glow::FRAGMENT_SHADER, fragment)] {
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

    unsafe fn draw(&mut self, painter: &egui_glow::Painter, info: &egui::PaintCallbackInfo, index: usize, inputs: &Inputs) {
        if !self.supported {
            self.failed.entry(index).or_insert_with(|| "This computer's OpenGL is too old for the visualizers.".into());
            return;
        }
        let gl = painter.gl().clone();
        let gl = gl.as_ref();
        if !self.programs.contains_key(&index) && !self.failed.contains_key(&index) {
            match self.compile(gl, SOURCES[index]) {
                Ok(program) => { self.programs.insert(index, program); }
                Err(log) => { self.failed.insert(index, log.lines().next().unwrap_or("it did not compile").to_string()); }
            }
        }
        let (Some(&program), Some(copy)) = (self.programs.get(&index), self.copy) else { return };
        let view = info.viewport_in_pixels();
        if view.width_px <= 0 || view.height_px <= 0 { return; }
        let shrink = (1280.0 / view.width_px as f32).min(1.0);
        let (w, h) = (((view.width_px as f32) * shrink) as i32, ((view.height_px as f32) * shrink) as i32);
        self.resize(gl, w.max(1), h.max(1));
        if self.targets.len() < 2 { return; }
        if self.showing != Some(index) {
            for &(fb, _) in &self.targets {
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
                gl.clear_color(0.0, 0.0, 0.0, 1.0);
                gl.clear(glow::COLOR_BUFFER_BIT);
            }
            self.showing = Some(index);
        }
        gl.disable(glow::SCISSOR_TEST);
        gl.disable(glow::BLEND);
        gl.bind_vertex_array(self.vao);
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D, self.data);
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
        gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::R8 as i32, BANDS as i32, 2, 0, glow::RED, glow::UNSIGNED_BYTE, Some(&inputs.data));
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 4);
        let (target, previous) = (self.targets[self.flip], self.targets[1 - self.flip]);
        gl.active_texture(glow::TEXTURE1);
        gl.bind_texture(glow::TEXTURE_2D, Some(previous.1));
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
        gl.draw_arrays(glow::TRIANGLES, 0, 3);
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
        gl.active_texture(glow::TEXTURE1);
        gl.bind_texture(glow::TEXTURE_2D, None);
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D, None);
        self.flip = 1 - self.flip;
    }
}
