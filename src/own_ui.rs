#[cfg(target_os = "android")]
use crate::android::rfd;
use crate::own::{self, Design, Ground, Kind, Middle};
use crate::ui::{self, Icon};
use crate::{cover_bytes, visualizer, App};
use eframe::egui;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Arc;

const FILES: bool = cfg!(not(target_os = "android"));

fn key(of: impl Hash) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    of.hash(&mut h);
    h.finish()
}

fn weak(ui: &mut egui::Ui, text: &str) { ui.label(egui::RichText::new(text).size(12.5).color(ui.visuals().weak_text_color())); }

fn title(ui: &mut egui::Ui, text: &str) {
    ui.add_space(8.0);
    ui.label(egui::RichText::new(text).font(ui::strong(13.5)).color(ui.visuals().strong_text_color()));
}

fn slide(ui: &mut egui::Ui, name: &str, tip: &str, value: &mut f32, range: std::ops::RangeInclusive<f32>) -> bool {
    ui.label(name);
    let moved = ui.add(egui::Slider::new(value, range).show_value(false)).on_hover_text(tip).changed();
    ui.end_row();
    moved
}

impl App {
    pub fn stage(&mut self, ctx: &egui::Context) -> visualizer::Stage {
        let cover = self.now_cover(ctx);
        let kind = self.own_at.and_then(|n| self.owns.get(n)).map(|o| o.kind.clone());
        let mut stage = visualizer::Stage { cover, editing: self.own_edit, ..Default::default() };
        if let Some(Kind::Design(d)) = &kind {
            stage.middle = match &d.middle {
                Middle::Cover => cover.map(|t| (t, egui::Vec2::splat(0.5))),
                Middle::Picture(name) => self.own_picture(ctx, name),
                Middle::Nothing => None,
            };
            stage.ground = self.own_ground(d);
            if d.title { stage.title = self.now.and_then(|i| self.songs.get(i)).map(|s| (s.name.clone(), s.artist.clone())); }
        }
        stage.own = kind;
        stage
    }

    fn own_picture(&mut self, ctx: &egui::Context, name: &str) -> Option<(egui::TextureId, egui::Vec2)> {
        self.own_pics.entry(name.to_string()).or_insert_with(|| own::open_picture(name, 768).map(|p| {
            let half = own::round_uv(&p);
            (ctx.load_texture(format!("own {name}"), p, egui::TextureOptions::LINEAR), half)
        })).as_ref().map(|(t, half)| (t.id(), *half))
    }

    fn own_ground(&mut self, d: &Design) -> Option<(u64, Arc<egui::ColorImage>)> {
        let song = self.now.and_then(|i| self.songs.get(i));
        let key = match &d.ground {
            Ground::Dark => return None,
            Ground::Cover => key(("cover", song?.art)),
            Ground::Picture(name) => key(("picture", name)),
        };
        if self.own_ground.as_ref().map(|(k, _)| *k) != Some(key) {
            let picture = match &d.ground {
                Ground::Cover => cover_bytes(&song?.path).and_then(|b| ui::blurred(&b, 3.0)),
                Ground::Picture(name) => own::open_picture(name, 1920),
                Ground::Dark => None,
            };
            self.own_ground = Some((key, Arc::new(picture.unwrap_or_else(|| egui::ColorImage::new([1, 1], egui::Color32::BLACK)))));
        }
        self.own_ground.clone()
    }

    pub fn own_choose(&mut self, path: &Path) {
        self.owns = own::all();
        self.own_at = self.owns.iter().position(|o| o.path == path);
        self.own_delete = false;
        self.own_remember();
    }

    pub fn own_remember(&mut self) {
        self.prefs.own_visualizer = self.own_at.and_then(|n| self.owns.get(n)).and_then(|o| o.path.file_name()).map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        self.prefs.visualizer = self.visual.current;
        self.save_prefs();
    }

    fn own_made(&mut self, made: Result<PathBuf, String>, edit: bool) {
        match made {
            Ok(path) => {
                self.own_note.clear();
                self.own_choose(&path);
                self.own_edit = edit;
            }
            Err(problem) => { self.status = problem; }
        }
    }

    pub fn own_add_files(&mut self, files: &[PathBuf]) {
        for file in files { self.own_made(own::add(file), false); }
    }

    pub fn own_drop(&mut self, files: &[PathBuf]) -> bool {
        let picture = |p: &&PathBuf| p.extension().and_then(|e| e.to_str()).is_some_and(|e| ["png", "jpg", "jpeg"].contains(&e.to_lowercase().as_str()));
        let (Some(file), true, Some(at)) = (files.iter().find(picture), self.own_edit, self.own_at) else { return false };
        let made = own::add_picture(file);
        let Some(own::Own { kind: Kind::Design(d), .. }) = self.owns.get_mut(at) else { return false };
        match made {
            Ok(name) if name.ends_with(".png") => d.middle = Middle::Picture(name),
            Ok(name) => d.ground = Ground::Picture(name),
            Err(problem) => { self.own_note = problem; return true; }
        }
        self.own_dirty = true;
        true
    }

    pub fn own_menu(&mut self, ui: &mut egui::Ui) {
        let id = ui.make_persistent_id("own_menu");
        let open = ui.memory(|m| m.is_popup_open(id));
        let mut spot = ui::icon_button(ui, Icon::Plus, 32.0, open);
        if !open { spot = spot.on_hover_text("Add your own visualizer"); }
        if spot.clicked() { ui.memory_mut(|m| m.toggle_popup(id)); }
        egui::popup::popup_below_widget(ui, id, &spot, |ui| {
            ui.set_min_width(230.0);
            ui.style_mut().wrap = Some(false);
            if ui.selectable_label(false, "Make your own").on_hover_text("Pick a style, your pictures, colours and how it moves. No code").clicked() {
                self.own_made(own::new_design(), true);
            }
            if FILES && ui.selectable_label(false, "Add a shader file...").on_hover_text("A .frag, .glsl or .fs file, or a .visual someone shared").clicked() {
                if let Some(files) = rfd::FileDialog::new().add_filter("Visualizer", &own::SHADERS).pick_files() { self.own_add_files(&files); }
            }
            if ui.selectable_label(false, "Paste or write a shader").on_hover_text("Code from Shadertoy works as it is").clicked() {
                self.own_made(own::new_shader(), true);
            }
            if ui.selectable_label(false, "Read the folder again").on_hover_text(own::dir().display().to_string()).clicked() {
                let now = self.own_at.and_then(|n| self.owns.get(n)).map(|o| o.path.clone()).unwrap_or_default();
                self.own_pics.clear();
                self.own_choose(&now);
            }
        });
    }

    fn own_choice(&mut self, ui: &mut egui::Ui, what: &str, on: bool) -> Option<String> {
        if !FILES { return None; }
        if !ui.selectable_label(on, "Picture...").on_hover_text("Upload any PNG or JPEG. Cardify keeps its own copy").clicked() { return None; }
        let file = rfd::FileDialog::new().add_filter("Picture", &["png", "jpg", "jpeg"]).pick_file()?;
        match own::add_picture(&file) {
            Ok(name) => { self.own_note.clear(); Some(name) }
            Err(problem) => { self.own_note = format!("{what}: {problem}"); None }
        }
    }

    pub fn own_panel(&mut self, ui: &mut egui::Ui, failed: Option<String>) {
        let Some(mut one) = self.own_at.and_then(|n| self.owns.get(n)).cloned() else { return };
        let was = one.clone();
        let mut remove = false;
        egui::ScrollArea::vertical().id_source("own_panel").auto_shrink([false, false]).show(ui, |ui| {
            ui.set_width(ui.available_width() - 12.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Your visualizer").font(ui::strong(16.0)).color(ui.visuals().strong_text_color()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui::icon_button(ui, Icon::Close, 28.0, false).on_hover_text("Close this panel").clicked() { self.own_edit = false; }
                });
            });
            ui.add(egui::TextEdit::singleline(&mut one.name).id(egui::Id::new("own_name")).hint_text("Name").desired_width(f32::INFINITY).margin(egui::vec2(8.0, 6.0)));
            match &mut one.kind {
                Kind::Design(d) => self.own_design(ui, d),
                Kind::Shader { text, .. } => {
                    title(ui, "Code");
                    weak(ui, "Shadertoy code works as it is: iChannel0 is the song. Cardify's own inputs (R, T, B, M, H, L, K, S, P) work too. It updates as you type.");
                    ui.add_space(4.0);
                    let edited = ui.add(egui::TextEdit::multiline(text).id(egui::Id::new("own_code")).code_editor().desired_width(f32::INFINITY).desired_rows(18)).changed();
                    if edited { one.kind = own::shader(&text.clone()); }
                }
            }
            if let Some(problem) = &failed {
                title(ui, "It couldn't start");
                ui.label(egui::RichText::new(problem).monospace().size(11.5).color(egui::Color32::from_rgb(236, 112, 99)));
            }
            if !self.own_note.is_empty() {
                ui.add_space(6.0);
                ui.label(self.own_note.clone());
            }
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if !self.own_delete {
                    if ui.button("Delete").clicked() { self.own_delete = true; }
                } else {
                    ui.label("Delete it for good?");
                    if ui.button("Delete").clicked() { remove = true; }
                    if ui.button("Keep").clicked() { self.own_delete = false; }
                }
            });
            ui.add_space(6.0);
        });
        let Some(at) = self.own_at else { return };
        if one != was {
            self.own_dirty = true;
            self.owns[at] = one;
        }
        if remove {
            let _ = std::fs::remove_file(&self.owns[at].path);
            self.owns.remove(at);
            (self.own_at, self.own_edit, self.own_delete, self.own_dirty) = (None, false, false, false);
            self.own_remember();
            return;
        }
        if !self.own_edit { self.own_delete = false; }
        let busy = ui.input(|i| i.pointer.any_down()) || (self.own_edit && ui.ctx().wants_keyboard_input());
        if self.own_dirty && !busy {
            self.own_dirty = false;
            let one = &mut self.owns[at];
            let renamed = if matches!(one.kind, Kind::Shader { .. }) { own::rename_shader(one) } else { Ok(()) };
            if let Err(problem) = renamed.and_then(|_| own::save(one)) { self.own_note = problem; }
            self.own_remember();
        }
    }

    pub fn own_flush(&mut self) {
        if !std::mem::take(&mut self.own_dirty) { return; }
        let Some(one) = self.own_at.and_then(|n| self.owns.get_mut(n)) else { return };
        if matches!(one.kind, Kind::Shader { .. }) { let _ = own::rename_shader(one); }
        let _ = own::save(one);
        self.own_remember();
    }

    fn own_design(&mut self, ui: &mut egui::Ui, d: &mut Design) {
        title(ui, "Style");
        egui::ComboBox::from_id_source("own_style").width(ui.available_width() - 8.0).selected_text(own::STYLES[d.style]).show_ui(ui, |ui| {
            for (n, name) in own::STYLES.iter().enumerate() { ui.selectable_value(&mut d.style, n, *name); }
        });
        title(ui, "Middle");
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut d.middle, Middle::Cover, "Album art");
            ui.selectable_value(&mut d.middle, Middle::Nothing, "Nothing");
            if let Some(name) = self.own_choice(ui, "Middle", matches!(d.middle, Middle::Picture(_))) { d.middle = Middle::Picture(name); }
        });
        title(ui, "Background");
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut d.ground, Ground::Dark, "Dark");
            ui.selectable_value(&mut d.ground, Ground::Cover, "Album art");
            if let Some(name) = self.own_choice(ui, "Background", matches!(d.ground, Ground::Picture(_))) { d.ground = Ground::Picture(name); }
        });
        title(ui, "Colours");
        ui.horizontal_wrapped(|ui| {
            ui.color_edit_button_srgb(&mut d.low);
            ui.color_edit_button_srgb(&mut d.high);
            ui.add_space(4.0);
            for (low, high, tip) in [
                ([112, 56, 222], [72, 230, 160], "Violet and green"), ([20, 80, 255], [40, 230, 255], "Blue"), ([255, 60, 20], [255, 200, 70], "Fire"),
                ([255, 20, 90], [60, 90, 255], "Neon"), ([255, 255, 255], [255, 255, 255], "White"),
            ] {
                let (spot, hit) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::click());
                let (left, right) = spot.split_left_right_at_fraction(0.5);
                let tone = |c: [u8; 3]| egui::Color32::from_rgb(c[0], c[1], c[2]);
                ui.painter().rect_filled(left, egui::Rounding { nw: 6.0, sw: 6.0, ne: 0.0, se: 0.0 }, tone(low));
                ui.painter().rect_filled(right, egui::Rounding { nw: 0.0, sw: 0.0, ne: 6.0, se: 6.0 }, tone(high));
                ui.painter().rect_stroke(spot, 6.0, egui::Stroke::new(1.0_f32, ui.visuals().weak_text_color().gamma_multiply(0.5)));
                if hit.on_hover_text(tip).clicked() { (d.low, d.high) = (low, high); }
            }
        });
        title(ui, "Movement");
        let sphere = d.style == 0;
        let room = (ui.available_width() - 104.0).clamp(80.0, 260.0);
        egui::Grid::new("own_sliders").num_columns(2).spacing([12.0, 7.0]).show(ui, |ui| {
            ui.spacing_mut().slider_width = room;
            ui::slim_slider(ui, 4.0);
            ui.visuals_mut().selection.bg_fill = ui.ctx().style().visuals.selection.bg_fill;
            slide(ui, "Reaction", "How strongly it answers the music", &mut d.react, 0.3..=2.5);
            slide(ui, "Smoothing", "Left is snappy, right is gentle", &mut d.smooth, 0.0..=1.0);
            if d.style != 5 && d.style != 6 || d.middle != Middle::Nothing { slide(ui, "Size", "The size of the circle", &mut d.size, 0.08..=0.34); }
            if !sphere {
                slide(ui, "Length", "How far the shape reaches", &mut d.length, 0.2..=2.0);
                if d.style != 6 && d.style != 7 && d.style != 2 { slide(ui, "Detail", "How many bars or dots", &mut d.count, 16.0..=120.0); }
                if d.style != 2 { slide(ui, "Thickness", "How thick the bars, dots or lines are", &mut d.thick, 0.0..=1.0); }
                if d.style != 5 { slide(ui, "Turn", "Turns the shape", &mut d.turn, -180.0..=180.0); }
            }
            slide(ui, "Glow", "The light around the shape", &mut d.glow, 0.0..=1.5);
            slide(ui, "Particles", "The dots streaming outward", &mut d.dust, 0.0..=1.0);
            slide(ui, "Dim", "Darkens the background", &mut d.dim, 0.0..=0.9);
        });
        ui.add_space(4.0);
        ui.checkbox(&mut d.title, "Show the song and artist");
    }
}
