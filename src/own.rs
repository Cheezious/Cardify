use crate::home;
use eframe::egui;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub const STYLES: [&str; 8] = ["Particle sphere", "Spectrum ring", "Liquid ring", "Dot bloom", "Wings", "Skyline", "Waveform", "Hex tunnel"];
pub const SHADERS: [&str; 4] = ["frag", "glsl", "fs", "visual"];
const LARGEST: u64 = 512 * 1024;

pub const TEMPLATE: &str = "// Shadertoy code works here: paste it over this.\n// iChannel0 is the song: row 0.25 is the spectrum, row 0.75 the waveform.\nvoid mainImage(out vec4 colour, in vec2 at) {\n    vec2 uv = at / iResolution.xy;\n    float level = texture(iChannel0, vec2(uv.x * 0.6, 0.25)).x;\n    float bar = smoothstep(0.01, 0.0, uv.y - level * 0.8);\n    vec3 sky = 0.5 + 0.5 * cos(iTime * 0.4 + uv.xyx * 3.0 + vec3(0, 2, 4));\n    colour = vec4(sky * (0.12 + bar), 1.0);\n}\n";

#[derive(Clone, PartialEq)]
pub enum Middle { Cover, Picture(String), Nothing }

#[derive(Clone, PartialEq)]
pub enum Ground { Dark, Cover, Picture(String) }

#[derive(Clone, PartialEq)]
pub struct Design {
    pub style: usize, pub middle: Middle, pub ground: Ground, pub low: [u8; 3], pub high: [u8; 3],
    pub react: f32, pub length: f32, pub glow: f32, pub size: f32, pub count: f32, pub thick: f32,
    pub turn: f32, pub smooth: f32, pub dust: f32, pub dim: f32, pub title: bool,
}

impl Default for Design {
    fn default() -> Self {
        Design {
            style: 0, middle: Middle::Nothing, ground: Ground::Dark, low: [112, 56, 222], high: [72, 230, 160],
            react: 1.0, length: 1.0, glow: 0.6, size: 0.2, count: 56.0, thick: 0.4,
            turn: 0.0, smooth: 0.45, dust: 0.6, dim: 0.35, title: false,
        }
    }
}

#[derive(Clone, PartialEq)]
pub enum Kind { Design(Design), Shader { text: String, code: Arc<str>, toy: bool } }

#[derive(Clone, PartialEq)]
pub struct Own { pub path: PathBuf, pub name: String, pub kind: Kind }

pub fn dir() -> PathBuf { home().join(".cardify-visualizers") }

pub fn picture(name: &str) -> PathBuf { dir().join("pictures").join(name) }

fn plain(name: &str) -> bool { !name.is_empty() && !name.contains(['/', '\\', ':']) && name != ".." }

fn colour(text: &str) -> Option<[u8; 3]> {
    let n: Vec<u8> = text.split_whitespace().filter_map(|x| x.parse().ok()).collect();
    (n.len() == 3).then(|| [n[0], n[1], n[2]])
}

fn design(text: &str) -> (Option<String>, Design) {
    let (mut name, mut d) = (None, Design::default());
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else { continue };
        let value = value.trim();
        let number = |now: f32, low: f32, high: f32| value.parse::<f32>().ok().filter(|n| n.is_finite()).map_or(now, |n| n.clamp(low, high));
        match key.trim() {
            "name" if !value.is_empty() => name = Some(value.to_string()),
            "style" => d.style = STYLES.iter().position(|s| *s == value).unwrap_or(0),
            "middle" => d.middle = match value { "cover" => Middle::Cover, "none" => Middle::Nothing, _ => d.middle },
            "middle-picture" if plain(value) => d.middle = Middle::Picture(value.into()),
            "background" => d.ground = match value { "dark" => Ground::Dark, "cover" => Ground::Cover, _ => d.ground },
            "background-picture" if plain(value) => d.ground = Ground::Picture(value.into()),
            "colour" => d.low = colour(value).unwrap_or(d.low),
            "second-colour" => d.high = colour(value).unwrap_or(d.high),
            "reaction" => d.react = number(d.react, 0.3, 2.5),
            "length" => d.length = number(d.length, 0.2, 2.0),
            "glow" => d.glow = number(d.glow, 0.0, 1.5),
            "size" => d.size = number(d.size, 0.08, 0.34),
            "detail" => d.count = number(d.count, 16.0, 120.0),
            "thickness" => d.thick = number(d.thick, 0.0, 1.0),
            "turn" => d.turn = number(d.turn, -180.0, 180.0),
            "smoothing" => d.smooth = number(d.smooth, 0.0, 1.0),
            "particles" => d.dust = number(d.dust, 0.0, 1.0),
            "dim" => d.dim = number(d.dim, 0.0, 0.9),
            "title" => d.title = value == "yes",
            _ => {}
        }
    }
    (name, d)
}

fn design_text(name: &str, d: &Design) -> String {
    let middle = match &d.middle { Middle::Cover => "middle=cover".into(), Middle::Nothing => "middle=none".into(), Middle::Picture(p) => format!("middle-picture={p}") };
    let ground = match &d.ground { Ground::Dark => "background=dark".into(), Ground::Cover => "background=cover".into(), Ground::Picture(p) => format!("background-picture={p}") };
    let ([r, g, b], [r2, g2, b2]) = (d.low, d.high);
    format!(
        "name={name}\nstyle={}\n{middle}\n{ground}\ncolour={r} {g} {b}\nsecond-colour={r2} {g2} {b2}\nreaction={}\nlength={}\nglow={}\nsize={}\ndetail={}\nthickness={}\nturn={}\nsmoothing={}\nparticles={}\ndim={}\ntitle={}\n",
        STYLES[d.style], d.react, d.length, d.glow, d.size, d.count, d.thick, d.turn, d.smooth, d.dust, d.dim, if d.title { "yes" } else { "no" })
}

pub fn shader(text: &str) -> Kind {
    let toy = text.contains("mainImage") && !text.contains("void main(");
    let kept = text.trim_start_matches('\u{feff}').lines().map(|l| {
        let t = l.trim_start();
        let dropped = t.starts_with("#version") || (t.starts_with("precision ") && t.ends_with(';')) || (toy && t.starts_with("uniform ") && t.contains(" i"));
        if dropped { "" } else { l }
    }).collect::<Vec<_>>().join("\n");
    let code = if toy {
        format!("#version 300 es\nprecision highp float;precision highp int;uniform vec3 iResolution;uniform float iTime,iTimeDelta,iFrameRate,iSampleRate;uniform int iFrame;uniform vec4 iMouse,iDate;uniform vec3 iChannelResolution[4];uniform sampler2D iChannel0,iChannel1,iChannel2,iChannel3;out vec4 cardifyColour;\n#line 1\n{kept}\nvoid main(){{vec4 c=vec4(0.,0.,0.,1.);mainImage(c,gl_FragCoord.xy);cardifyColour=vec4(c.rgb,1.);}}\n")
    } else if kept.contains("gl_FragColor") {
        format!("#version 300 es\nprecision highp float;precision highp int;out vec4 cardifyColour;\n#line 1\n{}\n", kept.replace("gl_FragColor", "cardifyColour").replace("texture2D", "texture"))
    } else {
        format!("#version 300 es\nprecision highp float;precision highp int;\n#line 1\n{kept}\n")
    };
    Kind::Shader { text: text.to_string(), code: code.into(), toy }
}

fn load(path: &Path) -> Option<Own> {
    if fs::metadata(path).ok()?.len() > LARGEST { return None; }
    let text = fs::read_to_string(path).ok()?;
    let stem = path.file_stem()?.to_string_lossy().to_string();
    if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("visual")) {
        let (name, d) = design(&text);
        return Some(Own { path: path.into(), name: name.unwrap_or(stem), kind: Kind::Design(d) });
    }
    Some(Own { path: path.into(), name: stem, kind: shader(&text) })
}

pub fn accepts(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| SHADERS.contains(&e.to_lowercase().as_str()))
}

pub fn all() -> Vec<Own> {
    let mut found: Vec<Own> = fs::read_dir(dir()).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| accepts(p)).filter_map(|p| load(&p)).collect();
    found.sort_by_key(|o| (o.name.to_lowercase(), o.path.clone()));
    found
}

pub fn find(file: &str) -> Option<usize> {
    if file.is_empty() { return None; }
    all().iter().position(|o| o.path.file_name().is_some_and(|n| n.to_string_lossy() == file))
}

fn free(folder: &Path, stem: &str, ext: &str) -> PathBuf {
    let stem: String = stem.chars().map(|c| if c.is_control() || "/\\:*?\"<>|".contains(c) { ' ' } else { c }).collect();
    let stem = match stem.trim().trim_matches('.') { "" => "My visualizer", s => s };
    let mut path = folder.join(format!("{stem}.{ext}"));
    let mut n = 2;
    while path.exists() {
        path = folder.join(format!("{stem} {n}.{ext}"));
        n += 1;
    }
    path
}

pub fn new_design() -> Result<PathBuf, String> {
    let path = free(&dir(), "My visualizer", "visual");
    let name = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    write(&path, &design_text(&name, &Design::default())).map(|_| path)
}

pub fn new_shader() -> Result<PathBuf, String> {
    let path = free(&dir(), "My shader", "frag");
    write(&path, TEMPLATE).map(|_| path)
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    let failed = |e: std::io::Error| format!("Couldn't save the visualizer: {e}");
    fs::create_dir_all(dir()).map_err(failed)?;
    let part = path.with_extension("part");
    fs::write(&part, text).map_err(failed)?;
    fs::rename(&part, path).map_err(failed)
}

pub fn add(src: &Path) -> Result<PathBuf, String> {
    let shown = src.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    if fs::metadata(src).map_or(true, |m| m.len() > LARGEST) { return Err(format!("{shown} is too big to be a visualizer")); }
    let text = fs::read_to_string(src).map_err(|_| format!("{shown} isn't a text file"))?;
    let ext = src.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if ext != "visual" && !text.contains("void main") { return Err(format!("{shown} has no main() or mainImage(), so it isn't a visualizer")); }
    let path = free(&dir(), &src.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(), &ext);
    write(&path, &text)?;
    Ok(path)
}

pub fn save(own: &Own) -> Result<(), String> {
    match &own.kind {
        Kind::Design(d) => write(&own.path, &design_text(own.name.replace(['\n', '\r'], " ").trim(), d)),
        Kind::Shader { text, .. } => write(&own.path, text),
    }
}

pub fn rename_shader(own: &mut Own) -> Result<(), String> {
    let ext = own.path.extension().map(|e| e.to_string_lossy().to_string()).unwrap_or("frag".into());
    if own.path.file_stem().is_some_and(|s| s.to_string_lossy() == own.name.trim()) { return Ok(()); }
    let to = free(&dir(), &own.name, &ext);
    fs::rename(&own.path, &to).map_err(|e| format!("Couldn't rename it: {e}"))?;
    own.name = to.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    own.path = to;
    Ok(())
}

pub fn add_picture(src: &Path) -> Result<String, String> {
    let shown = src.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let picture = image::open(src).map_err(|_| format!("{shown} isn't a PNG or JPEG picture"))?;
    let picture = if picture.width().max(picture.height()) > 1920 { picture.resize(1920, 1920, image::imageops::FilterType::Triangle) } else { picture };
    let folder = dir().join("pictures");
    fs::create_dir_all(&folder).map_err(|e| format!("Couldn't save the picture: {e}"))?;
    let clear = picture.color().has_alpha() && picture.to_rgba8().pixels().any(|p| p[3] < 250);
    let path = free(&folder, &src.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(), if clear { "png" } else { "jpg" });
    if clear { picture.save(&path) } else { image::DynamicImage::ImageRgb8(picture.to_rgb8()).save(&path) }.map_err(|e| format!("Couldn't save the picture: {e}"))?;
    Ok(path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default())
}

pub fn open_picture(name: &str, largest: u32) -> Option<egui::ColorImage> {
    let picture = image::open(picture(name)).ok()?;
    let picture = if picture.width().max(picture.height()) > largest { picture.thumbnail(largest, largest) } else { picture };
    let rgba = picture.to_rgba8();
    Some(egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw()))
}

pub fn round_uv(picture: &egui::ColorImage) -> egui::Vec2 {
    let [w, h] = picture.size;
    if w == 0 || h == 0 { return egui::Vec2::splat(0.5); }
    let clear = [0, w - 1, (h - 1) * w, h * w - 1].iter().all(|&i| picture.pixels[i].a() < 10);
    let (w, h) = (w as f32, h as f32);
    let across = if clear { (w * w + h * h).sqrt() } else { w.min(h) };
    egui::vec2(across / w, across / h) * 0.5
}
