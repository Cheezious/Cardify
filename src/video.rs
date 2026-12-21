// Plays a music video inside the app. ffmpeg does the decoding: one copy sends pictures, one sends sound.
use eframe::egui;
use rodio::{OutputStreamHandle, Sink, Source};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{sync_channel, Receiver, TryRecvError};
use std::time::Duration;

const LONG_SIDE: f32 = 1280.0;
const MAX_FPS: f32 = 60.0;
const FALLBACK_FPS: f32 = 30.0;

fn places() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::env::var_os("CARDIFY_FFMPEG_DIR").map(PathBuf::from).into_iter().collect();
    if let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)) {
        dirs.push(dir.join("ffmpeg"));
        dirs.push(dir.join("../Resources/ffmpeg"));
        dirs.push(dir.join("../lib/cardify/ffmpeg"));
        dirs.push(dir);
    }
    dirs.extend(["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"].map(PathBuf::from));
    dirs
}

fn program(name: &str) -> PathBuf {
    let file = if cfg!(windows) { format!("{name}.exe") } else { name.to_string() };
    places().into_iter().map(|dir| dir.join(&file)).find(|p| p.is_file()).unwrap_or_else(|| file.into())
}

fn command(name: &str) -> Command {
    let mut c = Command::new(program(name));
    c.stdin(Stdio::null());
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000);
    c
}

fn run(path: &Path, from: f32, args: &[&str]) -> Option<Child> {
    command("ffmpeg").args(["-v", "quiet", "-nostdin", "-ss", &from.to_string(), "-i"]).arg(path).args(args).arg("pipe:1")
        .stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()
}

#[derive(Default, Clone, Copy)]
struct Probe { width: f32, height: f32, fps: f32, length: f32, sound: bool }

fn probe(path: &Path) -> Probe {
    probe_ffprobe(path).unwrap_or_else(|| probe_ffmpeg(path))
}

fn probe_ffprobe(path: &Path) -> Option<Probe> {
    let out = command("ffprobe")
        .args(["-v", "error", "-of", "flat=s=_", "-show_entries",
            "stream=codec_type,width,height,sample_aspect_ratio,avg_frame_rate,r_frame_rate:stream_tags=rotate:stream_side_data=rotation:format=duration"])
        .arg(path).output().ok()?;
    if !out.status.success() { return None; }
    let mut streams: std::collections::BTreeMap<usize, Vec<(String, String)>> = Default::default();
    let mut probe = Probe::default();
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let Some((key, value)) = line.split_once('=') else { continue };
        let value = value.trim().trim_matches('"').to_string();
        if key == "format_duration" { probe.length = value.parse().unwrap_or(0.0); continue; }
        let Some((index, field)) = key.strip_prefix("streams_stream_").and_then(|rest| rest.split_once('_')) else { continue };
        if let Ok(index) = index.parse() { streams.entry(index).or_default().push((field.to_string(), value)); }
    }
    let get = |fields: &[(String, String)], name: &str| fields.iter()
        .find(|(k, _)| k == name || k.ends_with(&format!("_{name}")))
        .map(|(_, v)| v.clone());
    let mut video = None;
    for fields in streams.values() {
        match get(fields, "codec_type").as_deref() {
            Some("video") if video.is_none() && get(fields, "width").is_some() => video = Some(fields.as_slice()),
            Some("audio") => probe.sound = true,
            _ => {}
        }
    }
    let fields = video?;
    let number = |name: &str| get(fields, name).and_then(|v| v.parse::<f32>().ok());
    let (width, height) = (number("width")?, number("height")?);
    let aspect = get(fields, "sample_aspect_ratio").map(|v| rate(&v.replace(':', "/"))).filter(|r| *r > 0.0).unwrap_or(1.0);
    let turn = number("rotation").or_else(|| number("rotate")).unwrap_or(0.0);
    probe.fps = ["avg_frame_rate", "r_frame_rate"].iter().filter_map(|n| get(fields, n)).map(|v| rate(&v)).find(|r| *r > 0.0).unwrap_or(0.0);
    (probe.width, probe.height) = upright(width * aspect, height, turn);
    Some(probe)
}

fn probe_ffmpeg(path: &Path) -> Probe {
    let mut probe = Probe::default();
    let Ok(out) = command("ffmpeg").args(["-hide_banner", "-nostdin", "-i"]).arg(path).output() else { return probe };
    let text = String::from_utf8_lossy(&out.stderr);
    if let Some(found) = text.split("Duration: ").nth(1).and_then(|t| t.split(',').next()) {
        probe.length = found.split(':').try_fold(0.0, |total, part| part.trim().parse::<f32>().map(|v| total * 60.0 + v)).unwrap_or(0.0);
    }
    probe.sound = text.lines().any(|l| l.contains("Stream #") && l.contains("Audio:"));
    if let Some(line) = text.lines().find(|l| l.contains("Stream #") && l.contains("Video:") && !l.contains("attached pic")) {
        let size = line.split([',', ' ']).filter_map(|part| part.split_once('x'))
            .filter_map(|(w, h)| Some((w.parse::<f32>().ok()?, h.parse::<f32>().ok()?)))
            .find(|(w, h)| *w > 0.0 && *h > 0.0 && *w < 16384.0 && *h < 16384.0);
        probe.fps = line.split(", ").find_map(|p| p.trim().strip_suffix(" fps")).and_then(|f| f.parse().ok()).unwrap_or(0.0);
        let turn = text.split("rotation of ").nth(1).and_then(|t| t.split_whitespace().next()).and_then(|t| t.parse().ok()).unwrap_or(0.0);
        if let Some((w, h)) = size { (probe.width, probe.height) = upright(w, h, turn); }
    }
    probe
}

fn rate(text: &str) -> f32 {
    match text.split_once('/') {
        Some((a, b)) => match (a.trim().parse::<f32>(), b.trim().parse::<f32>()) {
            (Ok(a), Ok(b)) if b > 0.0 => a / b,
            _ => 0.0,
        },
        None => text.trim().parse().unwrap_or(0.0),
    }
}

fn upright(width: f32, height: f32, turn: f32) -> (f32, f32) {
    if (turn.abs() / 90.0).round() as i32 % 2 == 1 { (height, width) } else { (width, height) }
}

fn frame_size(probe: &Probe) -> (usize, usize) {
    let (w, h) = if probe.width > 0.0 && probe.height > 0.0 { (probe.width, probe.height) } else { (LONG_SIDE, LONG_SIDE * 9.0 / 16.0) };
    let scale = (LONG_SIDE / w.max(h)).min(1.0);
    let even = |v: f32| (((v * scale) / 2.0).round() as usize * 2).max(2);
    (even(w), even(h))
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
    clock: f32,
    ended: bool,
    speed: f32,
    length: f32,
    dragged: Option<f32>,
    info: Probe,
    size: (usize, usize),
    fps: f32,
}

impl Player {
    pub fn new(path: PathBuf, handle: OutputStreamHandle, start: f32, speed: f32) -> Option<Self> {
        let info = probe(&path);
        Self::open(path, handle, start, speed, info)
    }

    fn open(path: PathBuf, handle: OutputStreamHandle, start: f32, speed: f32, info: Probe) -> Option<Self> {
        let size = frame_size(&info);
        let fps = if info.fps > 1.0 { info.fps.min(MAX_FPS) } else { FALLBACK_FPS };
        let filter = format!("setpts=PTS/{speed},fps={fps},scale={}:{}:flags=bicubic,setsar=1", size.0, size.1);
        let mut picture = run(&path, start, &["-an", "-sn", "-dn", "-vf", &filter, "-f", "rawvideo", "-pix_fmt", "rgb24"])?;
        let frames = pieces(&mut picture, size.0 * size.1 * 3, 6);
        let sink = Sink::try_new(&handle).ok()?;
        let mut children = vec![picture];
        if info.sound {
            let tempo = format!("atempo={speed}");
            if let Some(mut audio) = run(&path, start, &["-vn", "-sn", "-dn", "-af", &tempo, "-ac", "2", "-ar", "44100", "-f", "s16le"]) {
                sink.append(Sound { input: pieces(&mut audio, 4096, 32), piece: vec![], at: 0 });
                children.push(audio);
            }
        }
        Some(Self { length: info.length, dragged: None, path, handle, children, frames, sink, texture: None, start, shown: 0, clock: 0.0, ended: false, speed, info, size, fps })
    }

    pub fn toggle(&self) {
        if self.sink.is_paused() { self.sink.play() } else { self.sink.pause() }
    }

    // draws the video window; returns false once it has been closed
    pub fn show(&mut self, ctx: &egui::Context, volume: f32) -> bool {
        self.sink.set_volume(volume);
        let paused = self.sink.is_paused();
        if !self.sink.empty() {
            self.clock = self.sink.get_pos().as_secs_f32();
        } else if !paused && !(self.ended && self.texture.is_some()) {
            self.clock += ctx.input(|i| i.stable_dt).min(0.1);
        }
        let time = self.clock;
        let mut newest = None;
        while self.shown <= (time * self.fps) as usize {
            match self.frames.try_recv() {
                Ok(frame) => { newest = Some(frame); self.shown += 1; }
                Err(TryRecvError::Disconnected) => { self.ended = true; break; }
                Err(TryRecvError::Empty) => break,
            }
        }
        if let Some(frame) = newest {
            let image = egui::ColorImage::from_rgb([self.size.0, self.size.1], &frame);
            match &mut self.texture {
                Some(t) => t.set(image, Default::default()),
                None => self.texture = Some(ctx.load_texture("video", image, Default::default())),
            }
        }
        let (mut open, mut jump, mut faster) = (true, None, None);
        // time inside the original video; at other speeds this runs faster or slower than the clock
        let here = if self.length > 0.0 { (self.start + time * self.speed).min(self.length) } else { self.start + time * self.speed };
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        let tallest = (ctx.screen_rect().height() * 0.7).max(180.0);
        let opening = (w.min(tallest * w / h)).clamp(320.0, 960.0);
        egui::Window::new("Music video").open(&mut open).default_width(opening).show(ctx, |ui| {
            let fit = (ui.available_width().clamp(240.0, 1600.0) / w).min(tallest / h);
            let area = egui::vec2(w * fit, h * fit);
            match &self.texture {
                Some(t) => { ui.image(egui::load::SizedTexture::new(t.id(), area)); }
                None => {
                    ui.allocate_ui(area, |ui| {
                        ui.centered_and_justified(|ui| {
                            if self.ended { ui.label("Couldn't play this video. Is ffmpeg installed?"); } else { ui.spinner(); }
                        });
                    });
                }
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
                if ui.button("5s ⏩").clicked() {
                    jump = Some(if self.length > 0.0 { (now + 5.0).min((self.length - 1.0).max(0.0)) } else { now + 5.0 });
                }
                egui::ComboBox::from_id_source("video_speed").selected_text(format!("{}x", self.speed)).show_ui(ui, |ui| {
                    for speed in [0.5, 0.75, 1.0, 1.25, 1.5, 2.0] {
                        if ui.selectable_label(self.speed == speed, format!("{speed}x")).clicked() { faster = Some(speed); }
                    }
                });
            });
        });
        if jump.is_some() || faster.is_some() {
            let to = jump.unwrap_or(here);
            if let Some(new) = Player::open(self.path.clone(), self.handle.clone(), to, faster.unwrap_or(self.speed), self.info) {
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
