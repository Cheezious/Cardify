use eframe::egui::{self, Align2, Color32, FontFamily, FontId, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2};

pub const GROUND: Color32 = Color32::from_rgb(9, 9, 12);
pub const SURFACE: Color32 = Color32::from_rgb(19, 19, 24);
pub const SURFACE_2: Color32 = Color32::from_rgb(25, 25, 31);
pub const RAISED: Color32 = Color32::from_rgb(32, 32, 40);
pub const FIELD: Color32 = Color32::from_rgb(29, 29, 36);
pub const LINE: Color32 = Color32::from_rgb(38, 38, 47);
pub const LINE_2: Color32 = Color32::from_rgb(58, 58, 70);
pub const TEXT: Color32 = Color32::from_rgb(246, 246, 249);
pub const MUTED: Color32 = Color32::from_rgb(118, 118, 132);
pub const ACCENT: Color32 = Color32::from_rgb(52, 222, 150);
pub const ACCENTS: [(&str, [u8; 3]); 9] = [
    ("Green", [52, 222, 150]), ("Mint", [94, 234, 212]), ("Violet", [167, 105, 255]), ("Pink", [255, 77, 141]),
    ("Orange", [255, 128, 64]), ("Amber", [251, 191, 36]), ("Blue", [76, 140, 255]), ("Red", [244, 63, 94]),
    ("White", [240, 240, 240]),
];

pub fn ink_on(c: Color32) -> Color32 {
    let light = 0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32;
    if light > 170.0 { Color32::from_rgb(12, 12, 14) } else { Color32::WHITE }
}
pub const BLUE: Color32 = Color32::from_rgb(76, 92, 255);
pub const VIOLET: Color32 = Color32::from_rgb(164, 77, 255);
pub const ORANGE: Color32 = Color32::from_rgb(255, 110, 64);
pub const PODCAST: Color32 = Color32::from_rgb(150, 44, 208);

pub fn install_fonts(ctx: &egui::Context) {
    ctx.set_fonts(font_definitions());
    let mut style = (*ctx.style()).clone();
    style.text_styles.insert(egui::TextStyle::Heading, strong(24.0));
    style.text_styles.insert(egui::TextStyle::Body, FontId::proportional(14.0));
    style.text_styles.insert(egui::TextStyle::Button, FontId::proportional(14.0));
    style.text_styles.insert(egui::TextStyle::Small, FontId::proportional(11.5));
    style.spacing.scroll = egui::style::ScrollStyle::floating();
    ctx.set_style(style);
}

pub fn font_definitions() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert("inter".into(), egui::FontData::from_static(include_bytes!("../assets/fonts/Inter-Regular.ttf")));
    fonts.font_data.insert("inter-semibold".into(), egui::FontData::from_static(include_bytes!("../assets/fonts/Inter-SemiBold.ttf")));
    let mut world = Vec::new();
    for (n, path) in world_fonts().into_iter().enumerate() {
        let Ok(bytes) = std::fs::read(&path) else { continue };
        let name = format!("system-{n}");
        let mut data = egui::FontData::from_owned(bytes);
        data.index = 0;
        fonts.font_data.insert(name.clone(), data);
        world.push(name);
    }
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        if let Some(list) = fonts.families.get_mut(&family) { list.extend(world.iter().cloned()); }
    }
    let fallback: Vec<String> = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) { family.insert(0, "inter".into()); }
    let mut semibold = vec!["inter-semibold".to_string()];
    semibold.extend(fallback);
    fonts.families.insert(FontFamily::Name("semibold".into()), semibold);
    fonts
}

fn world_fonts() -> Vec<std::path::PathBuf> {
    let groups: &[&[&str]] = if cfg!(target_os = "macos") {
        &[&["/System/Library/Fonts/Supplemental/Arial Unicode.ttf", "/Library/Fonts/Arial Unicode.ttf",
            "/System/Library/Fonts/AppleSDGothicNeo.ttc", "/System/Library/Fonts/Hiragino Sans GB.ttc"]]
    } else if cfg!(target_os = "android") {
        &[&["/system/fonts/NotoSansCJK-Regular.ttc", "/system/fonts/DroidSansFallback.ttf"]]
    } else if cfg!(windows) {
        &[
            &["C:\\Windows\\Fonts\\malgun.ttf"],
            &["C:\\Windows\\Fonts\\YuGothR.ttc", "C:\\Windows\\Fonts\\meiryo.ttc", "C:\\Windows\\Fonts\\msgothic.ttc"],
            &["C:\\Windows\\Fonts\\msyh.ttc", "C:\\Windows\\Fonts\\simsun.ttc"],
            &["C:\\Windows\\Fonts\\seguisym.ttf"],
            &["C:\\Windows\\Fonts\\arial.ttf"],
        ]
    } else {
        &[
            &["/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
              "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc", "/usr/share/fonts/opentype/noto-cjk/NotoSansCJK-Regular.ttc",
              "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf", "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
              "/usr/share/fonts/wenquanyi/wqy-zenhei/wqy-zenhei.ttc"],
            &["/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf", "/usr/share/fonts/noto/NotoSans-Regular.ttf",
              "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", "/usr/share/fonts/TTF/DejaVuSans.ttf"],
        ]
    };
    groups.iter().filter_map(|group| group.iter().map(std::path::PathBuf::from).find(|p| p.is_file())).collect()
}

pub fn strong(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

pub fn studio() -> egui::Visuals {
    let mut v = egui::Visuals::dark();
    v.panel_fill = GROUND;
    v.window_fill = SURFACE;
    v.faint_bg_color = SURFACE_2;
    v.extreme_bg_color = FIELD;
    v.code_bg_color = FIELD;
    v.window_stroke = Stroke::new(1.0_f32, LINE);
    v.hyperlink_color = TEXT;
    v.selection.bg_fill = ACCENT;
    v.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.widgets.noninteractive.bg_fill = SURFACE;
    v.widgets.noninteractive.weak_bg_fill = SURFACE;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, LINE);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(226, 226, 233));
    v.widgets.inactive.bg_fill = RAISED;
    v.widgets.inactive.weak_bg_fill = RAISED;
    v.widgets.inactive.bg_stroke = Stroke::NONE;
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(226, 226, 233));
    v.widgets.hovered.bg_fill = Color32::from_rgb(44, 44, 55);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(44, 44, 55);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, LINE_2);
    v.widgets.hovered.fg_stroke = Stroke::new(1.5_f32, TEXT);
    v.widgets.active.bg_fill = Color32::from_rgb(56, 56, 70);
    v.widgets.active.weak_bg_fill = Color32::from_rgb(56, 56, 70);
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, LINE_2);
    v.widgets.active.fg_stroke = Stroke::new(1.5_f32, TEXT);
    v.widgets.open.weak_bg_fill = Color32::from_rgb(44, 44, 55);
    v.widgets.open.bg_fill = Color32::from_rgb(44, 44, 55);
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.rounding = egui::Rounding::same(8.0);
    }
    v.window_rounding = egui::Rounding::same(14.0);
    v.menu_rounding = egui::Rounding::same(12.0);
    v.window_shadow = egui::epaint::Shadow { offset: Vec2::new(0.0, 18.0), blur: 44.0, spread: 0.0, color: Color32::from_black_alpha(140) };
    v.popup_shadow = egui::epaint::Shadow { offset: Vec2::new(0.0, 12.0), blur: 32.0, spread: 0.0, color: Color32::from_black_alpha(120) };
    v.slider_trailing_fill = true;
    v
}

pub fn brand_mark(ctx: &egui::Context) -> egui::TextureHandle {
    brand_mark_for(ctx, ctx.style().visuals.dark_mode)
}

pub fn brand_mark_for(ctx: &egui::Context, dark: bool) -> egui::TextureHandle {
    let id = egui::Id::new(("cardify_mark", dark));
    if let Some(texture) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return texture;
    }
    let bytes: &[u8] = if dark { include_bytes!("../assets/icon/cardify-mark.png") } else { include_bytes!("../assets/icon/cardify-mark-light.png") };
    let picture = match image::load_from_memory(bytes) {
        Ok(p) => {
            let p = p.into_rgba8();
            egui::ColorImage::from_rgba_unmultiplied([p.width() as usize, p.height() as usize], p.as_raw())
        }
        Err(_) => egui::ColorImage::new([1, 1], Color32::TRANSPARENT),
    };
    let texture = ctx.load_texture("cardify_mark", picture, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, texture.clone()));
    texture
}

pub fn studio_spacing(style: &mut egui::Style) {
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    style.spacing.button_padding = Vec2::new(12.0, 6.0);
    style.spacing.interact_size.y = 28.0;
    style.spacing.menu_margin = egui::Margin::same(8.0);
    style.spacing.window_margin = egui::Margin::same(14.0);
    style.spacing.scroll = egui::style::ScrollStyle::floating();
}

pub struct Palette { pub ground: Color32, pub surface: Color32, pub field: Color32, pub raised: Color32, pub accent: Color32, pub hero: [Color32; 3] }

pub fn palette(theme: &str) -> Option<Palette> {
    match theme {
        "Studio" => Some(Palette {
            ground: GROUND, surface: SURFACE, field: FIELD, raised: RAISED, accent: ACCENT,
            hero: [Color32::from_rgb(92, 52, 190), Color32::from_rgb(40, 120, 150), Color32::from_rgb(36, 190, 120)],
        }),
        "Aurora" => Some(Palette {
            ground: Color32::from_rgb(16, 9, 30), surface: Color32::from_rgb(30, 18, 50), field: Color32::from_rgb(46, 30, 72),
            raised: Color32::from_rgb(52, 34, 80), accent: Color32::from_rgb(222, 72, 236),
            hero: [Color32::from_rgb(96, 52, 210), Color32::from_rgb(176, 50, 190), Color32::from_rgb(236, 72, 150)],
        }),
        "Ember" => Some(Palette {
            ground: Color32::from_rgb(22, 13, 13), surface: Color32::from_rgb(40, 22, 22), field: Color32::from_rgb(58, 34, 32),
            raised: Color32::from_rgb(66, 38, 36), accent: Color32::from_rgb(255, 112, 80),
            hero: [Color32::from_rgb(200, 64, 60), ORANGE, Color32::from_rgb(240, 160, 110)],
        }),
        "Mono" => Some(Palette {
            ground: Color32::from_rgb(8, 8, 8), surface: Color32::from_rgb(20, 20, 20), field: Color32::from_rgb(32, 32, 32),
            raised: Color32::from_rgb(38, 38, 38), accent: Color32::from_rgb(240, 240, 240),
            hero: [Color32::from_rgb(34, 34, 34), Color32::from_rgb(92, 92, 92), Color32::from_rgb(170, 170, 170)],
        }),
        _ => None,
    }
}

pub fn themed(theme: &str) -> Option<egui::Visuals> {
    let p = palette(theme)?;
    let mut v = studio();
    v.panel_fill = p.ground;
    v.window_fill = p.surface;
    v.faint_bg_color = p.field;
    v.extreme_bg_color = p.field;
    v.code_bg_color = p.field;
    v.selection.bg_fill = p.accent;
    v.selection.stroke = Stroke::new(1.0_f32, ink_on(p.accent));
    let lift = |c: Color32, n: u8| Color32::from_rgb(c.r().saturating_add(n), c.g().saturating_add(n), c.b().saturating_add(n));
    v.widgets.inactive.bg_fill = p.raised;
    v.widgets.inactive.weak_bg_fill = p.raised;
    v.widgets.hovered.bg_fill = lift(p.raised, 14);
    v.widgets.hovered.weak_bg_fill = lift(p.raised, 14);
    v.widgets.open.bg_fill = lift(p.raised, 14);
    v.widgets.open.weak_bg_fill = lift(p.raised, 14);
    v.widgets.active.bg_fill = lift(p.raised, 26);
    v.widgets.active.weak_bg_fill = lift(p.raised, 26);
    v.window_stroke = Stroke::new(1.0_f32, lift(p.surface, 22));
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, lift(p.surface, 22));
    Some(v)
}

#[derive(Clone, PartialEq)]
pub enum Backdrop { Theme, Plain, Cover, Picture(std::path::PathBuf), Colour([u8; 3]) }

#[derive(Clone, PartialEq)]
pub struct Prefs {
    pub backdrop: Backdrop, pub glass: f32, pub carousel: bool, pub visualizer: usize, pub own_visualizer: String,
    pub accent: Option<[u8; 3]>, pub blur: f32, pub dim: f32, pub desktop_frame: bool, pub grey: bool, pub volume: f32,
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs { backdrop: Backdrop::Theme, glass: 0.55, carousel: true, visualizer: crate::visualizer::PARTICLE_SPHERE, own_visualizer: String::new(), accent: None, blur: 7.0, dim: 0.22, desktop_frame: false, grey: false, volume: 0.8 }
    }
}

impl Prefs {
    pub fn from_text(text: &str) -> Prefs {
        let mut prefs = Prefs::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            match (key.trim(), value.trim()) {
                ("backdrop", "theme") => prefs.backdrop = Backdrop::Theme,
                ("backdrop", "none") => prefs.backdrop = Backdrop::Plain,
                ("backdrop", "cover") => prefs.backdrop = Backdrop::Cover,
                ("picture", path) if !path.is_empty() => prefs.backdrop = Backdrop::Picture(path.into()),
                ("colour", v) => {
                    let n: Vec<u8> = v.split_whitespace().filter_map(|x| x.parse().ok()).collect();
                    if n.len() == 3 { prefs.backdrop = Backdrop::Colour([n[0], n[1], n[2]]); }
                }
                ("monochrome", v) => prefs.grey = v == "yes",
                ("glass", v) => prefs.glass = v.parse::<f32>().unwrap_or(0.55).clamp(0.15, 0.95),
                ("albums", v) => prefs.carousel = v == "carousel",
                ("visualizer", v) => prefs.visualizer = v.parse::<usize>().map_or(crate::visualizer::PARTICLE_SPHERE, |n| n.saturating_sub(1)),
                ("own-visualizer", v) => prefs.own_visualizer = v.to_string(),
                ("accent", v) => {
                    let n: Vec<u8> = v.split_whitespace().filter_map(|x| x.parse().ok()).collect();
                    prefs.accent = (n.len() == 3).then(|| [n[0], n[1], n[2]]);
                }
                ("blur", v) => prefs.blur = v.parse::<f32>().unwrap_or(7.0).clamp(1.0, 16.0),
                ("dim", v) => prefs.dim = v.parse::<f32>().unwrap_or(0.35).clamp(0.0, 0.85),
                ("titlebar", v) => prefs.desktop_frame = v == "desktop",
                ("volume", v) => prefs.volume = v.parse::<f32>().unwrap_or(0.8).clamp(0.0, 1.0),
                _ => {}
            }
        }
        prefs
    }

    pub fn to_text(&self) -> String {
        let backdrop = match &self.backdrop {
            Backdrop::Theme => "backdrop=theme\n".to_string(),
            Backdrop::Plain => "backdrop=none\n".to_string(),
            Backdrop::Cover => "backdrop=cover\n".to_string(),
            Backdrop::Picture(path) => format!("picture={}\n", path.display()),
            Backdrop::Colour([r, g, b]) => format!("colour={r} {g} {b}\n"),
        };
        let accent = self.accent.map_or(String::new(), |[r, g, b]| format!("accent={r} {g} {b}\n"));
        format!("{backdrop}{accent}glass={}\nblur={}\ndim={}\nalbums={}\nvisualizer={}\nown-visualizer={}\ntitlebar={}\nmonochrome={}\nvolume={}\n", self.glass, self.blur, self.dim,
            if self.carousel { "carousel" } else { "row" }, self.visualizer + 1, self.own_visualizer, if self.desktop_frame { "desktop" } else { "own" },
            if self.grey { "yes" } else { "no" }, self.volume)
    }
}

fn painted(base: Color32, blobs: &[(Color32, f32, f32, f32)]) -> egui::ColorImage {
    let (w, h) = (320usize, 200usize);
    let mut pixels = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let (u, v) = (x as f32 / w as f32, y as f32 / h as f32);
            let mut c = [base.r() as f32, base.g() as f32, base.b() as f32];
            for &(blob, bx, by, r) in blobs {
                let d = ((u - bx) * 1.6).powi(2) + (v - by).powi(2);
                let k = (-d / (r * r)).exp();
                for (n, part) in [blob.r(), blob.g(), blob.b()].into_iter().enumerate() {
                    c[n] += (part as f32 - c[n]) * k;
                }
            }
            pixels.push(Color32::from_rgb(c[0] as u8, c[1] as u8, c[2] as u8));
        }
    }
    egui::ColorImage { size: [w, h], pixels }
}

pub fn theme_backdrop(theme: &str) -> Option<egui::ColorImage> {
    match theme {
        "Studio" => Some(painted(Color32::from_rgb(8, 6, 16), &[
            (Color32::from_rgb(112, 56, 222), 0.1, 0.02, 0.55), (Color32::from_rgb(58, 26, 128), 0.5, 0.55, 0.5),
            (Color32::from_rgb(22, 196, 124), 0.96, 0.96, 0.55), (Color32::from_rgb(34, 140, 132), 0.72, 0.12, 0.38),
            (Color32::from_rgb(150, 60, 200), 0.3, 0.95, 0.35),
        ])),
        "Aurora" => Some(painted(Color32::from_rgb(14, 7, 28), &[
            (Color32::from_rgb(200, 40, 140), 0.45, 0.12, 0.42), (Color32::from_rgb(112, 52, 206), 0.9, 0.3, 0.5),
            (Color32::from_rgb(70, 28, 140), 0.08, 0.85, 0.5), (Color32::from_rgb(236, 90, 176), 0.62, -0.05, 0.28),
        ])),
        "Ember" => Some(painted(Color32::from_rgb(26, 14, 15), &[
            (Color32::from_rgb(233, 140, 110), 0.18, -0.05, 0.5), (Color32::from_rgb(206, 72, 62), 0.82, 0.08, 0.5),
            (Color32::from_rgb(242, 160, 96), 0.5, 0.02, 0.3), (Color32::from_rgb(34, 18, 20), 0.5, 1.05, 0.55),
        ])),
        "Mono" => Some(painted(Color32::from_rgb(4, 4, 4), &[
            (Color32::from_rgb(78, 78, 78), 0.15, 0.05, 0.5), (Color32::from_rgb(30, 30, 30), 0.6, 0.55, 0.5),
            (Color32::from_rgb(120, 120, 120), 0.95, 0.95, 0.42),
        ])),
        _ => None,
    }
}

pub fn visuals_backdrop(v: &egui::Visuals) -> egui::ColorImage {
    let base = v.panel_fill;
    let a = v.selection.bg_fill;
    let b = v.hyperlink_color;
    let soft = |c: Color32, k: f32| Color32::from_rgb((c.r() as f32 * k) as u8, (c.g() as f32 * k) as u8, (c.b() as f32 * k) as u8);
    painted(base, &[(soft(a, 0.9), 0.1, 0.02, 0.55), (soft(b, 0.8), 0.95, 0.95, 0.55), (soft(a, 0.6), 0.78, 0.12, 0.38), (soft(b, 0.5), 0.3, 0.9, 0.4)])
}

pub fn solid([r, g, b]: [u8; 3]) -> egui::ColorImage {
    let lift = |c: u8| c.saturating_add(26);
    painted(Color32::from_rgb(r, g, b), &[(Color32::from_rgb(lift(r), lift(g), lift(b)), 0.2, 0.0, 0.6)])
}

pub fn greyed(mut picture: egui::ColorImage) -> egui::ColorImage {
    for p in picture.pixels.iter_mut() {
        let l = (0.299 * p.r() as f32 + 0.587 * p.g() as f32 + 0.114 * p.b() as f32) as u8;
        *p = Color32::from_rgba_premultiplied(l, l, l, p.a());
    }
    picture
}

pub fn short(text: &str, most: usize) -> String {
    if text.chars().count() <= most { return text.to_string(); }
    format!("{}...", text.chars().take(most).collect::<String>().trim_end())
}

pub fn thumbnail(path: &std::path::Path) -> Option<egui::ColorImage> {
    let picture = image::open(path).ok()?.thumbnail(96, 60).to_rgba8();
    Some(egui::ColorImage::from_rgba_unmultiplied([picture.width() as usize, picture.height() as usize], picture.as_raw()))
}

pub fn blurred(bytes: &[u8], sigma: f32) -> Option<egui::ColorImage> {
    let picture = image::load_from_memory(bytes).ok()?;
    let small = picture.resize(120, 120, image::imageops::FilterType::Triangle).to_rgba8();
    let soft = image::imageops::blur(&small, sigma);
    Some(egui::ColorImage::from_rgba_unmultiplied([soft.width() as usize, soft.height() as usize], soft.as_raw()))
}

pub fn paint_backdrop(ctx: &egui::Context, key: &str, make: impl FnOnce() -> Option<egui::ColorImage>, shade: f32) -> bool {
    let id = egui::Id::new("cardify_backdrop");
    let cached = ctx.data(|d| d.get_temp::<(String, Option<egui::TextureHandle>)>(id)).filter(|(k, _)| k == key);
    let texture = match cached {
        Some((_, texture)) => texture,
        None => {
            let texture = make().map(|picture| ctx.load_texture(format!("backdrop {key}"), picture, egui::TextureOptions::LINEAR));
            ctx.data_mut(|d| d.insert_temp(id, (key.to_string(), texture.clone())));
            texture
        }
    };
    let Some(texture) = texture else { return false };
    let screen = ctx.screen_rect();
    let [w, h] = texture.size().map(|n| n as f32);
    let (sx, sy) = (screen.width() / w, screen.height() / h);
    let scale = sx.max(sy);
    let (u, v) = ((screen.width() / (w * scale)) / 2.0, (screen.height() / (h * scale)) / 2.0);
    let uv = Rect::from_min_max(Pos2::new(0.5 - u, 0.5 - v), Pos2::new(0.5 + u, 0.5 + v));
    let painter = ctx.layer_painter(egui::LayerId::background());
    painter.image(texture.id(), screen, uv, Color32::WHITE);
    let veil = if ctx.style().visuals.dark_mode { Color32::from_black_alpha((shade * 255.0) as u8) } else { Color32::from_white_alpha(((shade + 0.45).min(0.9) * 255.0) as u8) };
    painter.rect_filled(screen, 0.0, veil);
    true
}

pub fn set_glass(ctx: &egui::Context, glass: Option<f32>) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("cardify_glass"), glass));
}

pub fn panel(ctx: &egui::Context, inner: f32) -> egui::Frame {
    let v = ctx.style().visuals.clone();
    let glass = ctx.data(|d| d.get_temp::<Option<f32>>(egui::Id::new("cardify_glass"))).flatten();
    let frame = egui::Frame::none().rounding(18.0).inner_margin(egui::Margin::same(inner)).outer_margin(egui::Margin::same(8.0));
    match glass {
        Some(alpha) => {
            let f = v.window_fill;
            let frost = |c: u8| c.saturating_add(((255 - c) as f32 * 0.09) as u8);
            frame
                .fill(Color32::from_rgba_unmultiplied(frost(f.r()), frost(f.g()), frost(f.b()), (alpha * 0.92 * 255.0) as u8))
                .stroke(Stroke::new(1.0_f32, if v.dark_mode { Color32::from_white_alpha(26) } else { Color32::from_black_alpha(22) }))
                .shadow(egui::epaint::Shadow { offset: Vec2::new(0.0, 14.0), blur: 40.0, spread: 0.0, color: Color32::from_black_alpha(if v.dark_mode { 90 } else { 28 }) })
        }
        None => frame.fill(v.window_fill).stroke(Stroke::new(1.0_f32, v.widgets.noninteractive.bg_stroke.color)),
    }
}

pub fn glass_panel<R>(ui: &mut Ui, ctx: &egui::Context, inner: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let shown = panel(ctx, inner).show(ui, add);
    sheen(ui, shown.response.rect.shrink(8.0));
    shown.inner
}

fn sheen(ui: &Ui, rect: Rect) {
    if ui.ctx().data(|d| d.get_temp::<Option<f32>>(egui::Id::new("cardify_glass"))).flatten().is_none() { return; }
    let dark = ui.visuals().dark_mode;
    let steps = 14;
    let reach = 84.0_f32.min(rect.height() * 0.6);
    for step in 0..steps {
        let y0 = rect.top() - 1.0 + reach * step as f32 / steps as f32;
        let y1 = rect.top() - 1.0 + reach * (step + 1) as f32 / steps as f32;
        let fade = 1.0 - step as f32 / steps as f32;
        let band = Rect::from_min_max(Pos2::new(rect.left() - 2.0, y0), Pos2::new(rect.right() + 2.0, y1));
        let a = ((if dark { 120.0 } else { 220.0 }) * fade * fade) as u8;
        ui.painter().with_clip_rect(band.intersect(ui.clip_rect())).rect_stroke(rect, 18.0, Stroke::new(1.2_f32, Color32::from_white_alpha(a)));
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Icon {
    Home, Sparkle, Heart, HeartFill, Clock, Disc, Stack, Chart, Person, Film, Folder, Gift, Plus, Play, Pause, Prev, Next,
    Back, Forward, Stop, Shuffle, Repeat, Volume, Search, Gear, Refresh, Card, Check, Close, Link,
    ChevronLeft, ChevronRight, ChevronUp, ChevronDown, Grip, Wave, Dj, PopOut, Pip, Expand, Shrink, Upload, Save,
}

pub fn dialog<R>(ctx: &egui::Context, title: &str, open: &mut bool, width: f32, add: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    if !*open { return None; }
    let mut keep = true;
    let frame = egui::Frame::window(&ctx.style()).rounding(14.0).inner_margin(egui::Margin::symmetric(18.0, 14.0));
    let shown = egui::Window::new(title).id(egui::Id::new(("cardify_dialog", title))).title_bar(false).collapsible(false).resizable(false)
        .default_width(width).pivot(egui::Align2::CENTER_TOP).default_pos(egui::pos2(ctx.screen_rect().center().x, ctx.screen_rect().top() + 64.0))
        .frame(frame).show(ctx, |ui| {
            ui.set_width(width);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(title).font(strong(16.0)).color(ui.visuals().strong_text_color()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if icon_button(ui, Icon::Close, 26.0, false).on_hover_text("Close").clicked() { keep = false; }
                });
            });
            ui.add_space(4.0);
            add(ui)
        });
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { keep = false; }
    *open = keep;
    shown.and_then(|r| r.inner)
}

pub fn paint(painter: &egui::Painter, rect: Rect, icon: Icon, color: Color32) {
    let s = rect.width().min(rect.height()) / 24.0;
    let o = rect.center() - Vec2::splat(12.0 * s);
    let p = |x: f32, y: f32| Pos2::new(o.x + x * s, o.y + y * s);
    let stroke = Stroke::new((1.7 * s).max(1.1), color);
    let line = |points: &[(f32, f32)]| Shape::line(points.iter().map(|&(x, y)| p(x, y)).collect(), stroke);
    let closed = |points: &[(f32, f32)]| Shape::closed_line(points.iter().map(|&(x, y)| p(x, y)).collect(), stroke);
    let fill = |points: &[(f32, f32)]| Shape::convex_polygon(points.iter().map(|&(x, y)| p(x, y)).collect(), color, Stroke::NONE);
    let ring = |x: f32, y: f32, r: f32| Shape::circle_stroke(p(x, y), r * s, stroke);
    let dot = |x: f32, y: f32, r: f32| Shape::circle_filled(p(x, y), r * s, color);
    let shapes: Vec<Shape> = match icon {
        Icon::Home => vec![line(&[(3.5, 11.0), (12.0, 4.0), (20.5, 11.0)]), line(&[(6.0, 9.5), (6.0, 20.0), (18.0, 20.0), (18.0, 9.5)]), line(&[(10.0, 20.0), (10.0, 14.5), (14.0, 14.5), (14.0, 20.0)])],
        Icon::Sparkle => vec![closed(&[(12.0, 3.5), (14.0, 10.0), (20.5, 12.0), (14.0, 14.0), (12.0, 20.5), (10.0, 14.0), (3.5, 12.0), (10.0, 10.0)]), dot(19.0, 5.0, 1.2)],
        Icon::Heart => {
            let arc = |cx: f32, cy: f32, from: f32, to: f32| -> Vec<(f32, f32)> {
                (0..=12).map(|k| { let a = (from + (to - from) * k as f32 / 12.0).to_radians(); (cx + 4.3 * a.cos(), cy + 4.3 * a.sin()) }).collect()
            };
            let mut outline = arc(8.4, 9.4, 150.0, 330.0);
            outline.extend(arc(15.6, 9.4, 210.0, 390.0));
            outline.push((12.0, 19.5));
            vec![closed(&outline)]
        }
        Icon::HeartFill => vec![dot(8.4, 9.4, 4.3), dot(15.6, 9.4, 4.3), fill(&[(4.3, 10.6), (19.7, 10.6), (12.0, 20.0)])],
        Icon::Clock => vec![ring(12.0, 12.0, 8.5), line(&[(12.0, 7.0), (12.0, 12.0), (15.5, 14.5)])],
        Icon::Disc => vec![ring(12.0, 12.0, 8.5), ring(12.0, 12.0, 2.5)],
        Icon::Chart => vec![line(&[(6.0, 19.0), (6.0, 13.0)]), line(&[(12.0, 19.0), (12.0, 5.5)]), line(&[(18.0, 19.0), (18.0, 9.5)])],
        Icon::Person => {
            let body: Vec<(f32, f32)> = (0..=16).map(|k| { let a = std::f32::consts::PI * (1.0 + k as f32 / 16.0); (12.0 + 7.0 * a.cos(), 20.5 + 7.0 * a.sin()) }).collect();
            vec![ring(12.0, 8.5, 3.6), line(&body)]
        }
        Icon::Film => vec![Shape::rect_stroke(Rect::from_min_max(p(3.5, 5.5), p(20.5, 18.5)), 3.0 * s, stroke), fill(&[(10.0, 9.0), (15.5, 12.0), (10.0, 15.0)])],
        Icon::Folder => vec![closed(&[(3.5, 6.5), (9.0, 6.5), (11.0, 8.5), (20.5, 8.5), (20.5, 18.5), (3.5, 18.5)])],
        Icon::Gift => vec![Shape::rect_stroke(Rect::from_min_max(p(4.5, 10.5), p(19.5, 20.0)), 1.5 * s, stroke), Shape::rect_stroke(Rect::from_min_max(p(3.5, 7.0), p(20.5, 10.5)), 1.5 * s, stroke), line(&[(12.0, 7.0), (12.0, 20.0)]), line(&[(12.0, 7.0), (9.0, 4.0), (7.5, 5.5), (12.0, 7.0), (15.0, 4.0), (16.5, 5.5), (12.0, 7.0)])],
        Icon::Stack => vec![Shape::rect_stroke(Rect::from_min_max(p(3.5, 7.5), p(16.5, 20.5)), 2.5 * s, stroke), line(&[(7.5, 3.5), (18.0, 3.5), (20.5, 6.0), (20.5, 16.5)])],
        Icon::Wave => vec![line(&[(4.0, 10.5), (4.0, 13.5)]), line(&[(8.0, 7.0), (8.0, 17.0)]), line(&[(12.0, 3.5), (12.0, 20.5)]), line(&[(16.0, 8.0), (16.0, 16.0)]), line(&[(20.0, 10.5), (20.0, 13.5)])],
        Icon::Dj => vec![line(&[(3.5, 12.0), (20.5, 12.0)]), line(&[(6.5, 6.0), (6.5, 18.0)]), line(&[(12.0, 4.0), (12.0, 20.0)]), line(&[(17.5, 7.5), (17.5, 16.5)])],
        Icon::PopOut => vec![line(&[(13.5, 4.5), (4.5, 4.5), (4.5, 19.5), (19.5, 19.5), (19.5, 10.5)]), line(&[(11.0, 13.0), (20.0, 4.0)]), line(&[(14.5, 4.0), (20.0, 4.0), (20.0, 9.5)])],
        Icon::Pip => vec![Shape::rect_stroke(Rect::from_min_max(p(3.0, 5.0), p(21.0, 19.0)), 2.5 * s, stroke), Shape::rect_filled(Rect::from_min_max(p(12.0, 11.5), p(18.5, 16.5)), 1.5 * s, color)],
        Icon::Expand => vec![line(&[(4.0, 9.5), (4.0, 4.0), (9.5, 4.0)]), line(&[(14.5, 4.0), (20.0, 4.0), (20.0, 9.5)]), line(&[(20.0, 14.5), (20.0, 20.0), (14.5, 20.0)]), line(&[(9.5, 20.0), (4.0, 20.0), (4.0, 14.5)])],
        Icon::Shrink => vec![line(&[(9.0, 3.5), (9.0, 9.0), (3.5, 9.0)]), line(&[(15.0, 3.5), (15.0, 9.0), (20.5, 9.0)]), line(&[(20.5, 15.0), (15.0, 15.0), (15.0, 20.5)]), line(&[(3.5, 15.0), (9.0, 15.0), (9.0, 20.5)])],
        Icon::Upload => vec![line(&[(12.0, 15.5), (12.0, 4.0)]), line(&[(7.0, 9.0), (12.0, 4.0), (17.0, 9.0)]), line(&[(4.0, 15.5), (4.0, 20.0), (20.0, 20.0), (20.0, 15.5)])],
        Icon::Save => vec![line(&[(12.0, 4.0), (12.0, 14.5)]), line(&[(7.0, 9.5), (12.0, 14.5), (17.0, 9.5)]), line(&[(4.0, 15.5), (4.0, 20.0), (20.0, 20.0), (20.0, 15.5)])],
        Icon::ChevronLeft => vec![line(&[(14.5, 5.5), (8.0, 12.0), (14.5, 18.5)])],
        Icon::ChevronRight => vec![line(&[(9.5, 5.5), (16.0, 12.0), (9.5, 18.5)])],
        Icon::ChevronUp => vec![line(&[(5.5, 14.5), (12.0, 8.0), (18.5, 14.5)])],
        Icon::ChevronDown => vec![line(&[(5.5, 9.5), (12.0, 16.0), (18.5, 9.5)])],
        Icon::Grip => [8.5_f32, 15.5].iter().flat_map(|&x| [6.5_f32, 12.0, 17.5].map(|y| dot(x, y, 1.6))).collect(),        Icon::Plus => vec![line(&[(12.0, 5.0), (12.0, 19.0)]), line(&[(5.0, 12.0), (19.0, 12.0)])],
        Icon::Play => vec![fill(&[(7.5, 4.5), (19.5, 12.0), (7.5, 19.5)])],
        Icon::Pause => vec![Shape::rect_filled(Rect::from_min_max(p(6.5, 5.0), p(10.0, 19.0)), 1.2 * s, color), Shape::rect_filled(Rect::from_min_max(p(14.0, 5.0), p(17.5, 19.0)), 1.2 * s, color)],
        Icon::Prev => vec![fill(&[(18.0, 5.5), (8.5, 12.0), (18.0, 18.5)]), Shape::rect_filled(Rect::from_min_max(p(5.5, 5.5), p(7.8, 18.5)), 1.0 * s, color)],
        Icon::Next => vec![fill(&[(6.0, 5.5), (15.5, 12.0), (6.0, 18.5)]), Shape::rect_filled(Rect::from_min_max(p(16.2, 5.5), p(18.5, 18.5)), 1.0 * s, color)],
        Icon::Back => vec![fill(&[(12.0, 6.0), (3.5, 12.0), (12.0, 18.0)]), fill(&[(20.5, 6.0), (12.0, 12.0), (20.5, 18.0)])],
        Icon::Forward => vec![fill(&[(3.5, 6.0), (12.0, 12.0), (3.5, 18.0)]), fill(&[(12.0, 6.0), (20.5, 12.0), (12.0, 18.0)])],
        Icon::Stop => vec![Shape::rect_filled(Rect::from_min_max(p(6.5, 6.5), p(17.5, 17.5)), 2.0 * s, color)],
        Icon::Shuffle => vec![line(&[(3.5, 7.0), (7.5, 7.0), (16.5, 17.0), (20.5, 17.0)]), line(&[(3.5, 17.0), (7.5, 17.0), (16.5, 7.0), (20.5, 7.0)]), line(&[(18.0, 4.5), (20.5, 7.0), (18.0, 9.5)]), line(&[(18.0, 14.5), (20.5, 17.0), (18.0, 19.5)])],
        Icon::Repeat => vec![line(&[(4.5, 11.0), (4.5, 7.5), (19.0, 7.5)]), line(&[(16.5, 5.0), (19.0, 7.5), (16.5, 10.0)]), line(&[(19.5, 13.0), (19.5, 16.5), (5.0, 16.5)]), line(&[(7.5, 14.0), (5.0, 16.5), (7.5, 19.0)])],
        Icon::Volume => vec![fill(&[(3.5, 9.0), (7.5, 9.0), (12.5, 5.0), (12.5, 19.0), (7.5, 15.0), (3.5, 15.0)]), line(&[(15.5, 9.0), (16.8, 12.0), (15.5, 15.0)]), line(&[(18.2, 6.5), (20.5, 12.0), (18.2, 17.5)])],
        Icon::Search => vec![ring(10.5, 10.5, 6.3), line(&[(15.2, 15.2), (20.0, 20.0)])],
        Icon::Gear => {
            let mut v = vec![ring(12.0, 12.0, 3.0), ring(12.0, 12.0, 6.8)];
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                v.push(line(&[(12.0 + 6.8 * a.cos(), 12.0 + 6.8 * a.sin()), (12.0 + 9.2 * a.cos(), 12.0 + 9.2 * a.sin())]));
            }
            v
        }
        Icon::Refresh => {
            let (start, end) = (20.0_f32.to_radians(), 300.0_f32.to_radians());
            let arc: Vec<(f32, f32)> = (0..=24).map(|k| { let a = start + (end - start) * k as f32 / 24.0; (12.0 + 7.2 * a.cos(), 12.0 + 7.2 * a.sin()) }).collect();
            let tip = arc[arc.len() - 1];
            let (tx, ty) = (-end.sin(), end.cos());
            let (nx, ny) = (-ty, tx);
            vec![
                line(&arc),
                fill(&[(tip.0 + tx * 3.2, tip.1 + ty * 3.2), (tip.0 - tx * 1.4 + nx * 3.2, tip.1 - ty * 1.4 + ny * 3.2), (tip.0 - tx * 1.4 - nx * 3.2, tip.1 - ty * 1.4 - ny * 3.2)]),
            ]
        }
        Icon::Card => vec![closed(&[(9.0, 3.5), (19.0, 3.5), (19.0, 20.5), (5.0, 20.5), (5.0, 7.5)]), line(&[(10.0, 6.5), (10.0, 9.5)]), line(&[(13.0, 6.5), (13.0, 9.5)]), line(&[(16.0, 6.5), (16.0, 9.5)])],
        Icon::Check => vec![line(&[(5.0, 12.5), (10.0, 17.5), (19.5, 7.0)])],
        Icon::Close => vec![line(&[(6.0, 6.0), (18.0, 18.0)]), line(&[(18.0, 6.0), (6.0, 18.0)])],
        Icon::Link => vec![line(&[(10.5, 13.5), (13.5, 10.5)]), line(&[(9.0, 11.0), (6.5, 13.5), (6.5, 16.0), (8.0, 17.5), (10.5, 17.5), (13.0, 15.0)]), line(&[(15.0, 13.0), (17.5, 10.5), (17.5, 8.0), (16.0, 6.5), (13.5, 6.5), (11.0, 9.0)])],
    };
    painter.extend(shapes);
}

pub fn podcast_logo(painter: &egui::Painter, rect: Rect) {
    let size = rect.width().min(rect.height());
    let tile = Rect::from_center_size(rect.center(), Vec2::splat(size));
    let at = |x: f32, y: f32| Pos2::new(tile.left() + size * x, tile.top() + size * y);
    painter.rect_filled(tile, egui::Rounding::same(size * 0.24), PODCAST);
    let centre = at(0.5, 0.42);
    for radius in [0.215_f32, 0.325] {
        let arc: Vec<Pos2> = (0..=22).map(|k| {
            let a = (-146.0 + 292.0 * k as f32 / 22.0).to_radians();
            Pos2::new(centre.x + size * radius * a.sin(), centre.y - size * radius * a.cos())
        }).collect();
        painter.add(Shape::line(arc, Stroke::new((size * 0.043).max(1.0), Color32::WHITE)));
    }
    painter.circle_filled(at(0.5, 0.335), size * 0.072, Color32::WHITE);
    let shoulders = egui::Rounding { nw: size * 0.055, ne: size * 0.055, sw: 0.0, se: 0.0 };
    painter.rect_filled(Rect::from_min_max(at(0.43, 0.468), at(0.57, 0.665)), shoulders, Color32::WHITE);
    painter.add(Shape::convex_polygon(vec![
        at(0.43, 0.640), at(0.57, 0.640), at(0.534, 0.792), at(0.466, 0.792),
    ], Color32::WHITE, Stroke::NONE));
}

pub fn icon_button(ui: &mut Ui, icon: Icon, size: f32, on: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    if ui.is_rect_visible(rect) {
        let v = ui.visuals();
        if response.hovered() || response.has_focus() {
            ui.painter().rect_filled(rect, size / 2.0, v.widgets.hovered.weak_bg_fill);
        }
        let ink = if on { v.selection.bg_fill } else if response.hovered() { v.strong_text_color() } else { v.widgets.inactive.fg_stroke.color };
        paint(ui.painter(), rect.shrink(size * 0.22), icon, ink);
        if on && matches!(icon, Icon::Shuffle | Icon::Repeat) { ui.painter().circle_filled(rect.center_bottom() - Vec2::new(0.0, 2.0), 1.8, ink); }
    }
    response
}

pub fn play_button(ui: &mut Ui, playing: bool, size: f32, custom: Option<&str>) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    if ui.is_rect_visible(rect) {
        let grow = if response.hovered() { 1.0 } else { 0.0 };
        let disc = if ui.visuals().dark_mode { Color32::WHITE } else { Color32::from_rgb(20, 20, 26) };
        let ink = if ui.visuals().dark_mode { Color32::from_rgb(12, 12, 16) } else { Color32::WHITE };
        ui.painter().circle_filled(rect.center(), size / 2.0 + grow, disc);
        match custom {
            Some(text) => { ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, FontId::proportional(size * 0.42), ink); }
            None => {
                let glyph = rect.shrink(size * 0.29).translate(Vec2::new(if playing { 0.0 } else { size * 0.03 }, 0.0));
                paint(ui.painter(), glyph, if playing { Icon::Pause } else { Icon::Play }, ink);
            }
        }
    }
    response
}

pub fn nav(ui: &mut Ui, icon: Icon, label: &str, selected: bool) -> Response {
    nav_row(ui, label, selected, |painter, spot, ink| paint(painter, spot, icon, ink))
}

pub fn nav_logo(ui: &mut Ui, label: &str, selected: bool) -> Response {
    nav_row(ui, label, selected, |painter, spot, _ink| podcast_logo(painter, spot))
}

fn nav_row(ui: &mut Ui, label: &str, selected: bool, mark: impl FnOnce(&egui::Painter, Rect, Color32)) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let v = ui.visuals();
        let accent = v.selection.bg_fill;
        let ink = if selected || response.hovered() { v.strong_text_color() } else { v.text_color() };
        if selected {
            ui.painter().rect_filled(rect, 10.0, accent.gamma_multiply(0.16));
            ui.painter().rect_filled(Rect::from_center_size(rect.left_center() + Vec2::new(1.5, 0.0), Vec2::new(3.0, 16.0)), 2.0, accent);
        } else if response.hovered() {
            ui.painter().rect_filled(rect, 10.0, v.strong_text_color().gamma_multiply(0.08));
        }
        mark(ui.painter(), Rect::from_center_size(rect.left_center() + Vec2::new(20.0, 0.0), Vec2::splat(18.0)), if selected { accent } else { ink });
        let font = if selected { strong(14.0) } else { FontId::proportional(14.0) };
        let galley = ui.painter().layout_no_wrap(label.to_string(), font, ink);
        let at = Pos2::new(rect.left() + 40.0, rect.center().y - galley.size().y / 2.0);
        ui.painter().with_clip_rect(rect.shrink2(Vec2::new(6.0, 0.0))).galley(at, galley, ink);
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

// a menu row with an arrow at its end, which opens when it is clicked and not on hover
pub fn menu_row(ui: &mut Ui, label: &str, open: bool) -> Response {
    let height = ui.spacing().interact_size.y.max(26.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::click());
    if ui.is_rect_visible(rect) {
        let v = ui.visuals();
        if response.hovered() || open {
            let fill = if response.hovered() { v.widgets.hovered.weak_bg_fill } else { v.widgets.open.weak_bg_fill };
            ui.painter().rect_filled(rect, v.widgets.inactive.rounding, fill);
        }
        let ink = if response.hovered() { v.strong_text_color() } else { v.text_color() };
        let pad = ui.spacing().button_padding.x.max(2.0);
        let galley = ui.painter().layout_no_wrap(label.to_string(), FontId::proportional(14.0), ink);
        ui.painter().galley(Pos2::new(rect.left() + pad, rect.center().y - galley.size().y / 2.0), galley, ink);
        let spot = Rect::from_center_size(Pos2::new(rect.right() - pad - 5.0, rect.center().y), Vec2::splat(13.0));
        paint(ui.painter(), spot, if open { Icon::ChevronDown } else { Icon::ChevronRight }, ink);
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn song_title(ui: &mut Ui, width: f32, height: f32, title: &str, subtitle: &str, playing: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width.max(40.0), height), Sense::click());
    if ui.is_rect_visible(rect) {
        let v = ui.visuals();
        if response.hovered() {
            ui.painter().rect_filled(rect.expand2(Vec2::new(4.0, 0.0)), 8.0, v.widgets.hovered.weak_bg_fill.gamma_multiply(0.6));
        }
        let ink = if playing { v.selection.bg_fill } else { v.strong_text_color() };
        let clip = ui.painter().with_clip_rect(rect.shrink2(Vec2::new(4.0, 0.0)));
        let top = clip.layout_no_wrap(title.to_string(), strong(14.0), ink);
        let bottom = clip.layout_no_wrap(subtitle.to_string(), FontId::proportional(12.5), v.weak_text_color());
        let gap = 3.0;
        let y = rect.center().y - (top.size().y + gap + bottom.size().y) / 2.0;
        let x = rect.left() + 8.0;
        let below = y + top.size().y + gap;
        clip.galley(Pos2::new(x, y), top, ink);
        clip.galley(Pos2::new(x, below), bottom, v.weak_text_color());
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn slim_slider(ui: &mut Ui, rail: f32) {
    ui.spacing_mut().interact_size.y = 14.0;
    ui.spacing_mut().slider_rail_height = rail;
    let v = ui.visuals_mut();
    let knob = if v.dark_mode { Color32::WHITE } else { Color32::from_rgb(30, 30, 36) };
    let rail = if v.dark_mode { Color32::from_white_alpha(38) } else { Color32::from_black_alpha(70) };
    for (w, grow) in [(&mut v.widgets.noninteractive, 0.0), (&mut v.widgets.inactive, 0.0), (&mut v.widgets.hovered, 1.0), (&mut v.widgets.active, 1.5)] {
        w.bg_fill = rail;
        w.fg_stroke = Stroke::new(5.5_f32, knob);
        w.bg_stroke = Stroke::NONE;
        w.expansion = grow;
    }
}

pub fn quiet_buttons(ui: &mut Ui) {
    ui.spacing_mut().interact_size = Vec2::new(32.0, 32.0);
    ui.spacing_mut().button_padding = Vec2::new(8.0, 4.0);
    let v = ui.visuals_mut();
    v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    v.widgets.inactive.bg_fill = Color32::TRANSPARENT;
    v.widgets.inactive.bg_stroke = Stroke::NONE;
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.rounding = egui::Rounding::same(16.0);
    }
}

pub fn section(ui: &mut Ui, text: &str) {
    ui.add_space(10.0);
    ui.label(egui::RichText::new(text.to_uppercase()).font(strong(11.0)).color(MUTED).extra_letter_spacing(0.8));
    ui.add_space(2.0);
}

pub fn pill(ui: &mut Ui, icon: Option<Icon>, text: &str, primary: bool) -> Response {
    let font = strong(14.0);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, Color32::WHITE);
    let pad = if icon.is_some() { 40.0 } else { 22.0 };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(galley.size().x + pad + 18.0, 38.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let v = ui.visuals();
        let (fill, ink, stroke) = if primary {
            let fill = if v.dark_mode { Color32::WHITE } else { Color32::from_rgb(20, 20, 26) };
            (if response.hovered() { fill.gamma_multiply(0.92) } else { fill }, if v.dark_mode { Color32::from_rgb(12, 12, 16) } else { Color32::WHITE }, Stroke::NONE)
        } else {
            let tint = v.strong_text_color();
            (tint.gamma_multiply(if response.hovered() { 0.14 } else { 0.07 }), tint, Stroke::new(1.0_f32, tint.gamma_multiply(0.22)))
        };
        ui.painter().rect(rect, 19.0, fill, stroke);
        let mut x = rect.left() + 18.0;
        if let Some(icon) = icon {
            paint(ui.painter(), Rect::from_center_size(Pos2::new(x + 8.0, rect.center().y), Vec2::splat(16.0)), icon, ink);
            x += 22.0;
        }
        let galley = ui.painter().layout_no_wrap(text.to_string(), strong(14.0), ink);
        ui.painter().galley(Pos2::new(x, rect.center().y - galley.size().y / 2.0), galley, ink);
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn gradient(painter: &egui::Painter, rect: Rect, radius: f32, colors: [Color32; 3], fade: f32) {
    let mut mesh = egui::Mesh::default();
    let shade = |pos: Pos2| -> Color32 {
        let t = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
        let base = if t < 0.5 { lerp(colors[0], colors[1], t * 2.0) } else { lerp(colors[1], colors[2], (t - 0.5) * 2.0) };
        let down = ((pos.y - rect.top()) / rect.height()).clamp(0.0, 1.0);
        lerp(base, GROUND, fade * (0.35 + 0.65 * down))
    };
    let r = radius.min(rect.width() / 2.0).min(rect.height() / 2.0);
    let corners = [(rect.right_top() + Vec2::new(-r, r), -90.0_f32), (rect.right_bottom() + Vec2::new(-r, -r), 0.0), (rect.left_bottom() + Vec2::new(r, -r), 90.0), (rect.left_top() + Vec2::new(r, r), 180.0)];
    mesh.colored_vertex(rect.center(), shade(rect.center()));
    for (center, start) in corners {
        for k in 0..=8 {
            let a = (start + k as f32 * 90.0 / 8.0).to_radians();
            let pos = center + Vec2::new(a.cos(), a.sin()) * r;
            mesh.colored_vertex(pos, shade(pos));
        }
    }
    let n = mesh.vertices.len() as u32;
    for k in 1..n {
        mesh.add_triangle(0, k, if k + 1 < n { k + 1 } else { 1 });
    }
    painter.add(Shape::mesh(mesh));
}

fn lerp(a: Color32, b: Color32, t: f32) -> Color32 {
    let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()))
}
