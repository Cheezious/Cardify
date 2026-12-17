// Plays a music video inside the app. ffmpeg does the decoding: one copy sends pictures, one sends sound.
use eframe::egui;
use rodio::{OutputStreamHandle, Sink, Source};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{sync_channel, Receiver, TryRecvError};
use std::time::Duration;

const W: usize = 640;
const H: usize = 360;
const FPS: f32 = 24.0;

fn ffmpeg() -> PathBuf {
    // beside the app first, then where Homebrew puts it (apps opened from Finder can't see that)
    let name = if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" };
    let beside = std::env::current_exe().ok().and_then(|e| Some(e.parent()?.join(name)));
    beside.into_iter()
        .chain(["/opt/homebrew/bin/ffmpeg", "/usr/local/bin/ffmpeg"].map(PathBuf::from))
        .find(|p| p.is_file())
        .unwrap_or_else(|| name.into())
}

fn run(path: &Path, from: f32, args: &[&str]) -> Option<Child> {
    let mut c = Command::new(ffmpeg());
    c.args(["-v", "quiet", "-nostdin", "-ss", &from.to_string(), "-i"]).arg(path).args(args).arg("pipe:1");
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000); // no black console window
    c.stdout(Stdio::piped()).spawn().ok()
}

// ffmpeg prints "Duration: 00:03:25.40" when asked about a file
fn length(path: &Path) -> f32 {
    let mut c = Command::new(ffmpeg());
    c.args(["-hide_banner", "-nostdin", "-i"]).arg(path);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000);
    let Ok(out) = c.output() else { return 0.0 };
    let text = String::from_utf8_lossy(&out.stderr);
    let Some(found) = text.split("Duration: ").nth(1).and_then(|t| t.split(',').next()) else { return 0.0 };
    found.split(':').try_fold(0.0, |total, part| part.parse::<f32>().map(|v| total * 60.0 + v)).unwrap_or(0.0)
}

// reads fixed-size pieces on another thread so the app never freezes
fn pieces(child: &mut Child, size: usize, keep: usize) -> Receiver<Vec<u8>> {
    let (send, receive) = sync_channel(keep);
    if let Some(mut out) = child.stdout.take() {
        std::thread::spawn(move || loop {
            let mut piece = vec![0; size];
            if out.read_exact(&mut piece).is_err() || send.send(piece).is_err() { break; }
        });
    }
    receive
}

struct Sound { input: Receiver<Vec<u8>>, piece: Vec<u8>, at: usize }

impl Iterator for Sound {
    type Item = i16;
    fn next(&mut self) -> Option<i16> {
        if self.at >= self.piece.len() {
            self.piece = self.input.recv().ok()?;
            self.at = 0;
        }
        let sample = i16::from_le_bytes([self.piece[self.at], self.piece[self.at + 1]]);
        self.at += 2;
        Some(sample)
    }
}

impl Source for Sound {
    fn current_frame_len(&self) -> Option<usize> { None }
    fn channels(&self) -> u16 { 2 }
    fn sample_rate(&self) -> u32 { 44100 }
    fn total_duration(&self) -> Option<Duration> { None }
}

pub struct Player {
    path: PathBuf,
    handle: OutputStreamHandle,
    children: Vec<Child>,
    frames: Receiver<Vec<u8>>,
    sink: Sink,
    texture: Option<egui::TextureHandle>,
    start: f32,
    shown: usize,
    silent_clock: f32,
    ended: bool,
    speed: f32,
    length: f32,
    dragged: Option<f32>,
}

impl Player {
    pub fn new(path: PathBuf, handle: OutputStreamHandle, start: f32, speed: f32) -> Option<Self> {
        // the picture and the sound are both sped up or slowed down by ffmpeg, so the voice keeps its pitch
        let filter = format!("setpts=PTS/{speed},fps={FPS},scale={W}:{H}:force_original_aspect_ratio=decrease,pad={W}:{H}:-1:-1");
        let mut picture = run(&path, start, &["-an", "-vf", &filter, "-f", "rawvideo", "-pix_fmt", "rgba"])?;
        let tempo = format!("atempo={speed}");
        let mut audio = run(&path, start, &["-vn", "-af", &tempo, "-ac", "2", "-ar", "44100", "-f", "s16le"])?;
        let frames = pieces(&mut picture, W * H * 4, 8);
        let sink = Sink::try_new(&handle).ok()?;
        sink.append(Sound { input: pieces(&mut audio, 4096, 32), piece: vec![], at: 0 });
        let length = length(&path);
        Some(Self { length, dragged: None, path, handle, children: vec![picture, audio], frames, sink, texture: None, start, shown: 0, silent_clock: 0.0, ended: false, speed })
    }

    pub fn toggle(&self) {
        if self.sink.is_paused() { self.sink.play() } else { self.sink.pause() }
    }

    // draws the video window; returns false once it has been closed
    pub fn show(&mut self, ctx: &egui::Context, volume: f32) -> bool {
        self.sink.set_volume(volume);
        let paused = self.sink.is_paused();
        // pictures follow the sound; a video without sound uses the screen's clock
        let mut time = self.sink.get_pos().as_secs_f32();
        if self.sink.empty() && !paused {
            self.silent_clock += ctx.input(|i| i.stable_dt).min(0.1);
            time = time.max(self.silent_clock);
        }
        let mut newest = None;
        while self.shown <= (time * FPS) as usize {
            match self.frames.try_recv() {
                Ok(frame) => { newest = Some(frame); self.shown += 1; }
                Err(TryRecvError::Disconnected) => { self.ended = true; break; }
                Err(TryRecvError::Empty) => break,
            }
        }
        if let Some(frame) = newest {
            let image = egui::ColorImage::from_rgba_unmultiplied([W, H], &frame);
            match &mut self.texture {
                Some(t) => t.set(image, Default::default()),
                None => self.texture = Some(ctx.load_texture("video", image, Default::default())),
            }
        }
        let (mut open, mut jump, mut faster) = (true, None, None);
        // time inside the original video; at other speeds this runs faster or slower than the clock
        let here = if self.length > 0.0 { (self.start + time * self.speed).min(self.length) } else { self.start + time * self.speed };
        egui::Window::new("Music video").open(&mut open).default_width(W as f32).show(ctx, |ui| {
            match &self.texture {
                Some(t) => {
                    let width = ui.available_width().clamp(320.0, 1280.0);
                    ui.image(egui::load::SizedTexture::new(t.id(), egui::vec2(width, width * H as f32 / W as f32)));
                }
                None if self.ended => { ui.label("Couldn't play this. Is ffmpeg installed?"); }
                None => { ui.spinner(); }
            }
            let now = here;
            let clock = |s: f32| format!("{}:{:02}", s as u32 / 60, s as u32 % 60);
            // progress bar: the video jumps once you let go
            if self.length > 0.0 {
                let mut pos = self.dragged.unwrap_or(now);
                ui.horizontal(|ui| {
                    ui.label(clock(pos));
                    ui.spacing_mut().slider_width = (ui.available_width() - 60.0).max(100.0);
                    let bar = ui.add(egui::Slider::new(&mut pos, 0.0..=self.length).show_value(false).trailing_fill(true));
                    if bar.is_pointer_button_down_on() {
                        self.dragged = Some(pos);
                    } else if self.dragged.take().is_some() || bar.changed() {
                        jump = Some(pos.min((self.length - 1.0).max(0.0)));
                    }
                    ui.label(clock(self.length));
                });
            }
            ui.horizontal(|ui| {
                if ui.button("⏪ 5s").clicked() { jump = Some((now - 5.0).max(0.0)); }
                if ui.button(if paused { "▶ Play" } else { "⏸ Pause" }).clicked() { self.toggle(); }
                if ui.button("5s ⏩").clicked() { jump = Some(now + 5.0); }
                egui::ComboBox::from_id_source("video_speed").selected_text(format!("{}x", self.speed)).show_ui(ui, |ui| {
                    for speed in [0.5, 0.75, 1.0, 1.25, 1.5, 2.0] {
                        if ui.selectable_label(self.speed == speed, format!("{speed}x")).clicked() { faster = Some(speed); }
                    }
                });
            });
        });
        if jump.is_some() || faster.is_some() {
            let to = jump.unwrap_or(here);
            if let Some(new) = Player::new(self.path.clone(), self.handle.clone(), to, faster.unwrap_or(self.speed)) {
                if paused { new.sink.pause(); }
                *self = new;
            }
        }
        ctx.request_repaint_after(Duration::from_millis(15));
        open
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        for child in &mut self.children {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}
