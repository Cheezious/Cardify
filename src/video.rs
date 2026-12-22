// Plays a music video inside the app. ffmpeg does the decoding: one copy sends pictures, one sends sound.
use crate::ui::{self, Icon};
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

pub fn ffmpeg_found() -> Option<PathBuf> {
    let path = program("ffmpeg");
    if path.is_file() { return Some(path); }
    let ok = command("ffmpeg").arg("-version").stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success());
    ok.then_some(path)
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
    sound_only: bool,
}

impl Player {
    pub fn new(path: PathBuf, handle: OutputStreamHandle, start: f32, speed: f32) -> Option<Self> {
        let info = probe(&path);
        Self::open(path, handle, start, speed, info, false)
    }

    fn open(path: PathBuf, handle: OutputStreamHandle, start: f32, speed: f32, info: Probe, sound_only: bool) -> Option<Self> {
        let size = frame_size(&info);
        let fps = if info.fps > 1.0 { info.fps.min(MAX_FPS) } else { FALLBACK_FPS };
        let filter = format!("setpts=PTS/{speed},fps={fps},scale={}:{}:flags=bicubic,setsar=1", size.0, size.1);
        let mut children = Vec::new();
        let frames = if sound_only && info.sound {
            sync_channel(1).1
        } else {
            let mut picture = run(&path, start, &["-an", "-sn", "-dn", "-vf", &filter, "-f", "rawvideo", "-pix_fmt", "rgb24"])?;
            let frames = pieces(&mut picture, size.0 * size.1 * 3, 6);
            children.push(picture);
            frames
        };
        let sound_only = sound_only && info.sound;
        let sink = Sink::try_new(&handle).ok()?;
        if info.sound {
            let tempo = format!("atempo={speed}");
            if let Some(mut audio) = run(&path, start, &["-vn", "-sn", "-dn", "-af", &tempo, "-ac", "2", "-ar", "44100", "-f", "s16le"]) {
                sink.append(Sound { input: pieces(&mut audio, 4096, 32), piece: vec![], at: 0 });
                children.push(audio);
            }
        }
        Some(Self { length: info.length, dragged: None, path, handle, children, frames, sink, texture: None, start, shown: 0, clock: 0.0, ended: false, speed, info, size, fps, sound_only })
    }

    pub fn toggle(&self) {
        if self.sink.is_paused() { self.sink.play() } else { self.sink.pause() }
    }

    pub fn size(&self) -> (f32, f32) { (self.size.0 as f32, self.size.1 as f32) }

    pub fn sound_only(&mut self) {
        if self.sound_only || !self.info.sound { return; }
        if let Some(new) = Player::open(self.path.clone(), self.handle.clone(), self.here(), self.speed, self.info, true) { *self = new; }
    }

    fn here(&self) -> f32 {
        let at = self.start + self.clock * self.speed;
        if self.length > 0.0 { at.min(self.length) } else { at }
    }

    pub fn tick(&mut self, ctx: &egui::Context, volume: f32) {
        self.sink.set_volume(volume);
        let paused = self.sink.is_paused();
        if !self.sink.empty() {
            self.clock = self.sink.get_pos().as_secs_f32();
        } else if !paused && !(self.ended && self.texture.is_some()) {
            self.clock += ctx.input(|i| i.stable_dt).min(0.1);
        }
        let time = self.clock;
        let mut newest = None;
        while !self.sound_only && self.shown <= (time * self.fps) as usize {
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
        ctx.request_repaint_after(Duration::from_millis(15));
    }

    pub fn view(&mut self, ui: &mut egui::Ui, place: Place, full: bool) -> Option<Ask> {
        let (mut ask, mut jump, mut faster) = (None, None, None);
        let paused = self.sink.is_paused();
        let here = self.here();
        let whole = ui.available_rect_before_wrap();
        let small = place == Place::Pip;
        let bar_h = if small { 0.0 } else { 54.0 };
        let screen = egui::Rect::from_min_max(whole.min, egui::pos2(whole.max.x, whole.max.y - bar_h));
        let hit = ui.allocate_rect(screen, egui::Sense::click());
        let round = if full || place != Place::Inline { 0.0 } else { 12.0 };
        ui.painter().rect_filled(screen, round, egui::Color32::BLACK);
        let (w, h) = self.size();
        let k = (screen.width() / w).min(screen.height() / h);
        let area = egui::Rect::from_center_size(screen.center(), egui::vec2(w * k, h * k));
        let mut flip = false;
        if self.sound_only {
            let mark = egui::Rect::from_center_size(screen.center() - egui::vec2(0.0, 18.0), egui::vec2(44.0, 44.0));
            ui::paint(ui.painter(), mark, Icon::Volume, egui::Color32::from_gray(170));
            ui.painter().text(screen.center() + egui::vec2(0.0, 22.0), egui::Align2::CENTER_CENTER, "Playing the sound only", ui::strong(15.0), egui::Color32::from_gray(200));
        } else { match &self.texture {
            Some(t) => { ui.painter().image(t.id(), area, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE); }
            None if self.ended => { ui.painter().text(screen.center(), egui::Align2::CENTER_CENTER, "Couldn't play this video. Is ffmpeg there? See Settings, Music videos.", egui::FontId::proportional(14.0), egui::Color32::GRAY); }
            None => { ui.put(egui::Rect::from_center_size(screen.center(), egui::vec2(28.0, 28.0)), egui::Spinner::new()); }
        } }
        if hit.double_clicked() && !small { ask = Some(Ask::Full); } else if hit.clicked() { self.toggle(); }
        let clock = |s: f32| format!("{}:{:02}", s as u32 / 60, s as u32 % 60);
        let row = |ui: &mut egui::Ui, jump: &mut Option<f32>| {
            if ui::icon_button(ui, Icon::Back, 32.0, false).on_hover_text("Back 5 seconds").clicked() { *jump = Some((here - 5.0).max(0.0)); }
            if ui::icon_button(ui, if paused { Icon::Play } else { Icon::Pause }, 34.0, false).on_hover_text(if paused { "Play" } else { "Pause" }).clicked() { self.toggle(); }
            if ui::icon_button(ui, Icon::Forward, 32.0, false).on_hover_text("Forward 5 seconds").clicked() {
                *jump = Some(if self.length > 0.0 { (here + 5.0).min((self.length - 1.0).max(0.0)) } else { here + 5.0 });
            }
        };
        if small {
            if ui.rect_contains_pointer(screen) {
                let strip = egui::Rect::from_min_max(egui::pos2(screen.min.x, screen.max.y - 44.0), screen.max);
                ui.painter().rect_filled(strip, 0.0, egui::Color32::from_black_alpha(150));
                let mut child = ui.child_ui(strip.shrink2(egui::vec2(8.0, 4.0)), egui::Layout::left_to_right(egui::Align::Center));
                row(&mut child, &mut jump);
                child.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui::icon_button(ui, Icon::Close, 30.0, false).on_hover_text("Stop the video").clicked() { ask = Some(Ask::Close); }
                    if ui::icon_button(ui, Icon::Shrink, 30.0, false).on_hover_text("Back into Cardify").clicked() { ask = Some(Ask::Inline); }
                });
            }
        } else {
            let strip = egui::Rect::from_min_max(egui::pos2(whole.min.x, screen.max.y), whole.max).shrink2(egui::vec2(6.0, 8.0));
            ui.allocate_rect(egui::Rect::from_min_max(egui::pos2(whole.min.x, screen.max.y), whole.max), egui::Sense::hover());
            let mut bar = ui.child_ui(strip, egui::Layout::left_to_right(egui::Align::Center));
            bar.spacing_mut().item_spacing.x = 8.0;
            row(&mut bar, &mut jump);
            if self.length > 0.0 {
                let mut pos = self.dragged.unwrap_or(here);
                bar.add_sized([44.0, 20.0], egui::Label::new(clock(pos)));
                let room = (bar.available_width() - 44.0 - 66.0 - 5.0 * 40.0).max(80.0);
                bar.scope(|ui| {
                    ui::slim_slider(ui, 4.0);
                    ui.spacing_mut().slider_width = room;
                    let line = ui.add(egui::Slider::new(&mut pos, 0.0..=self.length).show_value(false).trailing_fill(true));
                    if line.is_pointer_button_down_on() {
                        self.dragged = Some(pos);
                    } else if self.dragged.take().is_some() || line.changed() {
                        jump = Some(pos.min((self.length - 1.0).max(0.0)));
                    }
                });
                bar.add_sized([44.0, 20.0], egui::Label::new(clock(self.length)));
            }
            bar.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui::icon_button(ui, Icon::Close, 32.0, false).on_hover_text("Stop the video").clicked() { ask = Some(Ask::Close); }
                let (icon, tip) = if full { (Icon::Shrink, "Leave full screen (Esc)") } else { (Icon::Expand, "Full screen (double-click the video)") };
                if ui::icon_button(ui, icon, 32.0, full).on_hover_text(tip).clicked() { ask = Some(Ask::Full); }
                if place == Place::Window {
                    if ui::icon_button(ui, Icon::Shrink, 32.0, false).on_hover_text("Back into Cardify").clicked() { ask = Some(Ask::Inline); }
                } else if ui::icon_button(ui, Icon::PopOut, 32.0, false).on_hover_text("Open in its own window").clicked() { ask = Some(Ask::Window); }
                if ui::icon_button(ui, Icon::Pip, 32.0, false).on_hover_text("Picture in picture: a small window that stays on top").clicked() { ask = Some(Ask::Pip); }
                if self.info.sound {
                    let tip = if self.sound_only { "Show the picture again" } else { "Sound only: play just the song, without the picture" };
                    if ui::icon_button(ui, Icon::Volume, 32.0, self.sound_only).on_hover_text(tip).clicked() { flip = true; }
                }
                ui.add_space(4.0);
                egui::ComboBox::from_id_source(("video_speed", place as u8)).width(52.0).selected_text(format!("{}x", self.speed)).show_ui(ui, |ui| {
                    for speed in [0.5, 0.75, 1.0, 1.25, 1.5, 2.0] {
                        if ui.selectable_label(self.speed == speed, format!("{speed}x")).clicked() { faster = Some(speed); }
                    }
                });
            });
        }
        if jump.is_some() || faster.is_some() || flip {
            let to = jump.unwrap_or(here);
            if let Some(new) = Player::open(self.path.clone(), self.handle.clone(), to, faster.unwrap_or(self.speed), self.info, self.sound_only != flip) {
                if paused { new.sink.pause(); }
                *self = new;
            }
        }
        ask
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Place { Inline, Window, Pip }

#[derive(Clone, Copy, PartialEq)]
pub enum Ask { Inline, Window, Pip, Full, Close }

impl Drop for Player {
    fn drop(&mut self) {
        for child in &mut self.children {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}
