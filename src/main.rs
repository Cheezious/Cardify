#![cfg_attr(windows, windows_subsystem = "windows")]
mod chrome;
mod spotify;
mod ui;
mod video;
mod visualizer;
mod own;
mod own_ui;
mod glass;
#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
use android::{rfd, souvlaki};
use ui::Icon;
use eframe::egui;
use lofty::prelude::*;
use chrono::Datelike;
use souvlaki::{MediaControlEvent, MediaControls, MediaMetadata, MediaPlayback, MediaPosition, PlatformConfig};
use std::sync::mpsc;
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::{fs, io::BufReader, path::{Path, PathBuf}, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};

const AUDIO: [&str; 5] = ["mp3", "m4a", "wav", "flac", "ogg"];
const VIDEO: [&str; 7] = ["mp4", "mov", "m4v", "mkv", "webm", "avi", "mpg"];

// a music video on the card: its file, inside the card's "videos" folder, and the song it belongs to
struct Clip { path: String, file: String, key: Option<String>, name: String, artist: String }

impl Clip {
    // "EARFQUAKE - Tyler, The Creator (1080p, h264).mp4" is called after the song, EARFQUAKE
    fn file_stem(&self) -> String {
        Path::new(&self.file).file_stem().map_or(String::new(), |s| s.to_string_lossy().into_owned())
    }
}

// album = (title, album artist, or the parent folder when that tag is missing)
type AlbumId = (String, String);

struct Song { path: PathBuf, key: String, name: String, folder: String, album: AlbumId, orig: AlbumId, artist: String, artists: Vec<String>, order: (u32, u32), missing: u8, art: u64 }

// a Spotify playlist laid over a playlist on the card: which of its tracks the card has,
// and which it doesn't. `have` runs in Spotify's order, as card song indexes
#[derive(Clone)]
struct Linked {
    playlist: String,
    have: Vec<usize>,
    missing: Vec<spotify::Track>,
    total: usize,
}

// what a background Spotify request came back with. The token is handed back when a
// refresh token had to be traded for a fresh one, so the app can keep using it. A linked
// playlist carries the card it was asked for, so an answer that arrives after another card
// was opened is not written to the wrong card
enum SpotifyDone {
    Linked(String, PathBuf, Result<spotify::Playlist, String>, Option<(String, String)>, Option<String>),
    SignedIn(Result<(String, String), String>),
}

// the Edit details window: the songs (by key) or album it is for, and what its boxes hold
struct Edit {
    songs: Vec<String>,
    whole_album: bool,
    title: String,
    artist: String,
    album: String,
    cover: Option<Vec<u8>>,
}

// which of the three tags a song's file has none of (see `missing_text`)
const NO_NAME: u8 = 1;
const NO_ARTIST: u8 = 2;
const NO_ALBUM: u8 = 4;

// what a song file's tags say, and which of the three it has none of
struct Tags { album: AlbumId, artist: String, order: (u32, u32), name: Option<String>, missing: u8 }

// Reads album tags; songs without them are grouped by folder name
fn nfc(text: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    text.nfc().collect()
}

fn tags(path: &Path, folder: &str) -> Tags {
    let file = lofty::read_from_path(path).ok();
    let tag = file.as_ref().and_then(|f| f.primary_tag().or_else(|| f.first_tag()));
    let text = |v: Option<&str>| v.map(str::trim).filter(|v| !v.is_empty()).map(nfc);
    let title = text(tag.and_then(|t| t.title()).as_deref());
    let album_tag = text(tag.and_then(|t| t.album()).as_deref());
    let artist_tag = text(tag.and_then(|t| t.artist()).as_deref());
    let album = album_tag.clone().unwrap_or_else(|| folder.to_string());
    let artist = artist_tag.clone().unwrap_or_default();
    let mut missing = 0;
    if title.is_none() { missing |= NO_NAME; }
    if artist_tag.is_none() { missing |= NO_ARTIST; }
    if album_tag.is_none() { missing |= NO_ALBUM; }
    let group = text(tag.and_then(|t| t.get_string(&lofty::tag::ItemKey::AlbumArtist)))
        .unwrap_or_else(|| path.parent().map_or(String::new(), |p| p.to_string_lossy().into_owned()));
    let order = tag.map_or((0, 0), |t| (t.disk().unwrap_or(1), t.track().unwrap_or(0)));
    let mut order = order;
    if order.1 == 0 {
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();
        order.1 = stem.chars().take_while(char::is_ascii_digit).collect::<String>().parse().unwrap_or(0);
    }
    Tags { album: (album, group), artist, order, name: title, missing }
}

// "no artist, no album" for the flags `tags` sets
fn missing_text(flags: u8) -> String {
    [(NO_NAME, "title"), (NO_ARTIST, "artist"), (NO_ALBUM, "album")]
        .iter().filter(|(bit, _)| flags & bit != 0).map(|(_, text)| *text).collect::<Vec<_>>().join(", ")
}

#[derive(PartialEq, Clone)]
enum View { All, Liked, Albums, Album(AlbumId), Folder(String), Playlist(String), Artists, Artist(String), Wrapped(i32), Recent, Most, RecentAlbums, Suggestions, Videos, Missing, Visualizer, Watch, Podcasts, Dj }

// what you picked in a song's music video menu
#[derive(Clone, Copy)]
enum VideoAction { Import, Watch, Remove }

// a playlist being dragged in the list on the left, kept apart from a dragged song's row number
#[derive(Clone, Copy)]
struct PlaylistDrag(usize);

// the sink is asked for seconds it has played, which at a speed other than 1x are not the
// song's own seconds: at 1.25x, 40 of the song's seconds are over after 32 of the sink's
fn played_seconds(heard: f32, speed: f32) -> f32 {
    heard / speed.max(0.01)
}

fn heard_seconds(played: f32, speed: f32) -> f32 {
    played * speed
}

// one name moved to another place in a list, the rest keeping their order
fn moved_name(names: &[String], from: usize, to: usize) -> Vec<String> {
    let mut out = names.to_vec();
    if from == to || from >= out.len() || to >= out.len() { return out; }
    let name = out.remove(from);
    out.insert(to, name);
    out
}

// DJ mode: a time as minutes, seconds and tenths ("1:23.5"); the same back from "1:23.5", "1:23" or "83"
fn clock(seconds: f32) -> String {
    let tenths = (seconds.max(0.0) * 10.0).round() as u32;
    format!("{}:{:02}.{}", tenths / 600, tenths % 600 / 10, tenths % 10)
}

fn stamp(text: &str) -> Option<f32> {
    let parts: Vec<&str> = text.trim().split(':').collect();
    if parts.is_empty() || parts.len() > 3 || parts.iter().any(|p| p.trim().is_empty()) { return None; }
    let mut total = 0.0_f32;
    for part in parts {
        let value: f32 = part.trim().replace(',', ".").parse().ok()?;
        if !value.is_finite() || value < 0.0 { return None; }
        total = total * 60.0 + value;
    }
    total.is_finite().then_some(total)
}

// the part of a song that repeats: off means nothing, and A and B in either order are the same part
fn repeat_span(on: bool, a: Option<f32>, b: Option<f32>) -> Option<(f32, f32)> {
    let (a, b) = (a?, b?);
    let (lo, hi) = (a.min(b), a.max(b));
    (on && hi - lo > 0.1).then_some((lo, hi))
}

// timestamps (cues.txt: "song<tab>seconds") and repeating parts (loops.txt: "song<tab>from<tab>to"), per song key
fn cues_from(text: &str) -> HashMap<String, Vec<f32>> {
    let mut cues: HashMap<String, Vec<f32>> = HashMap::new();
    for line in text.lines() {
        let Some((key, time)) = line.split_once('\t') else { continue };
        if let Ok(time) = time.parse::<f32>() {
            if time.is_finite() && time >= 0.0 { cues.entry(key.to_string()).or_default().push(time); }
        }
    }
    for list in cues.values_mut() { list.sort_by(|a, b| a.total_cmp(b)); }
    cues
}

fn cues_text(cues: &HashMap<String, Vec<f32>>) -> String {
    let mut lines: Vec<String> = cues.iter().flat_map(|(key, list)| list.iter().map(move |t| format!("{key}\t{t:.2}"))).collect();
    lines.sort();
    lines.into_iter().map(|line| line + "\n").collect()
}

fn loops_from(text: &str) -> HashMap<String, Vec<(f32, f32)>> {
    let mut loops: HashMap<String, Vec<(f32, f32)>> = HashMap::new();
    for line in text.lines() {
        let mut parts = line.split('\t');
        let (Some(key), Some(a), Some(b)) = (parts.next(), parts.next(), parts.next()) else { continue };
        let (Ok(a), Ok(b)) = (a.parse::<f32>(), b.parse::<f32>()) else { continue };
        let (lo, hi) = (a.min(b), a.max(b));
        if a.is_finite() && b.is_finite() && lo >= 0.0 && hi - lo > 0.1 { loops.entry(key.to_string()).or_default().push((lo, hi)); }
    }
    for list in loops.values_mut() { list.sort_by(|x, y| x.0.total_cmp(&y.0)); }
    loops
}

fn loops_text(loops: &HashMap<String, Vec<(f32, f32)>>) -> String {
    let mut lines: Vec<String> = loops.iter().flat_map(|(key, list)| list.iter().map(move |(a, b)| format!("{key}\t{a:.2}\t{b:.2}"))).collect();
    lines.sort();
    lines.into_iter().map(|line| line + "\n").collect()
}

// the song in the player bar, where it was and how fast it played (last.txt: "song<tab>seconds<tab>speed"),
// so the next launch resumes it; a two-column file from before the speed was kept reads as 1x
fn last_from(text: &str) -> Option<(String, f32, f32)> {
    let mut parts = text.lines().next()?.split('\t');
    let key = parts.next()?.trim();
    let at = parts.next()?.trim().parse::<f32>().ok().filter(|a| a.is_finite() && *a >= 0.0)?;
    let speed = parts.next().and_then(|s| s.trim().parse::<f32>().ok()).filter(|s| s.is_finite() && *s > 0.0).unwrap_or(1.0);
    Some((key.to_string(), at, speed.clamp(0.25, 5.0)))
}

fn last_text(key: &str, at: f32, speed: f32) -> String {
    format!("{key}\t{:.2}\t{:.3}\n", at.max(0.0), speed.clamp(0.25, 5.0))
}

// the playback speed as the player bar shows it: "1x", "1.025x", "0.5x"; three decimals at most
fn speed_text(speed: f32) -> String {
    let text = format!("{:.3}", speed);
    format!("{}x", text.trim_end_matches('0').trim_end_matches('.'))
}

// a place worth resuming at: not the first second, and not the last couple, which would end the song at once
fn resume_at(at: f32, total: f32) -> Option<f32> {
    (at >= 1.0 && (total <= 0.0 || at < total - 2.0)).then_some(at)
}

// the picture inside the song file, or an image sitting in its folder
fn cover_bytes(path: &Path) -> Option<Vec<u8>> {
    let embedded = lofty::read_from_path(path).ok().and_then(|f| {
        let tag = f.primary_tag().or_else(|| f.first_tag())?;
        // the last picture is the one put there most recently
        Some(tag.pictures().last()?.data().to_vec())
    });
    embedded.or_else(|| {
        fs::read_dir(path.parent()?).ok()?.filter_map(Result::ok).map(|e| e.path()).filter(|p| {
            let name = p.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
            ["cover.", "folder.", "front."].iter().any(|n| name.starts_with(n))
        }).find_map(|p| fs::read(p).ok())
    })
}

fn decode_cover(bytes: Vec<u8>) -> Option<egui::ColorImage> {
    let img = image::load_from_memory(&bytes).ok()?;
    // shrink so large artwork doesn't fill up memory
    let small = img.thumbnail(128, 128).to_rgba8();
    let size = [small.width() as usize, small.height() as usize];
    Some(egui::ColorImage::from_rgba_unmultiplied(size, small.as_raw()))
}

// which picture a song shows, as a number two songs share only when their art is the same.
// The tag is mixed in so a picture and a folder can never land on the same number
fn art_of(path: &Path) -> u64 {
    match cover_bytes(path) {
        Some(bytes) => {
            let mut h = 0xcbf2_9ce4_8422_2325u64;
            for &b in &bytes { h ^= b as u64; h = h.wrapping_mul(0x100_0000_01b3); }
            // the length too, so two pictures can't match by coincidence of the mixing
            h ^= (bytes.len() as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
            h
        }
        // no picture of its own: songs in one folder still show that folder's image
        None => {
            let parent = path.parent().map_or(String::new(), |p| p.to_string_lossy().into_owned());
            let mut h = 0x517c_c1b7_2722_0a95u64;
            for b in parent.bytes() { h ^= b as u64; h = h.wrapping_mul(0x100_0000_01b3); }
            h
        }
    }
}

// puts a picture into the song's file, replacing whatever art it carried, so the cover
// travels with the card. Returns the song's new picture, for the cache
fn write_art(path: &Path, bytes: &[u8]) -> Option<u64> {
    use lofty::picture::{MimeType, Picture, PictureType};
    let mime = match image::guess_format(bytes).ok()? {
        image::ImageFormat::Png => Some(MimeType::Png),
        image::ImageFormat::Jpeg => Some(MimeType::Jpeg),
        image::ImageFormat::Gif => Some(MimeType::Gif),
        image::ImageFormat::Bmp => Some(MimeType::Bmp),
        image::ImageFormat::WebP => Some(MimeType::Unknown("image/webp".into())),
        _ => None,
    };
    let mut file = lofty::read_from_path(path).ok()?;
    let tag_type = file.primary_tag_type();
    if file.tag(tag_type).is_none() { file.insert_tag(lofty::tag::Tag::new(tag_type)); }
    let tag = file.tag_mut(tag_type)?;
    // a file's picture is not always tagged as the front cover, so every picture goes, not
    // just one of that type, or the file would end up with two
    while !tag.pictures().is_empty() { tag.remove_picture(0); }
    tag.push_picture(Picture::new_unchecked(PictureType::CoverFront, mime, None, bytes.to_vec()));
    file.save_to_path(path, lofty::config::WriteOptions::default()).ok()?;
    Some(art_of(path))
}

// the name a saved cover gets: the name it was saved under, cleaned of path characters, with the file's own extension
fn cover_file(bytes: &[u8], name: &str) -> String {
    let ext = match image::guess_format(bytes) {
        Ok(image::ImageFormat::Png) => "png",
        Ok(image::ImageFormat::Gif) => "gif",
        Ok(image::ImageFormat::WebP) => "webp",
        Ok(image::ImageFormat::Bmp) => "bmp",
        _ => "jpg",
    };
    let safe: String = name.chars().map(|c| if c.is_control() || "/\\:*?\"<>|".contains(c) { ' ' } else { c }).collect();
    let safe: String = safe.split_whitespace().collect::<Vec<_>>().join(" ");
    let safe = safe.trim_matches('.');
    format!("{}.{ext}", if safe.is_empty() { "cover".to_string() } else { safe.to_string() })
}

// a fingerprint of every song file on the card (path, size, modified time), so a change is noticed
// without reading the files. Order doesn't matter, so no sorting is needed
fn card_signature(root: &Path) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut total: u64 = 0;
    let files = walkdir::WalkDir::new(root).into_iter()
        .filter_entry(|e| e.depth() == 0 || !e.file_name().to_string_lossy().starts_with('.'))
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file());
    for e in files {
        let ext = e.path().extension().and_then(|x| x.to_str()).map(str::to_lowercase).unwrap_or_default();
        if !AUDIO.contains(&ext.as_str()) { continue; }
        let mut h = std::collections::hash_map::DefaultHasher::new();
        e.path().hash(&mut h);
        if let Ok(m) = e.metadata() {
            m.len().hash(&mut h);
            m.modified().ok().hash(&mut h);
        }
        total = total.wrapping_add(h.finish());
    }
    total
}

// badge colour for each rating
fn label_colour(label: &str) -> egui::Color32 {
    match label {
        "E" => egui::Color32::from_rgb(220, 60, 60),
        "M" => egui::Color32::from_rgb(235, 200, 40),
        "C" => egui::Color32::from_rgb(60, 170, 90),
        "I" => egui::Color32::from_rgb(150, 90, 210),
        _ => egui::Color32::from_rgb(80, 130, 220),
    }
}

// a playlist without a picture of its own gets a tile: its initials on a colour picked
// from its name, so two playlists never look alike by accident
fn letter_tile(ui: &mut egui::Ui, name: &str, size: f32) {
    const PALETTE: [egui::Color32; 8] = [
        egui::Color32::from_rgb(30, 215, 96), egui::Color32::from_rgb(80, 130, 220),
        egui::Color32::from_rgb(150, 90, 210), egui::Color32::from_rgb(235, 120, 60),
        egui::Color32::from_rgb(220, 60, 60), egui::Color32::from_rgb(40, 170, 190),
        egui::Color32::from_rgb(235, 200, 40), egui::Color32::from_rgb(200, 70, 150),
    ];
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in name.bytes() { hash ^= b as u64; hash = hash.wrapping_mul(0x100_0000_01b3); }
    let colour = PALETTE[(hash >> 7) as usize % PALETTE.len()];
    let initials: String = name.split_whitespace().filter(|w| w.chars().any(char::is_alphanumeric))
        .take(2).filter_map(|w| w.chars().next()).flat_map(char::to_uppercase).collect();
    let initials = if initials.is_empty() { "♪".to_string() } else { initials };
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, egui::Rounding::same(size * 0.14), colour.linear_multiply(0.55));
    painter.text(rect.center(), egui::Align2::CENTER_CENTER, initials,
        egui::FontId::proportional(size * 0.42), egui::Color32::WHITE);
}

// the start of a playlist's icon file name: its name with anything odd turned into _, plus a
// short fingerprint of the exact name, so "Rock!" and "Rock?" (or two emoji-only names) never share one file
fn icon_stem(name: &str) -> String {
    let safe: String = name.chars().take(40).map(|c| if c.is_alphanumeric() { c } else { '_' }).collect();
    let mut h: u32 = 0x811c_9dc5;
    for b in name.bytes() { h ^= b as u32; h = h.wrapping_mul(0x0100_0193); }
    format!("{safe}-{h:08x}")
}

// draws a rating as coloured tiles; the EMC mix shows red, yellow and green side by side
fn badge(ui: &mut egui::Ui, label: &str) {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for c in label.chars() {
            let c = c.to_string();
            let podcast = c == "P";
            let back = if podcast { ui.visuals().selection.bg_fill } else { label_colour(&c) };
            let text = if c == "M" || (podcast && back.r() > 128) { egui::Color32::BLACK } else { egui::Color32::WHITE };
            let tile = ui.label(egui::RichText::new(format!(" {c} ")).strong().color(text).background_color(back));
            if podcast { tile.on_hover_text("Podcast"); }
        }
    });
}

fn fold_row(ui: &mut egui::Ui, label: &str, name: &str) -> bool {
    let id = ui.id().with(("cardify_fold", name));
    let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, false);
    let open = state.is_open();
    if ui::menu_row(ui, label, open).clicked() { state.set_open(!open); }
    state.store(ui.ctx());
    open
}

fn fold_body<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.spacing_mut().indent = 12.0;
    let body = ui.indent("cardify_fold_body", add).inner;
    ui.add_space(2.0);
    body
}

fn typing(ctx: &egui::Context, fixes: &HashMap<String, (String, String, String)>) -> bool {
    ctx.memory(|m| m.focused().is_some_and(|f| {
        f == egui::Id::new("search") || f == egui::Id::new("new_playlist") || f == egui::Id::new("artist_filter")
            || f == egui::Id::new("move_album") || f == egui::Id::new("genre_custom") || f == egui::Id::new("rename_playlist")
            || f == egui::Id::new("playlist_rename") || f == egui::Id::new("play_icon") || f == egui::Id::new("pause_icon")
            || f == egui::Id::new("spotify_link") || f == egui::Id::new("spotify_client") || f == egui::Id::new("dj_time")
            || f == egui::Id::new("dj_a") || f == egui::Id::new("dj_b") || f == egui::Id::new("video_find")
            || f == egui::Id::new("settings_spotify_client") || f == egui::Id::new("own_name") || f == egui::Id::new("own_code")
            || f == egui::Id::new("edit_title") || f == egui::Id::new("edit_artist") || f == egui::Id::new("edit_album")
            || fixes.keys().any(|k| f == egui::Id::new(("fix_name", k)) || f == egui::Id::new(("fix_artist", k)) || f == egui::Id::new(("fix_album", k)))
    }))
}

const GENRES: &[&str] = &[
    "Pop", "Hip-Hop", "Rap", "Trap", "Phonk", "Plugg", "Pluggnb", "Rage", "Drill", "Boom Bap", "Cloud Rap", "Emo Rap",
    "R&B", "Alt R&B", "Soul", "Funk", "Disco", "Lofi", "Lofi Hip-Hop", "Chillhop", "Jazz", "Blues", "Gospel",
    "Rock", "Alternative", "Indie", "Punk", "Metal", "Grunge", "Shoegaze",
    "Electronic", "House", "Techno", "EDM", "Dubstep", "Drum & Bass", "Synthwave", "Hyperpop", "Ambient", "Chillwave",
    "Latin", "Reggaeton", "Afrobeats", "Reggae", "Dancehall", "K-Pop", "J-Pop",
    "Country", "Classic Country", "Country Pop", "Country Rock", "Country Rap", "Bro-Country", "Outlaw Country", "Honky-Tonk",
    "Alt-Country", "Americana", "Bluegrass", "Southern Rock", "Red Dirt", "Western", "Folk", "Classical",
    "Soundtrack", "Instrumental", "Experimental",
];

const THEMES: [&str; 12] = ["Studio", "Liquid Glass", "Aurora", "Ember", "Mono", "Spotify", "Dark", "Light", "Midnight", "Forest", "Rose", "Custom"];

// Mac and Linux use HOME, Windows uses USERPROFILE
fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap_or_default())
}

fn colour_file() -> PathBuf {
    home().join(".card-player-colours")
}

fn load_theme() -> String {
    fs::read_to_string(theme_file()).unwrap_or_else(|_| "Studio".into())
}

// your own background, highlight, text and accent colours, saved as twelve numbers
// (older files hold nine: the accent was the app's own green then)
fn load_colours() -> [[u8; 3]; 4] {
    colours_from(&fs::read_to_string(colour_file()).unwrap_or_default())
}

fn colours_from(text: &str) -> [[u8; 3]; 4] {
    let n: Vec<u8> = text.split_whitespace().filter_map(|v| v.parse().ok()).collect();
    if n.len() < 9 { return [[24, 24, 32], [120, 80, 200], [235, 235, 240], [30, 215, 96]]; }
    let accent = if n.len() >= 12 { [n[9], n[10], n[11]] } else { [30, 215, 96] };
    [[n[0], n[1], n[2]], [n[3], n[4], n[5]], [n[6], n[7], n[8]], accent]
}

// what you can change about how the player looks, kept in ~/.card-player-look:
// "play icon", "pause icon", then the progress bar's colour and how thick it is
struct Look {
    play_icon: String,
    pause_icon: String,
    bar: [u8; 3],
    bar_height: f32,
}

fn look_file() -> PathBuf { home().join(".card-player-look") }

fn prefs_file() -> PathBuf { home().join(".card-player-style") }

fn backgrounds_dir() -> PathBuf { home().join(".cardify-backgrounds") }

fn backgrounds() -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = fs::read_dir(backgrounds_dir()).into_iter().flatten().flatten().map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()).is_some_and(|e| ["png", "jpg", "jpeg"].contains(&e.to_lowercase().as_str())))
        .collect();
    found.sort();
    found
}

fn upload_backgrounds() -> Option<PathBuf> {
    let picked = rfd::FileDialog::new().add_filter("Picture", &["png", "jpg", "jpeg"]).pick_files()?;
    fs::create_dir_all(backgrounds_dir()).ok()?;
    let mut last = None;
    for src in picked {
        let Some(name) = src.file_name() else { continue };
        let mut dest = backgrounds_dir().join(name);
        let mut n = 2;
        while dest.exists() {
            let stem = src.file_stem().and_then(|s| s.to_str()).unwrap_or("background");
            let ext = src.extension().and_then(|s| s.to_str()).unwrap_or("png");
            dest = backgrounds_dir().join(format!("{stem} {n}.{ext}"));
            n += 1;
        }
        if fs::copy(&src, &dest).is_ok() { last = Some(dest); }
    }
    last
}

fn load_prefs() -> ui::Prefs {
    ui::Prefs::from_text(&fs::read_to_string(prefs_file()).unwrap_or_default())
}

impl Default for Look {
    fn default() -> Self {
        Look { play_icon: "▶".into(), pause_icon: "⏸".into(), bar: [255, 77, 141], bar_height: 6.0 }
    }
}

fn load_look() -> Look {
    look_from(&fs::read_to_string(look_file()).unwrap_or_default())
}

fn look_from(text: &str) -> Look {
    let mut look = Look::default();
    let lines: Vec<&str> = text.lines().collect();
    // the icons are whatever you typed, so a line of its own each; a blank one falls back to the default
    if let Some(icon) = lines.first().map(|l| l.trim()).filter(|i| !i.is_empty()) { look.play_icon = icon.into(); }
    if let Some(icon) = lines.get(1).map(|l| l.trim()).filter(|i| !i.is_empty()) { look.pause_icon = icon.into(); }
    if let Some(bar) = lines.get(2) {
        let n: Vec<u8> = bar.split_whitespace().filter_map(|v| v.parse().ok()).collect();
        if n.len() == 3 { look.bar = [n[0], n[1], n[2]]; }
    }
    if let Some(height) = lines.get(3).and_then(|h| h.trim().parse::<f32>().ok()) { look.bar_height = height.clamp(2.0, 24.0); }
    look
}

fn save_look(look: &Look) {
    // the icons sit on lines of their own, so a tab or a line break in them would break the file
    let clean = |icon: &str| icon.replace(['\t', '\n', '\r'], " ").trim().to_string();
    let text = format!("{}\n{}\n{} {} {}\n{}\n",
        clean(&look.play_icon), clean(&look.pause_icon),
        look.bar[0], look.bar[1], look.bar[2], look.bar_height);
    let _ = fs::write(look_file(), text);
}

// the accent the app draws itself in: its title, the round play button and the progress bar
fn accent_of(c: [[u8; 3]; 4]) -> egui::Color32 {
    let [r, g, b] = c[3];
    egui::Color32::from_rgb(r, g, b)
}

fn custom(c: [[u8; 3]; 4]) -> egui::Visuals {
    let [bg, accent, text] = [c[0], c[1], c[2]].map(|[r, g, b]| egui::Color32::from_rgb(r, g, b));
    let bright = c[0].iter().map(|&v| v as u32).sum::<u32>() > 382;
    let mut v = if bright { egui::Visuals::light() } else { egui::Visuals::dark() };
    v.panel_fill = bg;
    v.window_fill = bg;
    v.selection.bg_fill = accent;
    v.hyperlink_color = accent;
    v.override_text_color = Some(text);
    v.widgets.inactive.weak_bg_fill = accent.linear_multiply(0.35);
    v.widgets.hovered.weak_bg_fill = accent.linear_multiply(0.6);
    v
}

// the green Spotify is known by, and the greys around it
fn spotify_green() -> egui::Color32 { egui::Color32::from_rgb(30, 215, 96) }
fn spotify_grey() -> egui::Color32 { egui::Color32::from_rgb(179, 179, 179) }

fn spotify() -> egui::Visuals {
    use egui::Color32 as C;
    let mut v = egui::Visuals::dark();
    let (base, raised, hover) = (C::from_rgb(18, 18, 18), C::from_rgb(36, 36, 36), C::from_rgb(42, 42, 42));
    v.panel_fill = base;
    v.window_fill = C::from_rgb(24, 24, 24);
    v.extreme_bg_color = C::from_rgb(40, 40, 40);
    v.faint_bg_color = C::from_rgb(27, 27, 27);
    v.window_stroke = egui::Stroke::new(1.0_f32, C::from_rgb(48, 48, 48));
    v.selection.bg_fill = spotify_green();
    v.selection.stroke = egui::Stroke::new(1.0_f32, C::BLACK);
    v.hyperlink_color = C::WHITE;
    // text: bright white, dimmed, and the grey Spotify uses for the second line of a song
    v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, C::from_rgb(245, 245, 245));
    v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, C::from_rgb(220, 220, 220));
    v.widgets.inactive.bg_fill = raised;
    v.widgets.inactive.weak_bg_fill = C::from_rgb(30, 30, 30);
    v.widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, C::WHITE);
    v.widgets.hovered.bg_fill = hover;
    v.widgets.hovered.weak_bg_fill = hover;
    v.widgets.active.bg_fill = C::from_rgb(58, 58, 58);
    v.widgets.active.weak_bg_fill = C::from_rgb(58, 58, 58);
    v.widgets.open.weak_bg_fill = hover;
    let round = egui::Rounding::same(6.0);
    v.widgets.inactive.rounding = round;
    v.widgets.hovered.rounding = round;
    v.widgets.active.rounding = round;
    v.widgets.open.rounding = round;
    v.widgets.noninteractive.rounding = round;
    v.window_rounding = egui::Rounding::same(8.0);
    v.menu_rounding = egui::Rounding::same(8.0);
    v
}

fn visuals(name: &str) -> egui::Visuals {
    use egui::Color32 as C;
    if name == "Spotify" { return spotify(); }
    if name == glass::NAME { return glass::visuals(); }
    if let Some(v) = ui::themed(name) { return v; }
    let (mut v, colors) = match name {
        "Light" => return egui::Visuals::light(),
        "Midnight" => (egui::Visuals::dark(), Some((C::from_rgb(16, 20, 44), C::from_rgb(70, 90, 190)))),
        "Forest" => (egui::Visuals::dark(), Some((C::from_rgb(18, 34, 26), C::from_rgb(45, 120, 80)))),
        "Rose" => (egui::Visuals::light(), Some((C::from_rgb(253, 236, 240), C::from_rgb(240, 160, 185)))),
        _ => (egui::Visuals::dark(), None),
    };
    if let Some((background, accent)) = colors {
        v.panel_fill = background;
        v.window_fill = background;
        v.selection.bg_fill = accent;
    }
    v
}

fn zoom_file() -> PathBuf {
    theme_file().with_file_name(".card-player-zoom")
}

fn theme_file() -> PathBuf {
    home().join(".card-player-theme")
}

const STORE: &str = "cardify.txt";
const MARK: &str = "## cardify: ";

fn spare_store(root: &Path) -> PathBuf {
    let name: String = root.to_string_lossy().chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '.' { c } else { '_' }).collect();
    home().join(".cardify-cards").join(name).join(STORE)
}

fn store_sections(root: &Path) -> Vec<(String, String)> {
    let mut sections: Vec<(String, String)> = Vec::new();
    let text = fs::read_to_string(spare_store(root)).or_else(|_| fs::read_to_string(root.join(STORE))).unwrap_or_default();
    for line in text.lines() {
        if let Some(name) = line.strip_prefix(MARK) {
            sections.push((name.trim().to_string(), String::new()));
        } else if let Some((_, text)) = sections.last_mut() {
            text.push_str(line);
            text.push('\n');
        }
    }
    sections
}

fn store_save(root: &Path, sections: &[(String, String)]) -> std::io::Result<()> {
    let mut all = String::from("# Cardify keeps this card's playlists, plays, likes and settings here.\n");
    for (name, text) in sections {
        all.push_str(MARK);
        all.push_str(name);
        all.push('\n');
        all.push_str(text);
        if !text.is_empty() && !text.ends_with('\n') { all.push('\n'); }
    }
    let spare = root.join("cardify.tmp");
    let on_card = fs::write(&spare, &all).and_then(|_| fs::rename(&spare, root.join(STORE)));
    if on_card.is_ok() {
        let _ = fs::remove_file(spare_store(root));
        return Ok(());
    }
    if fs::read_dir(root).is_err() {
        return Err(std::io::Error::new(std::io::ErrorKind::NotFound, "the card is not there"));
    }
    let kept = spare_store(root);
    if let Some(dir) = kept.parent() { fs::create_dir_all(dir)?; }
    fs::write(kept, all)
}

fn card_read(root: &Path, name: &str) -> String {
    store_sections(root).into_iter().find(|(n, _)| n == name).map(|(_, t)| t)
        .unwrap_or_else(|| fs::read_to_string(root.join(name)).unwrap_or_default())
}

fn card_text(root: &Path, name: &str) -> std::io::Result<String> { Ok(card_read(root, name)) }

fn card_write(root: &Path, name: &str, text: impl AsRef<str>) -> std::io::Result<()> {
    let text = text.as_ref();
    let mut sections = store_sections(root);
    match sections.iter_mut().find(|(n, _)| n == name) {
        Some(section) => section.1 = text.to_string(),
        None => sections.push((name.to_string(), text.to_string())),
    }
    store_save(root, &sections)?;
    let _ = fs::remove_file(root.join(name));
    Ok(())
}

// cards written by earlier versions kept one file each; they are folded into cardify.txt once
fn card_migrate(root: &Path) {
    let known = ["order.txt", "liked.txt", "recent.txt", "genres.txt", "labels.txt", "playlists.txt", "playlist-order.txt",
        "videos.txt", "covers.txt", "playlist-icons.txt", "albums.txt"];
    let mut sections = store_sections(root);
    let mut found = Vec::new();
    for e in fs::read_dir(root).into_iter().flatten().filter_map(Result::ok) {
        let name = e.file_name().to_string_lossy().to_string();
        let wrapped = name.starts_with("wrapped-") && name.ends_with(".txt");
        if !(known.contains(&name.as_str()) || wrapped) || !e.path().is_file() { continue; }
        if !sections.iter().any(|(n, _)| *n == name) {
            sections.push((name.clone(), fs::read_to_string(e.path()).unwrap_or_default()));
        }
        found.push(name);
    }
    if found.is_empty() { return; }
    if store_save(root, &sections).is_ok() {
        for name in found { let _ = fs::remove_file(root.join(name)); }
    }
}

// remembers which cards you have added, so the list is there next time. One path per line: the
// first is the card open now, the rest the others listed under Cards
fn card_file() -> PathBuf {
    home().join(".card-player-card")
}

fn cards_from(text: &str) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let path = PathBuf::from(line);
        if !paths.contains(&path) { paths.push(path); }
    }
    paths
}

fn load_cards() -> Vec<PathBuf> { cards_from(&fs::read_to_string(card_file()).unwrap_or_default()) }

fn cards_text(paths: &[PathBuf]) -> String {
    paths.iter().map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>().join("\n")
}

fn save_cards(paths: &[PathBuf]) { let _ = fs::write(card_file(), cards_text(paths)); }

fn load_card_file() -> PathBuf {
    let text = fs::read_to_string(card_file()).unwrap_or_default();
    let first = text.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("").to_string();
    PathBuf::from(first)
}

// the Spotify sign-in is yours, not the card's, so it is kept on this Mac
fn token_file() -> PathBuf { home().join(".card-player-spotify") }
fn client_file() -> PathBuf { home().join(".card-player-spotify-client") }

fn load_token() -> Option<String> {
    let text = fs::read_to_string(token_file()).ok()?;
    text.lines().next().map(str::trim).filter(|t| !t.is_empty()).map(String::from)
}

fn save_token(refresh: &str) {
    let _ = fs::write(token_file(), refresh);
}

fn load_client_id() -> String { fs::read_to_string(client_file()).unwrap_or_default().trim().to_string() }
fn save_client_id(id: &str) { let _ = fs::write(client_file(), id); }

// "Tyler, The Creator, Daniel Caesar" is two artists, but "Tyler, The Creator" is one:
// a whole name the card already knows stays together, and the rest splits on commas
fn artists_of(text: &str, known: &HashSet<String>) -> Vec<String> {
    let text = text.replace(';', ",");
    let tokens: Vec<&str> = text.split(',').map(str::trim).filter(|t| !t.is_empty()).collect();
    let n = tokens.len();
    let mut found = vec![];
    let mut matched = false;
    let mut i = 0;
    while i < n {
        // the longest known name starting here that isn't the whole line
        let longest = (i + 1..=n).rev().find(|&j| !(i == 0 && j == n) && known.contains(&tokens[i..j].join(", ")));
        match longest {
            Some(j) => { found.push(tokens[i..j].join(", ")); matched = true; i = j; }
            None => { found.push(tokens[i].to_string()); i += 1; }
        }
    }
    // nothing recognised inside it: the whole line is one artist
    if !matched || found.is_empty() { found = vec![text]; }
    found
}

// a song file and a Spotify track are the same only when the title matches and the artists
// are the same set. Nothing is guessed from a like-sounding name
fn same_track(song: &Song, track: &spotify::Track, known: &HashSet<String>) -> bool {
    let name = |text: &str| text.trim().to_lowercase();
    if name(&song.name) != name(&track.title) { return false; }
    let set = |names: &[String]| -> BTreeSet<String> {
        names.iter().map(|n| name(n)).filter(|n| !n.is_empty()).collect()
    };
    let theirs = set(&artists_of(&track.artists, known));
    if theirs.is_empty() { return false; }
    // the song's own split-up artists when they were worked out, otherwise its single artist tag
    let ours = if song.artists.is_empty() { set(std::slice::from_ref(&song.artist)) } else { set(&song.artists) };
    ours == theirs
}

// one line of listening totals per song, so a whole year stays small
#[derive(Default)]
struct Stat { plays: u32, seconds: f32, artist: String, album: String, name: String }

fn load_stats(root: &Path, year: i32) -> HashMap<String, Stat> {
    stats_from(&card_text(root, &format!("wrapped-{year}.txt")).unwrap_or_default())
}

fn stats_from(text: &str) -> HashMap<String, Stat> {
    text.lines().filter_map(|l| {
        let f: Vec<&str> = l.split('\t').collect();
        if f.len() != 6 { return None; }
        let stat = Stat { plays: f[0].parse().ok()?, seconds: f[1].parse().ok()?, artist: f[2].into(), album: f[3].into(), name: f[4].into() };
        Some((f[5].to_string(), stat))
    }).collect()
}

// what the card probe thread found: whether the open card is there (or where macOS put it again
// after a reinsert), the fingerprint of its songs, and which of the listed cards are connected
struct Probe { generation: u32, root: PathBuf, found: Option<PathBuf>, sig: Option<u64>, cards: Vec<(PathBuf, bool)> }

// what refresh() keeps while the card is read again, put back once the new songs are in
struct Restore {
    before: usize,
    sink: Option<Sink>,
    view: View,
    playing: Option<String>,
    queue: Vec<String>,
    heard: (f32, f32, f32, bool, f32),
    marks: (String, Option<f32>, Option<f32>, bool, String, String),
}

// everything read off the card when it opens, gathered on its own thread so the window keeps
// answering while a slow card, or one with thousands of songs, is read
struct CardData {
    songs: Vec<Song>,
    liked: HashSet<String>,
    positions: HashMap<String, u32>,
    year: i32,
    january: bool,
    stats: HashMap<String, Stat>,
    wrapped: HashMap<i32, HashMap<String, Stat>>,
    past_years: Vec<i32>,
    past_plays: HashMap<String, u32>,
    recent: Vec<String>,
    moves: HashMap<String, (String, String)>,
    art_picks: HashMap<String, String>,
    playlist_icons: HashMap<String, String>,
    spotify_links: HashMap<String, String>,
    genres: HashMap<String, String>,
    labels: HashMap<String, String>,
    playlists: BTreeMap<String, Vec<String>>,
    playlist_order: Vec<String>,
    videos: HashMap<String, String>,
    clips: Vec<Clip>,
    cues: HashMap<String, Vec<f32>>,
    loops: HashMap<String, Vec<(f32, f32)>>,
    last: Option<(String, f32, f32, f32)>,
    untagged: Option<usize>,
}

fn album_key_in(root: &Path, id: &AlbumId) -> String {
    let group = Path::new(&id.1).strip_prefix(root).map_or(id.1.clone(), |p| p.to_string_lossy().replace('\\', "/"));
    format!("album\t{}\t{group}", id.0)
}

fn split_artists_in(songs: &mut [Song]) {
    let known: HashSet<String> = songs.iter().map(|s| s.artist.clone()).collect();
    for song in songs { song.artists = artists_of(&song.artist, &known); }
}

fn pick_end_in(songs: &[Song], picks: &HashMap<String, String>, key: &str) -> Option<usize> {
    let mut key = key.to_string();
    let mut seen: HashSet<String> = HashSet::new();
    while let Some(source) = picks.get(&key) {
        if !seen.insert(key.clone()) { return None; }
        let j = songs.iter().position(|s| &s.key == source)?;
        key = songs[j].key.clone();
        if !picks.contains_key(&key) { return Some(j); }
    }
    None
}

fn apply_art_picks_in(songs: &mut [Song], picks: &HashMap<String, String>) {
    for i in 0..songs.len() {
        if !picks.contains_key(&songs[i].key) { continue; }
        let art = match pick_end_in(songs, picks, &songs[i].key) {
            Some(j) if j != i => songs[j].art,
            _ => art_of(&songs[i].path),
        };
        songs[i].art = art;
    }
}

fn find_clips_in(root: &Path, videos: &HashMap<String, String>, songs: &[Song]) -> Vec<Clip> {
    let mut dirs = vec![root.to_path_buf(), root.join("videos")];
    for e in fs::read_dir(root).into_iter().flatten().filter_map(Result::ok) {
        let name = e.file_name().to_string_lossy().to_lowercase();
        if ["videos", "music videos", "music video", "clips"].contains(&name.as_str()) { dirs.push(e.path()); }
    }
    let mut seen: Vec<PathBuf> = Vec::new();
    dirs.retain(|dir| match fs::canonicalize(dir) {
        Ok(real) => !seen.contains(&real) && { seen.push(real); true },
        Err(_) => false,
    });
    let mut found: Vec<(String, String)> = Vec::new();
    for dir in dirs {
        for e in fs::read_dir(&dir).into_iter().flatten().filter_map(Result::ok) {
            let path = e.path();
            let Some(file) = path.file_name().map(|n| n.to_string_lossy().into_owned()).filter(|n| !n.starts_with('.')) else { continue };
            let Some(ext) = path.extension().and_then(|x| x.to_str()).map(str::to_lowercase) else { continue };
            if !VIDEO.contains(&ext.as_str()) || !path.is_file() { continue; }
            if !found.iter().any(|(_, name)| *name == file) {
                let path = path.strip_prefix(root).map_or(file.clone(), |p| p.to_string_lossy().into_owned());
                found.push((path, file));
            }
        }
    }
    let mut clips: Vec<Clip> = found.into_iter().map(|(path, file)| Clip { path, key: None, name: file.clone(), artist: String::new(), file }).collect();
    for clip in &mut clips {
        clip.key = videos.iter().find(|(_, name)| **name == clip.file).map(|(key, _)| key.clone());
        if clip.key.is_none() {
            let stem = clip.file_stem().to_lowercase();
            clip.key = (0..songs.len()).find(|&i| {
                let song = &songs[i];
                let name = song.name.to_lowercase();
                if name.is_empty() { return false; }
                if stem == name { return true; }
                let after = |text: &str| stem.strip_prefix(text).and_then(|rest| rest.chars().next());
                if after(&name).is_some_and(|c| c == '(' || c == '[') { return true; }
                if song.artist.is_empty() { return false; }
                let whole = format!("{} - {name}", song.artist.to_lowercase());
                stem == whole || after(&whole).is_some_and(|c| c.is_whitespace() || c == '(' || c == '[' || c == '-')
            }).map(|i| songs[i].key.clone());
        }
        if let Some(song) = clip.key.as_ref().and_then(|k| songs.iter().find(|s| &s.key == k)) {
            clip.name = song.name.clone();
            clip.artist = song.artist.clone();
        }
    }
    clips.sort_by_key(|c| (c.name.to_lowercase(), c.file.clone()));
    clips
}

fn load_card(root: &Path) -> CardData {
    card_migrate(root);
    let sections = store_sections(root);
    let read = |name: &str| -> String {
        sections.iter().find(|(n, _)| n == name).map(|(_, t)| t.clone())
            .unwrap_or_else(|| fs::read_to_string(root.join(name)).unwrap_or_default())
    };
    let has = |name: &str| sections.iter().any(|(n, _)| n == name) || root.join(name).is_file();
    let mut songs: Vec<Song> = walkdir::WalkDir::new(root)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|e| e.depth() == 0 || !e.file_name().to_string_lossy().starts_with('.'))
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| {
            let path = e.into_path();
            let ext = path.extension()?.to_str()?.to_lowercase();
            if !AUDIO.contains(&ext.as_str()) { return None; }
            let key = path.strip_prefix(root).ok()?.to_string_lossy().replace('\\', "/");
            let name = nfc(&path.file_stem()?.to_string_lossy());
            let folder = path.parent()?.file_name().map_or("Card".into(), |f| nfc(&f.to_string_lossy()));
            let Tags { album, artist, order, name: title, missing } = tags(&path, &folder);
            let name = title.unwrap_or(name);
            let art = art_of(&path);
            Some(Song { path, key, name, folder, orig: album.clone(), album, artist, artists: vec![], order, missing, art })
        })
        .collect();
    split_artists_in(&mut songs);
    let liked = read("liked.txt").lines().map(String::from).collect();
    let positions = read("order.txt").lines().filter_map(|l| l.split_once('\t'))
        .filter_map(|(n, key)| Some((key.to_string(), n.parse().ok()?))).collect();
    let today = chrono::Local::now();
    let year = today.year();
    let stats = stats_from(&read(&format!("wrapped-{year}.txt")));
    let past_years: Vec<i32> = (2026..year).filter(|y| has(&format!("wrapped-{y}.txt"))).collect();
    let mut wrapped: HashMap<i32, HashMap<String, Stat>> = HashMap::new();
    for &y in &past_years { wrapped.insert(y, stats_from(&read(&format!("wrapped-{y}.txt")))); }
    let mut past_plays: HashMap<String, u32> = HashMap::new();
    for year_stats in wrapped.values() {
        for (key, stat) in year_stats { *past_plays.entry(key.clone()).or_default() += stat.plays; }
    }
    let recent = read("recent.txt").lines().map(String::from).collect();
    let moves: HashMap<String, (String, String)> = read("albums.txt").lines().filter_map(|l| {
        let f: Vec<&str> = l.split('\t').collect();
        (f.len() == 3).then(|| (f[0].to_string(), (f[1].to_string(), f[2].to_string())))
    }).collect();
    let existing: HashMap<String, AlbumId> = songs.iter().map(|s| (album_key_in(root, &s.orig), s.orig.clone())).collect();
    for song in &mut songs {
        if let Some((title, group)) = moves.get(&song.key) {
            let key = format!("album\t{title}\t{group}");
            song.album = existing.get(&key).cloned().unwrap_or((title.clone(), group.clone()));
        }
    }
    let art_picks: HashMap<String, String> = read("covers.txt").lines().filter_map(|l| l.split_once('\t'))
        .map(|(key, source)| (key.to_string(), source.to_string())).collect();
    apply_art_picks_in(&mut songs, &art_picks);
    let mut playlist_icons: HashMap<String, String> = HashMap::new();
    let mut spotify_links: HashMap<String, String> = HashMap::new();
    for line in read("playlist-icons.txt").lines() {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 2 { continue; }
        if !f[1].is_empty() { playlist_icons.insert(f[0].to_string(), f[1].to_string()); }
        if let Some(link) = f.get(2).filter(|l| !l.is_empty()) { spotify_links.insert(f[0].to_string(), link.to_string()); }
    }
    let genres = read("genres.txt").lines().filter_map(|l| l.split_once('\t')).map(|(genre, key)| (key.to_string(), genre.to_string())).collect();
    let labels = read("labels.txt").lines().filter_map(|l| l.split_once('\t')).map(|(label, key)| (key.to_string(), label.to_string())).collect();
    let mut playlists: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for line in read("playlists.txt").lines() {
        if let Some((name, key)) = line.split_once('\t') {
            let list = playlists.entry(name.into()).or_default();
            if !key.is_empty() { list.push(key.into()); }
        }
    }
    let playlist_order = read("playlist-order.txt").lines().map(String::from).collect();
    let videos: HashMap<String, String> = read("videos.txt").lines().filter_map(|l| l.split_once('\t'))
        .map(|(key, name)| (key.to_string(), name.to_string())).collect();
    let clips = find_clips_in(root, &videos, &songs);
    let cues = cues_from(&read("cues.txt"));
    let loops = loops_from(&read("loops.txt"));
    let last = last_from(&read("last.txt")).map(|(key, at, speed)| {
        let total = songs.iter().position(|s| s.key == key)
            .map_or(-1.0, |i| lofty::read_from_path(&songs[i].path).map_or(0.0, |f| f.properties().duration().as_secs_f32()));
        (key, at, speed, total)
    });
    let untagged = { let n = songs.iter().filter(|s| s.missing != 0).count(); (n > 0).then_some(n) };
    CardData { songs, liked, positions, year, january: today.month() == 1, stats, wrapped, past_years, past_plays, recent, moves, art_picks, playlist_icons, spotify_links, genres, labels, playlists, playlist_order, videos, clips, cues, loops, last, untagged }
}

// adds up one kind of thing (artists, albums or songs) and shows the biggest
// one line of widgets that fits in `width`. When it is too long it slides back and forth
// so everything can be read; clicks and hover text keep working while it moves
fn marquee(ui: &mut egui::Ui, id: egui::Id, width: f32, add: impl FnOnce(&mut egui::Ui)) {
    const SPEED: f32 = 40.0; // points per second
    const PAUSE: f64 = 1.5; // seconds to rest at each end
    let ctx = ui.ctx().clone();
    let width = width.max(40.0);
    let start = ui.cursor().min;
    // remembered from the last frame: how wide the line is, and when it began moving
    let content_w: f32 = ctx.data(|d| d.get_temp(id)).unwrap_or(0.0);
    let overflow = (content_w - width).max(0.0);
    let now = ctx.input(|i| i.time);
    let began: f64 = ctx.data_mut(|d| *d.get_temp_mut_or_insert_with(id.with("t"), || now));
    let offset = if overflow > 0.0 {
        let travel = overflow as f64 / SPEED as f64;
        let t = (now - began) % (2.0 * (travel + PAUSE));
        let along = if t < PAUSE { 0.0 }
            else if t < PAUSE + travel { t - PAUSE }
            else if t < 2.0 * PAUSE + travel { travel }
            else { travel - (t - 2.0 * PAUSE - travel) };
        (along * SPEED as f64) as f32
    } else { 0.0 };

    let mut clip = ui.clip_rect();
    clip.min.x = clip.min.x.max(start.x);
    clip.max.x = clip.max.x.min(start.x + width);
    let mut child = ui.child_ui(
        egui::Rect::from_min_size(start - egui::vec2(offset, 0.0), egui::vec2(10_000.0, 0.0)),
        egui::Layout::left_to_right(egui::Align::Min),
    );
    child.set_clip_rect(clip);
    child.spacing_mut().item_spacing.x = 0.0;
    add(&mut child);
    let used = child.min_rect();
    ui.allocate_rect(egui::Rect::from_min_size(start, egui::vec2(width, used.height())), egui::Sense::hover());

    let new_w = used.width();
    if (new_w - content_w).abs() > 0.5 { ctx.data_mut(|d| { d.insert_temp(id, new_w); d.insert_temp(id.with("t"), now); }); ctx.request_repaint(); }
    if new_w > width { ctx.request_repaint(); }
}

fn top(ui: &mut egui::Ui, title: &str, count: usize, items: impl Iterator<Item = (String, u32, f32)>) {
    let mut totals: HashMap<String, (u32, f32)> = HashMap::new();
    for (name, plays, seconds) in items.filter(|i| !i.0.is_empty()) {
        let t = totals.entry(name).or_default();
        t.0 += plays;
        t.1 += seconds;
    }
    let mut totals: Vec<_> = totals.into_iter().collect();
    totals.sort_by(|a, b| b.1 .1.total_cmp(&a.1 .1));
    ui.add_space(14.0);
    ui.heading(title);
    for (n, (name, (plays, seconds))) in totals.into_iter().take(count).enumerate() {
        ui.label(format!("{}. {name}  ·  {plays} plays, {} min", n + 1, (seconds / 60.0) as u32));
    }
}

// how a genre is written ("Lofi Hip-Hop", "Lo-Fi", "lofi hip hop") doesn't decide whether
// two songs are alike, so the words are matched loosely
fn genre_words(genre: &str) -> Vec<String> {
    let mut words: Vec<String> = genre.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty() && !["and", "the", "of", "music"].contains(&w.to_lowercase().as_str()))
        // "hop", "-hop" and " hop" are the same word
        .flat_map(|w| w.to_lowercase().strip_suffix("hop").map(|head| vec![head.to_string(), "hop".to_string()]).unwrap_or_else(|| vec![w.to_lowercase()]))
        .filter(|w| !w.is_empty())
        .collect();
    words.sort();
    words.dedup();
    words
}

fn genre_letters(genre: &str) -> String {
    genre.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

fn same_kind(a: &str, b: &str) -> bool {
    // "R&B" and "Lo-fi" have no words of their own, so those are compared by their letters
    if genre_letters(a) == genre_letters(b) { return true; }
    let (a, b) = (genre_words(a), genre_words(b));
    !a.is_empty() && a == b
}

// the reason a song is suggested, and how strongly it is wanted
fn why(app: &App, i: usize) -> Option<(f32, String)> {
    let song = &app.songs[i];
    let song_key = format!("song\t{}", song.key);
    let album_key = app.album_key(&song.album);
    let artist = song.artist.to_lowercase();
    let plays = app.plays(&song.key) as f32;
    let genre = app.genres.get(&song_key).or_else(|| app.genres.get(&album_key)).cloned();
    // (points, how many artists it shares, what to call it)
    let mut best: Option<(f32, usize, String)> = None;
    let mut offer = |points: f32, shared_artists: usize, text: String| {
        let better = best.as_ref().is_none_or(|(p, n, _)| points > *p || (points == *p && shared_artists > *n));
        if better { best = Some((points, shared_artists, text)); }
    };
    for (n, o) in app.recent.iter().enumerate() {
        if let Some(j) = app.songs.iter().position(|s| s.key == *o) {
            if j == i { continue; }
            let other = &app.songs[j];
            // something you played a minute ago counts for more than last week's
            let ago = 1.0 - n as f32 / app.recent.len().max(1) as f32;
            if !artist.is_empty() && other.artist == song.artist {
                offer(12.0 + 4.0 * ago, 1, format!("Because you played {}", other.name));
            } else {
                let shared = song.artists.iter().filter(|a| other.artists.contains(a)).count();
                if shared > 0 {
                    offer(8.0 + shared as f32 + ago, shared, format!("Shares an artist with {}", other.name));
                }
            }
        }
    }
    if let Some(g) = &genre {
        for s in &app.songs {
            if s.key == song.key { continue; }
            let skey = format!("song\t{}", s.key);
            let similar = app.genres.get(&skey).or_else(|| app.genres.get(&app.album_key(&s.album)));
            if similar.is_some_and(|o| same_kind(g, o)) {
                offer(6.0, 0, format!("More {g}"));
            }
        }
    }
    if let Some(l) = app.labels.get(&song_key).or_else(|| app.labels.get(&album_key)) {
        for s in &app.songs {
            if s.key == song.key { continue; }
            let skey = format!("song\t{}", s.key);
            let alike = app.labels.get(&skey).or_else(|| app.labels.get(&app.album_key(&s.album)));
            if alike == Some(l) {
                offer(3.0, 0, format!("Another {} rated song", l.chars().next().unwrap_or('E')));
            }
        }
    }
    if plays > 0.0 {
        if app.songs.iter().any(|s| s.key != song.key && app.plays(&s.key) as f32 > plays) {
            offer(2.0, 0, "You play this kind of song a lot".into());
        }
    }
    let favorite = app.songs.iter().filter(|s| s.artist == song.artist).map(|s| app.plays(&s.key) as f32).fold(0.0, f32::max);
    let from = if song.artist.is_empty() { "On your card".to_string() } else if favorite > 0.0 { format!("More from {}", song.artist) } else { format!("{} - not played yet", song.artist) };
    offer(1.0 + (favorite.min(50.0) / 10.0), 0, from);
    best.map(|(points, _, text)| {
        // songs you've played less come first within the same reason, so it stays fresh
        (points * 10.0 - plays, text)
    })
}

// one song per artist, up to `count`, best first: the pool is every song you haven't
// played in the last week, and when that runs out the ones you last played
fn suggest(app: &App, count: usize) -> Vec<(usize, String)> {
    let mut pool: Vec<(usize, f32, String)> = (0..app.songs.len())
        .filter(|&i| !app.recent.iter().take(25).any(|k| k == &app.songs[i].key))
        .filter_map(|i| why(app, i).map(|(score, text)| (i, score, text)))
        .collect();
    let mut picked: Vec<(usize, String)> = Vec::new();
    let mut artists: HashSet<String> = HashSet::new();
    let mut albums: HashSet<AlbumId> = HashSet::new();
    // two passes: first only artists not picked yet, then whatever is left
    for relaxed in [false, true] {
        pool.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let fresh: Vec<(usize, f32, String)> = pool.iter().filter(|(i, _, _)| {
            let s = &app.songs[*i];
            (relaxed || !artists.contains(&s.artist)) && (relaxed || !albums.contains(&s.album)) && !picked.iter().any(|p| p.0 == *i)
        }).cloned().collect();
        for (i, _, text) in fresh {
            if picked.len() >= count { break; }
            artists.insert(app.songs[i].artist.clone());
            albums.insert(app.songs[i].album.clone());
            picked.push((i, text));
        }
        if picked.len() >= count { break; }
    }
    picked
}

struct App {
    stats: HashMap<String, Stat>,
    year: i32,
    past_years: Vec<i32>,
    heard: f32,
    recent: Vec<String>,
    past_plays: HashMap<String, u32>,
    labels: HashMap<String, String>,
    filter: String,
    scrub: Option<(f32, Instant)>,
    counted: bool,
    last_pos: f32,
    unsaved: f32,
    missing: bool,
    video: Option<video::Player>,
    video_place: video::Place,
    video_full: bool,
    vis_place: video::Place,
    vis_full: bool,
    mini: bool,
    dropped: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
    drop_pending: Option<(Vec<PathBuf>, String)>,
    media: Option<MediaControls>,
    events: Option<mpsc::Receiver<MediaControlEvent>>,
    reported: Option<(usize, bool)>,
    ready_at: Option<Instant>,
    positions: HashMap<String, u32>,
    _stream: Option<OutputStream>,
    handle: Option<OutputStreamHandle>,
    sink: Option<Sink>,
    root: PathBuf,
    songs: Vec<Song>,
    // one texture per distinct picture, shared by every song that shows it
    covers: HashMap<u64, Option<egui::TextureHandle>>,
    // playlist icons, by the image file on the card
    icons: HashMap<String, Option<egui::TextureHandle>>,
    // the picture a song was given by hand, kept in covers.txt: song file -> the file whose art it uses
    art_picks: HashMap<String, String>,
    liked: HashSet<String>,
    view: View,
    // what to listen to next, worked out when the card, the plays or the recent songs change
    suggestions: Vec<(usize, String)>,
    suggest_sig: (usize, usize, u32, u32, u64),
    suggest_nonce: u32,
    search: String,
    length: f32,
    // how long the player itself thinks the song is; number keys aim inside this, so they can't overshoot
    seek_len: f32,
    // the last number-key jump: when, where to, and where we were
    last_seek: Option<(Instant, f32, f32)>,
    // where the song shown in the player bar was left when the app closed, for the first Play to resume there
    resume: Option<f32>,
    playlists: BTreeMap<String, Vec<String>>,
    // the order you put the playlists in, saved on the card as playlist-order.txt
    playlist_order: Vec<String>,
    // the playlist you last picked in the list on the left, which the arrow keys move,
    // and the one being renamed in place, with the name being typed
    side_sel: Option<String>,
    side_rename: Option<String>,
    side_text: String,
    // a playlist's own icon on the card, and the Spotify playlist it was linked to
    playlist_icons: HashMap<String, String>,
    // the box for renaming a playlist, and which playlist it currently holds the name of
    rename_text: String,
    rename_for: String,
    spotify_links: HashMap<String, String>,
    // Spotify's answer for a linked playlist: which of its tracks are on the card, and which aren't
    linked: Option<Linked>,
    // the link being pasted, and the reply from a sign-in or a fetch still running
    spotify_text: String,
    spotify_rx: mpsc::Receiver<SpotifyDone>,
    spotify_tx: mpsc::Sender<SpotifyDone>,
    // your own Spotify app's client ID, and the sign-in it started
    client_id: String,
    token: Option<String>,
    login_open: bool,
    // the playlist whose Spotify link is being pasted, and whether its missing tracks are shown
    link_for: Option<String>,
    show_missing: bool,
    new_name: String,
    moves: HashMap<String, (String, String)>,
    move_text: String,
    genres: HashMap<String, String>,
    genre_text: String,
    album_artist: String,
    theme: String,
    colours: [[u8; 3]; 4],
    // how the player looks otherwise: the play and pause icons, and the progress bar
    look: Look,
    show_colours: bool,
    settings_tab: usize,
    ffmpeg_at: Option<Option<PathBuf>>,
    video_pick: Option<(PathBuf, String)>,
    prefs: ui::Prefs,
    tap: visualizer::Tap,
    visual: visualizer::Visualizer,
    owns: Vec<own::Own>,
    own_at: Option<usize>,
    own_edit: bool,
    own_dirty: bool,
    own_delete: bool,
    own_note: String,
    own_pics: HashMap<String, Option<(egui::TextureHandle, egui::Vec2)>>,
    own_ground: Option<(u64, std::sync::Arc<egui::ColorImage>)>,
    show_about: bool,
    thumbs: HashMap<PathBuf, Option<egui::TextureHandle>>,
    queue: Vec<usize>,
    now: Option<usize>,
    shuffle: bool,
    repeat: bool,
    // DJ mode: timestamps and repeating parts by song key, the ends being marked, whether the part repeats, and the typed time
    cues: HashMap<String, Vec<f32>>,
    loops: HashMap<String, Vec<(f32, f32)>>,
    dj_a: Option<f32>,
    dj_b: Option<f32>,
    dj_on: bool,
    dj_time: String,
    dj_a_text: String,
    dj_b_text: String,
    // the length of a song that isn't playing, by its key, read once for the DJ timeline
    dj_len: (String, f32),
    // the song the marks A and B belong to, so they are dropped when another song comes along
    dj_key: String,
    volume: f32,
    speed: f32,
    scan: Option<(Instant, Instant)>,
    scanned: bool,
    // fast forward / rewind media key: direction, when it last arrived, and whether it is being held
    media_hold: Option<(f32, Instant, bool)>,
    // the song that glows after you click its name in the player, and the width of the player's button rows
    glow: Option<(usize, Instant, bool)>,
    controls_w: f32,
    right_w: f32,
    videos: HashMap<String, String>,
    // every music video on the card, worked out when it is loaded
    clips: Vec<Clip>,
    // the review page's new name, artist and album for a song, by the song's key
    fixes: HashMap<String, (String, String, String)>,
    // the Edit details window, open while the user is changing a song's or an album's tags or cover
    edit: Option<Edit>,
    // the video whose Remove button was pressed, waiting for it to be confirmed
    removing: Option<String>,
    // "Some (3) songs have no tags - view them?" until you look at them or put it away
    untagged: Option<usize>,
    video_tx: mpsc::Sender<(PathBuf, String, String, Result<(), String>)>,
    video_rx: mpsc::Receiver<(PathBuf, String, String, Result<(), String>)>,
    status: String,
    // watching the card for songs added or removed while the app is open, and for whether each
    // listed card is there, on a thread of its own so the window never waits on a stuck card
    watch_tx: mpsc::Sender<Probe>,
    watch_rx: mpsc::Receiver<Probe>,
    watch_last: Instant,
    watch_busy: bool,
    watch_gen: u32,
    card_sig: Option<u64>,
    pending_sig: Option<u64>,
    new_on_card: bool,
    cards_here: HashMap<PathBuf, bool>,
    probe_found: Option<Option<PathBuf>>,
    // the card's data is read on its own thread; `loading` is the card being read now
    load_tx: mpsc::Sender<(u32, PathBuf, CardData)>,
    load_rx: mpsc::Receiver<(u32, PathBuf, CardData)>,
    loading: Option<PathBuf>,
    load_gen: u32,
    pending_restore: Option<Restore>,
    reopen_after_insert: bool,
    pending_status: Option<String>,
    wrapped: HashMap<i32, HashMap<String, Stat>>,
    // the cards and folders you have added, the open one first, kept in .card-player-card one path a line
    card_list: Vec<PathBuf>,
}

impl App {
    fn new() -> Self {
        let (stream, handle) = match OutputStream::try_default() {
            Ok((stream, handle)) => (Some(stream), Some(handle)),
            Err(_) => (None, None),
        };
        let cards = load_cards();
        let card = cards.first().cloned().unwrap_or_else(load_card_file);
        let (video_tx, video_rx) = mpsc::channel();
        let (spotify_tx, spotify_rx) = mpsc::channel();
        let client_id = load_client_id();
        let token = load_token();
        let (watch_tx, watch_rx) = mpsc::channel();
        let (load_tx, load_rx) = mpsc::channel();
        Self {
            card_list: cards,
            watch_tx, watch_rx, watch_last: Instant::now().checked_sub(Duration::from_secs(10)).unwrap_or_else(Instant::now), watch_busy: false, watch_gen: 0, card_sig: None, pending_sig: None, new_on_card: false,
            cards_here: HashMap::new(), probe_found: None,
            load_tx, load_rx, loading: None, load_gen: 0, pending_restore: None, reopen_after_insert: false, pending_status: None, wrapped: HashMap::new(),
            stats: HashMap::new(), year: chrono::Local::now().year(), past_years: vec![],
            scrub: None, recent: vec![], past_plays: HashMap::new(), labels: HashMap::new(), filter: String::new(), heard: 0.0, counted: false, last_pos: 0.0, unsaved: 0.0,
            video: None, video_place: video::Place::Inline, video_full: false, vis_place: video::Place::Inline, vis_full: false, mini: false, dropped: Default::default(), drop_pending: None, media: None, events: None, reported: None,
            ready_at: Some(Instant::now()), positions: HashMap::new(),
            // a remembered card starts as "missing", so it loads as soon as it's found
            missing: !card.as_os_str().is_empty(),
            _stream: stream, handle, sink: None, root: card, songs: vec![], covers: HashMap::new(),
            art_picks: HashMap::new(), icons: HashMap::new(), playlist_icons: HashMap::new(), rename_text: String::new(), rename_for: String::new(), spotify_links: HashMap::new(), linked: None, spotify_text: String::new(), spotify_rx, spotify_tx, client_id, token, login_open: false, link_for: None, show_missing: false, liked: HashSet::new(), view: View::All, suggestions: vec![], suggest_sig: (0, 0, 0, 0, 0), suggest_nonce: 0, colours: load_colours(), look: load_look(), show_colours: false, settings_tab: 0, ffmpeg_at: None, video_pick: None, prefs: load_prefs(), tap: visualizer::tap(), visual: visualizer::Visualizer::new(load_prefs().visualizer), owns: own::all(), own_at: own::find(&load_prefs().own_visualizer), own_edit: false, own_dirty: false, own_delete: false, own_note: String::new(), own_pics: HashMap::new(), own_ground: None, show_about: false, thumbs: HashMap::new(), search: String::new(), length: 0.0, seek_len: 0.0, last_seek: None, resume: None, playlists: BTreeMap::new(), playlist_order: vec![], side_sel: None, side_rename: None, side_text: String::new(), new_name: String::new(), moves: HashMap::new(), move_text: String::new(), genres: HashMap::new(), genre_text: String::new(), album_artist: String::new(),
            theme: load_theme(), queue: vec![],
            now: None, shuffle: false, repeat: false, cues: HashMap::new(), loops: HashMap::new(), dj_a: None, dj_b: None, dj_on: false, dj_time: String::new(), dj_a_text: String::new(), dj_b_text: String::new(), dj_len: (String::new(), 0.0), dj_key: String::new(), volume: load_prefs().volume, speed: 1.0, scan: None, scanned: false, media_hold: None, glow: None, controls_w: 0.0, right_w: 0.0, videos: HashMap::new(), clips: vec![], fixes: HashMap::new(), edit: None, removing: None, untagged: None, video_tx, video_rx,
            status: "Insert your card, then open it.".into(),
        }
    }

    fn take_drops(&mut self, ctx: &egui::Context) {
        let done: Vec<String> = std::mem::take(&mut *self.dropped.lock().unwrap_or_else(|e| e.into_inner()));
        if let Some(last) = done.last() {
            if self.refresh() { self.pending_status = Some(last.clone()); }
            self.status = last.clone();
        }
        let hovering = ctx.input(|i| !i.raw.hovered_files.is_empty());
        if hovering {
            let screen = ctx.screen_rect();
            let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("drop_zone")));
            painter.rect_filled(screen, 0.0, egui::Color32::from_black_alpha(170));
            let zone = screen.shrink(24.0);
            painter.rect_stroke(zone, 18.0, egui::Stroke::new(2.0_f32, ctx.style().visuals.selection.bg_fill));
            ui::paint(&painter, egui::Rect::from_center_size(zone.center() - egui::vec2(0.0, 34.0), egui::vec2(40.0, 40.0)), Icon::Upload, egui::Color32::WHITE);
            let words = if self.view == View::Visualizer && self.own_edit { "Drop a picture: a logo with a clear background goes in the middle, any other goes behind" }
                else if self.view == View::Visualizer { "Drop a shader (.frag, .glsl) to add your own visualizer, or songs to add them to this card" }
                else if self.songs.is_empty() { "Drop a music folder to open it" } else { "Drop songs to add them to this card, or a video to give a song its music video" };
            painter.text(zone.center() + egui::vec2(0.0, 16.0), egui::Align2::CENTER_CENTER, words, ui::strong(17.0), egui::Color32::WHITE);
        }
        let paths: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
        if paths.is_empty() { return; }
        let ext = |p: &PathBuf| p.extension().and_then(|e| e.to_str()).map(str::to_lowercase).unwrap_or_default();
        if let Some(dir) = paths.iter().find(|p| p.is_dir()) {
            self.open(dir.clone());
            return;
        }
        let visuals: Vec<PathBuf> = paths.iter().filter(|p| own::accepts(p)).cloned().collect();
        if !visuals.is_empty() {
            self.own_add_files(&visuals);
            self.view = View::Visualizer;
            return;
        }
        if self.view == View::Visualizer && self.own_drop(&paths) { return; }
        let songs: Vec<PathBuf> = paths.iter().filter(|p| AUDIO.contains(&ext(p).as_str())).cloned().collect();
        if let Some(clip) = paths.iter().find(|p| VIDEO.contains(&ext(p).as_str())) {
            if !self.songs.is_empty() {
                let stem = clip.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                let guess = stem.rsplit(" - ").next().unwrap_or(&stem).split(['(', '[']).next().unwrap_or("").trim().to_string();
                self.video_pick = Some((clip.clone(), guess));
            }
        }
        if songs.is_empty() {
            if self.songs.is_empty() || paths.iter().all(|p| !VIDEO.contains(&ext(p).as_str())) { self.status = "Drop music files (MP3, M4A, WAV, FLAC, OGG), a music folder, or a video.".into(); }
            return;
        }
        if self.songs.is_empty() && self.loading.is_none() {
            if let Some(parent) = songs[0].parent() { self.open(parent.to_path_buf()); }
            return;
        }
        let into = match &self.view { View::Folder(f) => f.clone(), _ => String::new() };
        self.drop_pending = Some((songs, into));
    }

    fn drop_window(&mut self, ctx: &egui::Context) {
        let Some((songs, mut into)) = self.drop_pending.clone() else { return };
        let mut open = true;
        let (mut copy, mut visit) = (false, false);
        let card = self.root.file_name().map(|n| nfc(&n.to_string_lossy())).unwrap_or_else(|| "the card".into());
        let folders: BTreeSet<String> = self.songs.iter().map(|s| s.folder.clone()).collect();
        let count = songs.len();
        ui::dialog(ctx, &format!("Add {count} song{}", if count == 1 { "" } else { "s" }), &mut open, 400.0, |ui| {
            for s in songs.iter().take(4) { ui.label(egui::RichText::new(s.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()).color(ui.visuals().weak_text_color())); }
            if count > 4 { ui.label(egui::RichText::new(format!("and {} more", count - 4)).color(ui.visuals().weak_text_color())); }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label("Copy into");
                let shown = |f: &str| if f.is_empty() { card.clone() } else { format!("{card} / {f}") };
                egui::ComboBox::from_id_source("drop_into").width(230.0).selected_text(shown(&into)).show_ui(ui, |ui| {
                    for f in &folders { ui.selectable_value(&mut into, f.clone(), shown(f)); }
                });
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui::pill(ui, Some(Icon::Plus), "Copy to the card", true).on_hover_text("The songs are copied, so they travel with the card. The originals stay where they are").clicked() { copy = true; }
                if ui::pill(ui, Some(Icon::Folder), "Open their folder instead", false).on_hover_text("Opens the folder the songs are in, without copying anything").clicked() { visit = true; }
            });
        });
        if visit {
            self.drop_pending = None;
            if let Some(parent) = songs[0].parent() { self.open(parent.to_path_buf()); }
            return;
        }
        if !open { self.drop_pending = None; return; }
        if !copy { if let Some(p) = &mut self.drop_pending { p.1 = into; } return; }
        self.drop_pending = None;
        let root = self.songs.iter().find(|s| s.folder == into).and_then(|s| s.path.parent().map(Path::to_path_buf)).unwrap_or_else(|| self.root.clone());
        let done = self.dropped.clone();
        let count = songs.len();
        self.status = format!("Adding {count} song{} to the card...", if count == 1 { "" } else { "s" });
        std::thread::spawn(move || {
            let mut added = 0;
            for src in songs {
                let Some(name) = src.file_name() else { continue };
                let mut dest = root.join(name);
                let mut n = 2;
                while dest.exists() {
                    let stem = src.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                    dest = root.join(format!("{stem} {n}.{}", src.extension().and_then(|e| e.to_str()).unwrap_or("mp3")));
                    n += 1;
                }
                if fs::copy(&src, &dest).is_ok() { added += 1; }
            }
            let words = if added == count { format!("Added {added} song{} to the card", if added == 1 { "" } else { "s" }) } else { format!("Added {added} of {count} songs. Is the card full or locked?") };
            done.lock().unwrap_or_else(|e| e.into_inner()).push(words);
        });
    }

    // every card remembered, in the order they were listed, the open one first
    fn cards(&self) -> Vec<PathBuf> {
        let mut cards = self.card_list.clone();
        if !self.root.as_os_str().is_empty() && !cards.contains(&self.root) { cards.insert(0, self.root.clone()); }
        cards
    }

    fn set_cards(&mut self, cards: &[PathBuf]) {
        self.card_list = cards.to_vec();
        save_cards(&self.card_list);
    }

    fn pick_card(&mut self) {
        if let Some(dir) = rfd::FileDialog::new().pick_folder() { self.open(dir); }
    }

    // the picker for the + under the card list: a new card or music folder, kept in the list
    fn add_card(&mut self) {
        let Some(dir) = rfd::FileDialog::new().pick_folder() else { return };
        self.open(dir);
        let message = format!("{} added to your cards", self.root.file_name().map(|n| nfc(&n.to_string_lossy())).unwrap_or_else(|| "Folder".into()));
        self.pending_status = Some(message.clone());
        self.status = message;
    }

    fn forget_card(&mut self, root: &Path) {
        let was_open = root == self.root;
        let mut cards = self.card_list.clone();
        cards.retain(|p| p != root);
        if was_open {
            if let Some(next) = cards.first().cloned() {
                self.set_cards(&cards);
                self.open(next);
            } else {
                self.set_cards(&[]);
                self.root = PathBuf::new();
                self.songs.clear();
                self.playlists.clear();
                self.playlist_order.clear();
                self.liked.clear();
                self.positions.clear();
                self.recent.clear();
                self.labels.clear();
                self.genres.clear();
                self.moves.clear();
                self.art_picks.clear();
                self.videos.clear();
                self.stats.clear();
                self.wrapped.clear();
                self.past_plays.clear();
                self.cues.clear();
                self.loops.clear();
                self.now = None;
                self.queue.clear();
                self.sink = None;
                self.video = None;
                self.length = 0.0;
                self.seek_len = 0.0;
                self.heard = 0.0;
                self.counted = false;
                self.last_pos = 0.0;
                self.reported = None;
                self.resume = None;
                self.dj_clear();
                self.clips.clear();
                self.covers.clear();
                self.icons.clear();
                self.playlist_icons.clear();
                self.spotify_links.clear();
                self.linked = None;
                self.fixes.clear();
                self.removing = None;
                self.edit = None;
                self.untagged = None;
                self.view = View::All;
                self.missing = false;
                self.loading = None;
                self.load_gen = self.load_gen.wrapping_add(1);
                self.pending_restore = None;
                self.pending_status = None;
                self.status = "No cards listed. Add one to begin.".into();
            }
        } else {
            self.set_cards(&cards);
            self.status = "Removed from your cards".into();
        }
    }

    // notices when the card is pulled out or plugged back in, from what the probe thread last saw
    fn check_card(&mut self) {
        if self.root.as_os_str().is_empty() { return; }
        let Some(found) = self.probe_found.clone() else { return; };
        match found {
            Some(root) if self.missing => {
                if self.loading.is_some() { return; }
                // give the card a few seconds to finish mounting before reading it
                let ready = *self.ready_at.get_or_insert_with(|| Instant::now() + Duration::from_secs(3));
                if Instant::now() >= ready {
                    self.reopen_after_insert = true;
                    self.open(root);
                }
            }
            None => {
                self.ready_at = None;
                if !self.missing {
                    self.missing = true;
                    self.video = None;
                    self.sink = None;
                    self.pending_restore = None;
                    self.loading = None;
                    self.load_gen = self.load_gen.wrapping_add(1);
                    self.now = None;
                    self.queue.clear();
                    self.length = 0.0;
                    self.seek_len = 0.0;
                    self.heard = 0.0;
                    self.counted = false;
                    self.last_pos = 0.0;
                    self.reported = None;
                    self.resume = None;
                    self.songs.clear();
                    self.clips.clear();
                    self.untagged = None;
                    self.playlists.clear();
                    self.playlist_order.clear();
                    self.covers.clear();
                    self.liked.clear();
                    self.stats.clear();
                    self.wrapped.clear();
                    self.past_plays.clear();
                    self.positions.clear();
                    self.recent.clear();
                    self.labels.clear();
                    self.genres.clear();
                    self.moves.clear();
                    self.art_picks.clear();
                    self.videos.clear();
                    self.cues.clear();
                    self.loops.clear();
                    self.icons.clear();
                    self.playlist_icons.clear();
                    self.spotify_links.clear();
                    self.linked = None;
                    self.fixes.clear();
                    self.removing = None;
                    self.edit = None;
                    self.dj_clear();
                    self.view = View::All;
                    self.status = "Card removed.".into();
                }
            }
            _ => {}
        }
    }

    // checks the card every few seconds (off the main thread): whether it is there, whether songs
    // were added or removed, and which of the listed cards are connected
    fn watch_card(&mut self) {
        let results: Vec<Probe> = self.watch_rx.try_iter().collect();
        for probe in results {
            self.watch_busy = false;
            self.cards_here = probe.cards.into_iter().collect();
            if probe.generation != self.watch_gen || probe.root != self.root { continue; }
            self.probe_found = Some(probe.found.clone());
            if self.missing || self.loading.is_some() { continue; }
            let Some(sig) = probe.sig else { continue; };
            match self.card_sig {
                None => self.card_sig = Some(sig),
                Some(base) if base == sig => { self.new_on_card = false; self.pending_sig = None; }
                // only flag it once the change has stopped moving, so a song still being copied doesn't count
                Some(_) => {
                    if self.pending_sig == Some(sig) { self.new_on_card = true; } else { self.pending_sig = Some(sig); }
                }
            }
        }
        if self.root.as_os_str().is_empty() || self.watch_busy || self.loading.is_some() { return; }
        let wait = if self.missing { Duration::from_secs(1) } else { Duration::from_secs(3) };
        if self.watch_last.elapsed() < wait { return; }
        self.watch_busy = true;
        self.watch_last = Instant::now();
        let (generation, root, cards) = (self.watch_gen, self.root.clone(), self.cards());
        let tx = self.watch_tx.clone();
        std::thread::spawn(move || {
            // macOS can bring a card back as "NAME 1", so look for that too
            let found = if fs::read_dir(&root).is_ok() { Some(root.clone()) }
                else if root.parent() == Some(Path::new("/Volumes")) {
                    let full = root.to_string_lossy().into_owned();
                    let base = full.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end();
                    [base.to_string(), format!("{base} 1"), format!("{base} 2")]
                        .into_iter().map(PathBuf::from).find(|p| fs::read_dir(p).is_ok())
                } else { None };
            let sig = found.as_ref().filter(|p| *p == &root).map(|p| card_signature(p));
            let cards = cards.into_iter().map(|p| {
                let here = if p == root { found.is_some() } else { fs::read_dir(&p).is_ok() };
                (p, here)
            }).collect();
            let _ = tx.send(Probe { generation, root, found, sig, cards });
        });
    }

    // reloads the card but keeps the current song playing and the page you're on; the card is read
    // on its own thread, and the playing song, queue and page are put back when the new songs arrive
    fn refresh(&mut self) -> bool {
        if self.missing || self.root.as_os_str().is_empty() || self.loading.is_some() { return false; }
        let sink = self.sink.take();
        self.pending_restore = Some(Restore {
            before: self.songs.len(),
            sink,
            view: self.view.clone(),
            playing: self.now.map(|i| self.songs[i].key.clone()),
            queue: self.queue.iter().map(|&i| self.songs[i].key.clone()).collect(),
            heard: (self.length, self.seek_len, self.heard, self.counted, self.last_pos),
            marks: (self.dj_key.clone(), self.dj_a, self.dj_b, self.dj_on, self.dj_a_text.clone(), self.dj_b_text.clone()),
        });
        self.open(self.root.clone());
        true
    }

    // takes the card the loader thread has just read and puts it in front of the app
    fn finish_load(&mut self) {
        let done: Vec<(u32, PathBuf, CardData)> = self.load_rx.try_iter().collect();
        for (generation, root, data) in done {
            if generation != self.load_gen { continue; }
            self.loading = None;
            self.apply_card(root, data);
            self.watch_last = Instant::now().checked_sub(Duration::from_secs(10)).unwrap_or_else(Instant::now);
        }
    }

    fn apply_card(&mut self, root: PathBuf, data: CardData) {
        self.root = root;
        self.songs = data.songs;
        self.liked = data.liked;
        self.positions = data.positions;
        self.year = data.year;
        self.stats = data.stats;
        self.wrapped = data.wrapped;
        self.past_years = data.past_years;
        self.past_plays = data.past_plays;
        self.recent = data.recent;
        self.moves = data.moves;
        self.art_picks = data.art_picks;
        self.playlist_icons = data.playlist_icons;
        self.spotify_links = data.spotify_links;
        self.linked = None;
        self.icons.clear();
        self.genres = data.genres;
        self.labels = data.labels;
        self.playlists = data.playlists;
        self.playlist_order = data.playlist_order;
        self.videos = data.videos;
        self.clips = data.clips;
        self.cues = data.cues;
        self.loops = data.loops;
        self.untagged = data.untagged;
        self.status = format!("{} songs found", self.songs.len());
        if let Some((key, at, speed, total)) = data.last {
            self.speed = speed;
            if total >= 0.0 {
                if let Some(i) = self.songs.iter().position(|s| s.key == key) {
                    self.now = Some(i);
                    self.length = total;
                    self.seek_len = total;
                    self.resume = resume_at(at, total);
                    self.status = self.songs[i].name.clone();
                }
            }
        }
        // in January, open straight to last year's Wrapped
        self.view = if data.january && self.past_years.contains(&(self.year - 1)) {
            View::Wrapped(self.year - 1)
        } else if matches!(self.view, View::Videos | View::Missing) && !self.songs.is_empty() {
            // a page about this card's videos or tags needs the card, so it stays put
            self.view.clone()
        } else {
            View::All
        };
        if let Some(i) = self.now {
            self.queue = self.visible();
            if !self.queue.contains(&i) { self.queue = (0..self.songs.len()).collect(); }
        }
        if self.songs.is_empty() && self.reopen_after_insert {
            self.missing = true;
            self.ready_at = None;
        }
        self.reopen_after_insert = false;
        if let Some(r) = self.pending_restore.take() {
            let index: HashMap<String, usize> = self.songs.iter().enumerate().map(|(i, s)| (s.key.clone(), i)).collect();
            self.now = r.playing.and_then(|k| index.get(&k).copied());
            if !r.queue.is_empty() { self.queue = r.queue.iter().filter_map(|k| index.get(k).copied()).collect(); }
            // if the playing song was deleted from the card, it stops
            self.sink = if self.now.is_some() { r.sink } else { None };
            if self.sink.is_some() {
                (self.length, self.seek_len, self.heard, self.counted, self.last_pos) = r.heard;
            }
            if self.now.is_some() {
                (self.dj_key, self.dj_a, self.dj_b, self.dj_on, self.dj_a_text, self.dj_b_text) = r.marks;
            } else {
                self.resume = None;
            }
            if self.sink.is_some() { self.resume = None; }
            self.view = r.view;
            if self.sink.is_none() { self.dj_on = false; }
            let after = self.songs.len();
            self.status = match after.cmp(&r.before) {
                std::cmp::Ordering::Greater => format!("Refreshed: {} new song{}", after - r.before, if after - r.before == 1 { "" } else { "s" }),
                std::cmp::Ordering::Less => format!("Refreshed: {} song{} removed", r.before - after, if r.before - after == 1 { "" } else { "s" }),
                std::cmp::Ordering::Equal => format!("Refreshed: {after} songs"),
            };
        }
        if let Some(status) = self.pending_status.take() { self.status = status; }
        self.reported = None;
        self.glow = None;
    }

    // your own song order, saved on the card as "position<tab>file"
    fn move_song(&mut self, from: usize, to: usize) {
        let mut list = self.visible();
        if from == to || from >= list.len() || to >= list.len() { return; }
        let song = list.remove(from);
        list.insert(to, song);
        // playlists keep their own order in playlists.txt
        if let View::Playlist(name) = self.view.clone() {
            let mut keys: Vec<String> = list.iter().map(|&i| self.songs[i].key.clone()).collect();
            if let Some(old) = self.playlists.get(&name) {
                // hold on to entries whose files aren't on the card right now
                let missing: Vec<String> = old.iter().filter(|k| !keys.contains(k)).cloned().collect();
                keys.extend(missing);
            }
            self.playlists.insert(name, keys);
            if self.queue.len() == list.len() && self.queue.iter().all(|i| list.contains(i)) {
                self.queue = list;
            }
            self.save_playlists();
            return;
        }
        for (n, &i) in list.iter().enumerate() {
            self.positions.insert(self.songs[i].key.clone(), n as u32 + 1);
        }
        // keep what's playing in step with the new order
        if self.queue.len() == list.len() && self.queue.iter().all(|i| list.contains(i)) {
            self.queue = list;
        }
        let text: String = self.positions.iter().map(|(key, n)| format!("{n}\t{key}\n")).collect();
        if card_write(&self.root, "order.txt", text).is_err() {
            self.status = "Couldn't save the order. Is the card locked?".into();
        }
    }

    fn rank(&self, i: usize) -> (u32, (u32, u32)) {
        let s = &self.songs[i];
        (self.positions.get(&s.key).copied().unwrap_or(u32::MAX), s.order)
    }

    // starts reading a card. The scan (files, tags, cover hashes and cardify.txt) runs on its own
    // thread and finish_load puts the result in; the window keeps drawing while it runs
    fn open(&mut self, root: PathBuf) {
        self.missing = false;
        // start watching afresh; probes still in flight from before this load are ignored
        self.watch_gen = self.watch_gen.wrapping_add(1);
        self.card_sig = None;
        self.pending_sig = None;
        self.new_on_card = false;
        self.probe_found = None;
        self.ready_at = None;
        let mut cards = self.card_list.clone();
        cards.retain(|p| p != &root);
        cards.insert(0, root.clone());
        self.card_list = cards;
        save_cards(&self.card_list);
        // a video belongs to the card it was started from; reloading the same card leaves it playing
        if root != self.root { self.video = None; self.pending_restore = None; }
        self.root = root.clone();
        self.sink = None;
        self.covers.clear();
        self.now = None;
        self.queue.clear();
        self.length = 0.0;
        self.seek_len = 0.0;
        self.heard = 0.0;
        self.counted = false;
        self.last_pos = 0.0;
        self.reported = None;
        self.resume = None;
        self.dj_clear();
        self.fixes.clear();
        self.removing = None;
        self.edit = None;
        // nothing of the card in front stays on screen while the next one is read, so a key pressed
        // or a save made in that moment cannot reach the card being opened with the old one's songs
        self.songs.clear();
        self.liked.clear();
        self.positions.clear();
        self.stats.clear();
        self.wrapped.clear();
        self.past_plays.clear();
        self.past_years.clear();
        self.recent.clear();
        self.moves.clear();
        self.art_picks.clear();
        self.icons.clear();
        self.genres.clear();
        self.labels.clear();
        self.playlists.clear();
        self.playlist_order.clear();
        self.videos.clear();
        self.clips.clear();
        self.cues.clear();
        self.loops.clear();
        self.playlist_icons.clear();
        self.spotify_links.clear();
        self.linked = None;
        self.untagged = None;
        self.pending_status = None;
        self.loading = Some(root.clone());
        self.load_gen = self.load_gen.wrapping_add(1);
        let (generation, tx) = (self.load_gen, self.load_tx.clone());
        std::thread::spawn(move || {
            let data = load_card(&root);
            let _ = tx.send((generation, root, data));
        });
        self.watch_last = Instant::now().checked_sub(Duration::from_secs(10)).unwrap_or_else(Instant::now);
    }

    fn play(&mut self, i: usize) -> bool {
        let key = self.songs[i].key.clone();
        self.dj_bind(&key);
        self.resume = None;
        self.sink = None;
        self.now = Some(i);
        self.video = None;
        self.heard = 0.0;
        // newest first, keeping the last 50
        let key = self.songs[i].key.clone();
        self.recent.retain(|k| k != &key);
        self.recent.insert(0, key);
        self.recent.truncate(50);
        let _ = card_write(&self.root, "recent.txt", self.recent.join("\n"));
        self.counted = false;
        self.last_pos = 0.0;
        self.length = lofty::read_from_path(&self.songs[i].path)
            .map_or(0.0, |f| f.properties().duration().as_secs_f32());
        let source = fs::File::open(&self.songs[i].path).ok()
            .and_then(|f| Decoder::new(BufReader::new(f)).ok());
        // the tag reader and the player can disagree about how long a song is (some MP3s especially);
        // jumping by percent trusts the shorter one so it never lands past the real end
        let heard_length = source.as_ref().and_then(|s| s.total_duration()).map_or(0.0, |d| d.as_secs_f32());
        self.seek_len = match (self.length > 0.0, heard_length > 0.0) {
            (true, true) => self.length.min(heard_length),
            (false, true) => heard_length,
            _ => self.length,
        };
        if self.length <= 0.0 { self.length = heard_length; }
        self.last_seek = None;
        if self.handle.is_none() { self.reopen_sound(); }
        let Some(handle) = self.handle.as_ref() else {
            self.status = "No sound output was found. Connect speakers or headphones, then press play again.".into();
            return false;
        };
        match (source, Sink::try_new(handle)) {
            (Some(source), Ok(sink)) => {
                sink.set_volume(self.volume);
                sink.set_speed(self.speed);
                sink.append(visualizer::tapped(source, self.tap.clone()));
                self.sink = Some(sink);
                self.status = self.songs[i].name.clone();
                self.save_last();
                true
            }
            _ => {
                self.status = format!("Couldn't play {}", self.songs[i].name);
                false
            }
        }
    }

    // remembers the song in the player bar, where it is and the speed, so the next launch shows it there
    fn save_last(&mut self) {
        if self.missing || self.root.as_os_str().is_empty() { return; }
        let (key, at) = match self.now.and_then(|i| self.songs.get(i)) {
            Some(song) => {
                let at = if self.sink.as_ref().is_some_and(|s| !s.empty()) {
                    let heard = self.heard();
                    if self.length > 0.0 { heard.min(self.length) } else { heard }
                } else { self.resume.unwrap_or(0.0) };
                (song.key.clone(), at)
            }
            None => (String::new(), 0.0),
        };
        let _ = card_write(&self.root, "last.txt", last_text(&key, at, self.speed));
    }

    fn reopen_sound(&mut self) {
        if let Ok((stream, handle)) = OutputStream::try_default() {
            self._stream = Some(stream);
            self.handle = Some(handle);
        }
    }

    fn step(&mut self, forward: bool) {
        let len = self.queue.len();
        if len == 0 { return; }
        let mut pos = self.queue.iter().position(|&i| Some(i) == self.now).unwrap_or(0);
        // try each song at most once, so unreadable files are skipped
        for _ in 0..len {
            pos = if self.shuffle && len > 1 {
                let n = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.subsec_nanos());
                (pos + 1 + (n / 1000) as usize % (len - 1)) % len
            } else if forward {
                (pos + 1) % len
            } else {
                (pos + len - 1) % len
            };
            if self.play(self.queue[pos]) { break; }
        }
    }

    fn toggle_like(&mut self, i: usize) {
        let key = self.songs[i].key.clone();
        if !self.liked.remove(&key) { self.liked.insert(key); }
        let text = self.liked.iter().cloned().collect::<Vec<_>>().join("\n");
        if card_write(&self.root, "liked.txt", text).is_err() {
            self.status = "Couldn't save likes. Is the card locked?".into();
        }
    }

    // the picture a song shows, loaded the first time it is needed and then remembered.
    // The cache is keyed by the picture itself, so songs with the same art share one texture
    fn texture(&mut self, ctx: &egui::Context, art: u64) -> Option<egui::TextureHandle> {
        if !self.covers.contains_key(&art) {
            let bytes = self.art_song(art).and_then(|i| cover_bytes(&self.songs[i].path));
            let tex = bytes.and_then(decode_cover).map(|a| ctx.load_texture(format!("art{art}"), a, Default::default()));
            self.covers.insert(art, tex);
        }
        self.covers[&art].clone()
    }

    // the song whose own file carries a picture: a song that borrows it shows another file's bytes
    fn art_song(&self, art: u64) -> Option<usize> {
        self.songs.iter().position(|s| s.art == art && !self.art_picks.contains_key(&s.key))
            .or_else(|| self.songs.iter().position(|s| s.art == art))
    }

    // the picture an album's tiles show: the first of its songs in album order
    fn album_art(&self, id: &AlbumId) -> u64 {
        (0..self.songs.len())
            .filter(|&i| &self.songs[i].album == id)
            .min_by_key(|&i| self.rank(i))
            .map_or(0, |i| self.songs[i].art)
    }

    // the different pictures an album's songs show, commonest first, as (picture, how many songs)
    fn album_arts(&self, id: &AlbumId) -> Vec<(u64, usize)> {
        let mut counts: Vec<(u64, usize)> = Vec::new();
        for song in self.songs.iter().filter(|s| &s.album == id) {
            match counts.iter_mut().find(|(art, _)| *art == song.art) {
                Some((_, n)) => *n += 1,
                None => counts.push((song.art, 1)),
            }
        }
        counts.sort_by_key(|&(_, n)| std::cmp::Reverse(n));
        counts
    }

    fn apply_art_picks(&mut self) {
        apply_art_picks_in(&mut self.songs, &self.art_picks);
    }

    fn save_art_picks(&mut self) {
        let text: String = self.art_picks.iter().map(|(key, source)| format!("{key}\t{source}\n")).collect();
        if card_write(&self.root, "covers.txt", text).is_err() {
            self.status = "Couldn't save the cover. Is the card locked?".into();
        }
    }

    // shows the picture the source song's file carries; None goes back to the song's own
    fn set_art(&mut self, i: usize, source: Option<String>) {
        let key = self.songs[i].key.clone();
        let own = art_of(&self.songs[i].path);
        match source {
            Some(file) => {
                let art = self.songs.iter().find(|s| s.key == file).map_or(own, |s| s.art);
                self.art_picks.insert(key, file);
                self.songs[i].art = art;
            }
            None => {
                self.art_picks.remove(&key);
                self.songs[i].art = own;
            }
        }
        self.save_art_picks();
        self.status = "Cover changed".into();
    }

    // a picture from anywhere on this Mac, decoded and laid over the one inside the song's file
    fn set_art_file(&mut self, i: usize) {
        let Some(src) = rfd::FileDialog::new().add_filter("Image", &["jpg", "jpeg", "png"]).pick_file() else { return };
        let Some(bytes) = fs::read(&src).ok() else {
            self.status = "Couldn't read that picture.".into();
            return;
        };
        if decode_cover(bytes.clone()).is_none() {
            self.status = "That file isn't a picture the player can read.".into();
            return;
        }
        if let Some(art) = write_art(&self.songs[i].path, &bytes) {
            self.art_picks.remove(&self.songs[i].key);
            self.songs[i].art = art;
            self.save_art_picks();
            self.apply_art_picks();
            self.covers.remove(&art);
            self.status = "Cover saved into the song's file".into();
        } else {
            self.status = "Couldn't write the cover. Is the card locked?".into();
        }
    }

    // saves the picture a song shows (its own, or one picked from another song) as a file on this Mac
    fn save_cover(&mut self, art: u64, name: &str) {
        let Some(bytes) = self.art_song(art).and_then(|i| cover_bytes(&self.songs[i].path)) else {
            self.status = "There is no cover here to save.".into();
            return;
        };
        let file = cover_file(&bytes, name);
        let ext = file.rsplit('.').next().unwrap_or("jpg");
        let filter: &[&str] = match ext { "jpg" => &["jpg", "jpeg"], other => &[other] };
        let Some(path) = rfd::FileDialog::new().add_filter("Picture", filter).set_file_name(&file).save_file() else { return };
        match fs::write(&path, &bytes) {
            Ok(()) => self.status = format!("Cover saved to {}", path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| file.clone())),
            Err(e) => self.status = format!("Couldn't save the cover: {e}"),
        }
    }

    // one line per song: playlist name, a tab, then the file
    fn save_playlists(&mut self) {
        let mut text = String::new();
        for (name, keys) in &self.playlists {
            if keys.is_empty() { text += &format!("{name}\t\n"); }
            for key in keys { text += &format!("{name}\t{key}\n"); }
        }
        if card_write(&self.root, "playlists.txt", text).is_err() {
            self.status = "Couldn't save playlists. Is the card locked?".into();
        }
    }

    // the playlists in the order you put them: the saved order first, then any it doesn't name yet
    fn playlist_names(&self) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        for name in &self.playlist_order {
            if self.playlists.contains_key(name) && !names.contains(name) { names.push(name.clone()); }
        }
        for name in self.playlists.keys() {
            if !names.contains(name) { names.push(name.clone()); }
        }
        names
    }

    // saves the list's order on the card, one playlist name per line
    fn save_playlist_order(&mut self) {
        self.playlist_order = self.playlist_names();
        if card_write(&self.root, "playlist-order.txt", self.playlist_order.join("\n")).is_err() {
            self.status = "Couldn't save the playlist order. Is the card locked?".into();
        }
    }

    // moves a playlist to a new place in the list on the left
    fn move_playlist(&mut self, from: usize, to: usize) {
        let names = self.playlist_names();
        if from == to || from >= names.len() || to >= names.len() { return; }
        self.playlist_order = moved_name(&names, from, to);
        self.save_playlist_order();
        self.status = format!("Moved “{}” to {} of {}", self.playlist_order[to], to + 1, self.playlist_order.len());
    }

    // removes a playlist, with its icon and its Spotify link
    fn delete_playlist(&mut self, name: &str) {
        self.playlists.remove(name);
        self.playlist_order.retain(|n| n != name);
        if let Some(file) = self.playlist_icons.remove(name) { self.drop_icon_file(&file); }
        self.spotify_links.remove(name);
        if self.linked.as_ref().is_some_and(|l| l.playlist == name) { self.linked = None; }
        if self.side_sel.as_deref() == Some(name) { self.side_sel = None; }
        if self.side_rename.as_deref() == Some(name) { self.side_rename = None; }
        if self.link_for.as_deref() == Some(name) { self.link_for = None; }
        if self.rename_for == name { self.rename_for.clear(); }
        self.save_playlists();
        self.save_spotify();
        if self.view == View::Playlist(name.to_string()) { self.view = View::All; }
    }

    // gives a playlist a new name, keeping its songs, its icon and its Spotify link
    fn rename_playlist(&mut self, old: &str, new: &str) {
        // names are kept in tab-separated files, so no tabs or line breaks
        let new = new.replace(['\t', '\n', '\r'], " ").trim().to_string();
        if new.is_empty() || new == old { return; }
        if self.playlists.contains_key(&new) {
            self.status = format!("There is already a playlist called {new}.");
            return;
        }
        // the playlist keeps its place in the list on the left
        let mut order = self.playlist_names();
        let Some(songs) = self.playlists.remove(old) else { return };
        self.playlists.insert(new.clone(), songs);
        if let Some(at) = order.iter().position(|n| n == old) { order[at] = new.clone(); }
        self.playlist_order = order;
        if let Some(link) = self.spotify_links.remove(old) { self.spotify_links.insert(new.clone(), link); }
        if let Some(icon) = self.playlist_icons.remove(old) { self.playlist_icons.insert(new.clone(), icon); }
        if let Some(linked) = &mut self.linked {
            if linked.playlist == old { linked.playlist = new.clone(); }
        }
        if self.view == View::Playlist(old.to_string()) { self.view = View::Playlist(new.clone()); }
        if self.side_sel.as_deref() == Some(old) { self.side_sel = Some(new.clone()); }
        if self.link_for.as_deref() == Some(old) { self.link_for = Some(new.clone()); }
        self.rename_for = new.clone();
        self.rename_text = new.clone();
        self.save_playlists();
        self.save_playlist_order();
        self.save_spotify();
        self.status = format!("Renamed to {new}");
    }

    // a playlist's icon and the Spotify playlist it was linked to, both kept on the card:
    // "playlist name <tab> image file <tab> spotify link"
    fn save_spotify(&mut self) {
        let mut text = String::new();
        for name in self.playlists.keys() {
            let icon = self.playlist_icons.get(name).cloned().unwrap_or_default();
            let link = self.spotify_links.get(name).cloned().unwrap_or_default();
            if !icon.is_empty() || !link.is_empty() { text += &format!("{name}\t{icon}\t{link}\n"); }
        }
        if card_write(&self.root, "playlist-icons.txt", text).is_err() {
            self.status = "Couldn't save the playlist's icon. Is the card locked?".into();
        }
    }

    // where a playlist's own icon is kept on the card
    fn icon_dir(&self) -> PathBuf { self.root.join("playlist covers") }

    // the icon a playlist shows: its own picture, or none, in which case a tile is drawn
    fn playlist_icon(&mut self, ctx: &egui::Context, name: &str) -> Option<egui::TextureHandle> {
        let file = self.playlist_icons.get(name)?.clone();
        if let Some(known) = self.icons.get(&file) { return known.clone(); }
        let texture = fs::read(self.icon_dir().join(&file)).ok().and_then(decode_cover)
            .map(|image| ctx.load_texture(format!("icon {file}"), image, Default::default()));
        self.icons.insert(file, texture.clone());
        texture
    }

    // copies an image into the card and makes it the playlist's icon
    fn set_icon_from(&mut self, name: &str, bytes: &[u8], ext: &str) -> bool {
        if decode_cover(bytes.to_vec()).is_none() { return false; }
        let dir = self.icon_dir();
        let file = format!("{}.{ext}", icon_stem(name));
        if fs::create_dir_all(&dir).and_then(|_| fs::write(dir.join(&file), bytes)).is_err() { return false; }
        self.icons.remove(&file);
        let old = self.playlist_icons.insert(name.to_string(), file.clone());
        // the picture it replaces is no longer needed, unless another playlist uses that file
        if let Some(old) = old.filter(|o| *o != file) { self.drop_icon_file(&old); }
        self.save_spotify();
        true
    }

    // deletes an icon file from the card when no playlist uses it any more
    fn drop_icon_file(&mut self, file: &str) {
        // a name read from the card is only ever a plain file name
        if file.is_empty() || file.contains(['/', '\\']) || file == ".." { return; }
        if self.playlist_icons.values().any(|f| f == file) { return; }
        let _ = fs::remove_file(self.icon_dir().join(file));
        self.icons.remove(file);
    }

    // the icon of a linked playlist can be re-grabbed from Spotify, or taken off the card
    fn spotify_done(&mut self) {
        let done: Vec<SpotifyDone> = self.spotify_rx.try_iter().collect();
        for item in done {
            match item {
                SpotifyDone::Linked(old_name, root, result, token, icon) => {
                    // the token belongs to this Mac, not the card, so a fresh one is kept either way
                    if let Some((access, refresh)) = token {
                        self.token = Some(access);
                        if !refresh.is_empty() { save_token(&refresh); }
                    }
                    if root != self.root {
                        // the cover was saved onto the card it was asked for, which is no longer open
                        if let Some(file) = &icon { let _ = fs::remove_file(root.join("playlist covers").join(file)); }
                        continue;
                    }
                    match result {
                    Ok(list) => {
                        if !self.playlists.contains_key(&old_name) {
                            if let Some(file) = &icon { let _ = fs::remove_file(self.icon_dir().join(file)); }
                            continue;
                        }
                        let mut name = old_name.clone();
                        // Spotify's name ends up in a tab-separated file, so it can't carry tabs or line breaks
                        let spotify_name = list.name.replace(['\t', '\n', '\r'], " ").trim().to_string();
                        // a playlist that hasn't been named properly yet takes Spotify's name,
                        // unless another playlist already has it (that one would be overwritten)
                        if !spotify_name.is_empty() && !self.playlists.contains_key(&spotify_name)
                            && (name.starts_with("New playlist") || name == self.spotify_links.get(&name).cloned().unwrap_or_default()) {
                            let songs = self.playlists.remove(&name).unwrap_or_default();
                            let old_link = self.spotify_links.remove(&name);
                            let old_icon = self.playlist_icons.remove(&name);
                            self.playlists.insert(spotify_name.clone(), songs);
                            if let Some(link) = old_link { self.spotify_links.insert(spotify_name.clone(), link); }
                            if let Some(icon) = old_icon { self.playlist_icons.insert(spotify_name.clone(), icon); }
                            // the playlist keeps its place in the list on the left
                            if let Some(at) = self.playlist_order.iter().position(|n| n == &name) { self.playlist_order[at] = spotify_name.clone(); }
                            name = spotify_name.clone();
                            if self.view == View::Playlist(old_name.clone()) { self.view = View::Playlist(name.clone()); }
                            self.save_playlists();
                            self.save_playlist_order();
                        }
                        // Spotify's own cover becomes the playlist's icon, kept on the card.
                        // A picture you chose yourself is left alone; only a Spotify one is refreshed
                        let own_icon = self.playlist_icons.get(&name).is_some_and(|f| !f.contains(".spotify."));
                        if let Some(file) = icon {
                            if !name.is_empty() && !own_icon {
                                let previous = self.playlist_icons.insert(name.clone(), file.clone());
                                // a Spotify cover from an earlier link under another name leaves no spare
                                if let Some(old) = previous.filter(|old| *old != file && old.contains(".spotify.")) {
                                    self.icons.remove(&old);
                                    let _ = fs::remove_file(self.icon_dir().join(old));
                                }
                                self.icons.remove(&file);
                            } else {
                                let _ = fs::remove_file(self.icon_dir().join(&file));
                            }
                        }
                        let on_card = self.match_count(&list);
                        self.status = format!("Linked: {} track{} on Spotify, {on_card} on the card", list.total, if list.total == 1 { "" } else { "s" });
                        let linked = self.match_playlist(name.clone(), &list);
                        // the matched files become the playlist, in Spotify's own order
                        if !name.is_empty() {
                            let mut keys: Vec<String> = linked.have.iter().map(|&i| self.songs[i].key.clone()).collect();
                            // songs you added yourself stay, after the Spotify ones
                            let mut seen: HashSet<String> = keys.iter().cloned().collect();
                            for key in self.playlists.get(&name).cloned().unwrap_or_default() {
                                if seen.insert(key.clone()) { keys.push(key); }
                            }
                            self.playlists.insert(name.clone(), keys);
                            self.save_playlists();
                        }
                        self.linked = Some(linked);
                        self.save_spotify();
                    }
                    Err(e) => self.status = e,
                    }
                }
                SpotifyDone::SignedIn(Ok((access, refresh))) => {
                    self.token = Some(access);
                    if !refresh.is_empty() { save_token(&refresh); }
                    self.login_open = false;
                    self.status = "Signed in to Spotify".into();
                }
                SpotifyDone::SignedIn(Err(e)) => {
                    self.login_open = false;
                    self.status = e;
                }
            }
        }
    }

    // downloads a picture from Spotify onto the card under the playlist's name; returns the file
    fn match_count(&self, list: &spotify::Playlist) -> usize {
        self.match_playlist(String::new(), list).have.len()
    }

    // strict: a track counts only when the card has a file whose title matches the track's,
    // and whose artists are the same set. A (CLEAN) file never stands in for an explicit track
    fn match_playlist(&self, playlist: String, list: &spotify::Playlist) -> Linked {
        let mut have: Vec<usize> = Vec::new();
        let mut missing: Vec<spotify::Track> = Vec::new();
        let known = self.known_artists();
        let mut used: HashSet<usize> = HashSet::new();
        for track in &list.tracks {
            let found = (0..self.songs.len()).find(|&i| !used.contains(&i) && same_track(&self.songs[i], track, &known));
            match found {
                Some(i) => { used.insert(i); have.push(i); }
                None => missing.push(track.clone()),
            }
        }
        let total = list.total.max(list.tracks.len());
        Linked { playlist, have, missing, total }
    }

    // a sign-in counts after a restart too: the refresh token on this Mac is what keeps it
    fn spotify_signed_in(&self) -> bool { self.token.is_some() || load_token().is_some() }

    // fetches a playlist's public page, or the whole list when signed in
    fn link_spotify(&mut self, name: &str) {
        let Some(id) = spotify::playlist_id(&self.spotify_text) else {
            self.status = "That doesn't look like a Spotify playlist link.".into();
            return;
        };
        let link = spotify::link_of(&id);
        self.spotify_links.insert(name.to_string(), link.clone());
        self.save_spotify();
        self.spotify_text.clear();
        self.status = "Asking Spotify...".into();
        let tx = self.spotify_tx.clone();
        let access = self.token.clone();
        let client = self.client_id.clone();
        let refresh = load_token();
        let label = name.to_string();
        let root = self.root.clone();
        std::thread::spawn(move || {
            // signed in: the whole list, private playlists included. An access token lasts an
            // hour and isn't kept; the refresh token on this Mac is, and buys a fresh one
            let mut token = access;
            let mut fresh_refresh = String::new();
            if token.is_none() {
                if let Some(refresh) = &refresh {
                    if let Ok((fresh, next)) = spotify::refresh(&client, refresh) {
                        token = Some(fresh);
                        if !next.is_empty() { fresh_refresh = next; }
                    }
                }
            }
            let mut result = Err(String::new());
            if let Some(current) = &token {
                result = spotify::full_playlist(&id, current);
                if result.is_err() {
                    if let Some(refresh) = &refresh {
                        if let Ok((fresh, next)) = spotify::refresh(&client, refresh) {
                            result = spotify::full_playlist(&id, &fresh);
                            token = Some(fresh);
                            if !next.is_empty() { fresh_refresh = next; }
                        }
                    }
                }
            }
            // no sign-in, or Spotify said no: the public page, which shows at most 50 tracks
            let result = result.or_else(|_| spotify::public_playlist(&id));
            // Spotify's own cover becomes the playlist's icon, kept on the card. It is fetched
            // here so the window never waits on Spotify; it is never cropped, as Spotify's terms ask
            let icon = match &result {
                Ok(list) if !list.cover.is_empty() && !label.is_empty() => {
                    let dir = root.join("playlist covers");
                    let file = format!("{}.spotify.jpg", icon_stem(&label));
                    fs::create_dir_all(&dir).ok().and_then(|_| spotify::download_cover(&list.cover, &dir.join(&file)).ok()).map(|_| file)
                }
                _ => None,
            };
            let _ = tx.send(SpotifyDone::Linked(label, root, result, token.map(|t| (t, fresh_refresh)), icon));
        });
    }

    // starts the PKCE sign-in: opens the browser and waits for Spotify to come back
    fn sign_in_spotify(&mut self, ctx: &egui::Context) {
        let client_id = self.client_id.trim().to_string();
        if client_id.is_empty() {
            self.status = "Paste your own Spotify app's Client ID first.".into();
            return;
        }
        save_client_id(&client_id);
        let login = spotify::start_login();
        let url = spotify::authorize_url(&client_id, &login);
        ctx.open_url(egui::OpenUrl::new_tab(url));
        self.login_open = true;
        self.status = "Waiting for Spotify in your browser...".into();
        let tx = self.spotify_tx.clone();
        std::thread::spawn(move || {
            let result = spotify::wait_for_code(&login)
                .and_then(|code| spotify::exchange_code(&client_id, &login, &code));
            let _ = tx.send(SpotifyDone::SignedIn(result));
        });
    }

    fn save_stats(&mut self) {
        let clean = |t: &str| t.replace(['\t', '\n', '\r'], " ");
        let text: String = self.stats.iter().map(|(key, s)| format!("{}\t{}\t{}\t{}\t{}\t{key}\n",
            s.plays, s.seconds, clean(&s.artist), clean(&s.album), clean(&s.name))).collect();
        if card_write(&self.root, &format!("wrapped-{}.txt", self.year), text).is_ok() {
            self.unsaved = 0.0;
        }
    }

    // counts listening time; a play counts after 30 seconds, or half of a short song
    fn track_listening(&mut self) {
        let year = chrono::Local::now().year();
        if year != self.year && !self.songs.is_empty() {
            self.save_stats();
            for (key, stat) in &self.stats { *self.past_plays.entry(key.clone()).or_default() += stat.plays; }
            if !self.past_years.contains(&self.year) { self.past_years.push(self.year); }
            let finished = self.year;
            self.year = year;
            self.wrapped.insert(finished, std::mem::take(&mut self.stats));
            self.stats = load_stats(&self.root, year);
        }
        let (Some(i), Some(sink)) = (self.now, &self.sink) else { return };
        if sink.is_paused() || sink.empty() { return; }
        let pos = self.heard();
        let step = pos - self.last_pos;
        self.last_pos = pos;
        // bigger jumps are skips, not listening
        if step <= 0.0 || step > 2.0 { return; }
        self.heard += step;
        self.unsaved += step;
        let song = &self.songs[i];
        let stat = self.stats.entry(song.key.clone()).or_default();
        stat.artist = song.artist.clone();
        stat.album = song.album.0.clone();
        stat.name = song.name.clone();
        stat.seconds += step;
        let enough = if self.length > 0.0 { (self.length / 2.0).min(30.0) } else { 30.0 };
        let count_now = !self.counted && self.heard >= enough;
        if count_now {
            stat.plays += 1;
            self.counted = true;
        }
        if count_now || self.unsaved > 10.0 { self.save_stats(); }
    }

    fn plays(&self, key: &str) -> u32 {
        self.stats.get(key).map_or(0, |s| s.plays) + self.past_plays.get(key).copied().unwrap_or(0)
    }

    // working out the suggestions looks at every song, so it's only redone when something
    // they depend on has changed: the card, what was played, or the Shuffle button
    fn refresh_suggestions(&mut self) {
        // the total of plays and the newest songs stand in for "what you've listened to"
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.recent.hash(&mut h);
        let plays: u32 = self.stats.values().map(|s| s.plays).sum();
        let sig = (self.songs.len(), self.recent.len(), plays, self.suggest_nonce, h.finish());
        if sig == self.suggest_sig { return; }
        self.suggest_sig = sig;
        self.suggestions = suggest(self, 40);
    }

    // the suggestion cards at the top of the Made For You page
    fn suggestion_cards(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, below: bool) -> Option<usize> {
        let picks: Vec<(usize, String)> = if below {
            self.suggestions.iter().skip(5).take(15).filter(|(i, _)| *i < self.songs.len()).cloned().collect()
        } else {
            self.suggestions.iter().take(5).filter(|(i, _)| *i < self.songs.len()).cloned().collect()
        };
        let empty = self.suggestions.is_empty();
        if below && empty { return None; }
        // the cards and the Play all buttons are drawn in the accent, like the rest of the app
        let accent = self.accent();
        if !below {
            let text = if empty {
                "Play a few songs and this fills up."
            } else {
                "Picked from what you play, how your music is tagged, and who else is on the card."
            };
            ui.small(text);
            ui.add_space(6.0);
        }
        let mut play = None;
        egui::ScrollArea::horizontal().id_source(if below { "more_suggestions" } else { "suggestions" }).show(ui, |ui| {
            ui.horizontal(|ui| {
                for (i, reason) in picks {
                    ui.allocate_ui_with_layout(egui::vec2(132.0, 186.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                        let (rect, response) = ui.allocate_exact_size(egui::vec2(132.0, 132.0), egui::Sense::click());
                        // the card brightens under the mouse, like a tile in Spotify
                        let hot = response.hovered();
                        let bg = if hot { egui::Color32::from_rgb(48, 48, 48) } else { egui::Color32::from_rgb(30, 30, 30) };
                        let art_rect = egui::Rect::from_min_size(rect.min + egui::vec2(10.0, 10.0), egui::vec2(112.0, 112.0));
                        let art = self.texture(ctx, self.songs[i].art);
                        let painter = ui.painter();
                        painter.rect_filled(rect, egui::Rounding::same(8.0), bg);
                        match &art {
                            Some(t) => { painter.image(t.id(), art_rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE); }
                            None => { painter.rect_filled(art_rect, egui::Rounding::same(6.0), egui::Color32::from_rgb(60, 60, 60)); }
                        }
                        // the play button that drops in when you point at a card
                        if hot {
                            let centre = art_rect.max - egui::vec2(20.0, 20.0);
                            painter.circle_filled(centre, 18.0, accent);
                            painter.text(centre, egui::Align2::CENTER_CENTER, &self.look.play_icon, egui::FontId::proportional(16.0), egui::Color32::BLACK);
                        }
                        if response.on_hover_text(&reason).clicked() { play = Some(i); }
                        ui.add_space(4.0);
                        ui.set_max_width(132.0);
                        ui.label(egui::RichText::new(&self.songs[i].name).size(13.0).strong());
                        let by = if self.songs[i].artist.is_empty() { reason.as_str() } else { &self.songs[i].artist };
                        ui.label(egui::RichText::new(by).size(11.0).color(spotify_grey()));
                    });
                    ui.add_space(4.0);
                }
            });
        });
        play
    }

    // what you listen to next: worked out from what you play, how the music is
    // tagged, and who else is on the card (see `suggest`)
    fn suggestions_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        self.refresh_suggestions();
        let heading = egui::RichText::new("Made For You").size(26.0).strong();
        egui::ScrollArea::vertical().id_source("suggestions").auto_shrink(false).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(heading);
                if ui.button("↻ Shuffle").on_hover_text("Pick a different set").clicked() {
                    self.suggest_nonce = self.suggest_nonce.wrapping_add(1);
                    self.refresh_suggestions();
                }
                if !self.suggestions.is_empty() {
                    if ui.add(egui::Button::new(egui::RichText::new(format!("{}  Play all", self.look.play_icon)).color(egui::Color32::BLACK)).fill(self.accent())).clicked() {
                        self.queue = self.visible();
                        if let Some(&i) = self.queue.first() { self.play(i); }
                    }
                    let keys: Vec<String> = self.suggestions.iter().filter(|(i, _)| *i < self.songs.len()).map(|(i, _)| self.songs[*i].key.clone()).collect();
                    let lists = self.playlist_names();
                    ui.menu_button("Add all to playlist", |ui| {
                        if lists.is_empty() { ui.label("Create a playlist first"); }
                        for name in lists {
                            if ui.button(&name).clicked() {
                                let songs = self.playlists.entry(name.clone()).or_default();
                                for key in &keys {
                                    if !songs.contains(key) { songs.push(key.clone()); }
                                }
                                self.save_playlists();
                                ui.close_menu();
                            }
                        }
                    });
                }
            });
            // the suggestions are used up when the search box is being used, so say why the page is bare
            if !self.search.is_empty() { ui.label(egui::RichText::new("Clear the search box to see the suggestions.").color(spotify_grey())); }
            if let Some(i) = self.suggestion_cards(ui, ctx, false) {
                self.queue = self.visible();
                self.play(i);
            }
            ui.add_space(18.0);
            if self.suggestions.is_empty() {
                ui.label(egui::RichText::new(if self.songs.is_empty() { "Load a card first." } else { "Nothing to suggest yet. Play some songs, tag a few genres or ratings, and come back." }).color(spotify_grey()));
                return;
            }
            ui.label(egui::RichText::new("All suggestions").size(18.0).strong());
            ui.add_space(4.0);
            self.song_rows_inline(ui, ctx, self.visible());
            ui.add_space(16.0);
            if let Some(i) = self.suggestion_cards(ui, ctx, true) {
                self.queue = self.visible();
                self.play(i);
            }
        });
    }

    // albums are saved without the card's own path, so labels survive a rename
    fn album_key(&self, id: &AlbumId) -> String {
        album_key_in(&self.root, id)
    }

    // true when no rating filter is chosen, or this song/album has the chosen rating
    fn label_ok(&self, key: &str) -> bool {
        self.filter.is_empty() || self.labels.get(key) == Some(&self.filter)
    }

    // None sends the song back to the album it came from
    fn move_to_album(&mut self, i: usize, target: Option<AlbumId>) {
        let key = self.songs[i].key.clone();
        match target {
            Some(id) => {
                let group = self.album_key(&id).splitn(3, '\t').nth(2).unwrap_or("Moved").to_string();
                self.moves.insert(key, (id.0.clone(), group));
                self.songs[i].album = id;
            }
            None => {
                self.moves.remove(&key);
                self.songs[i].album = self.songs[i].orig.clone();
            }
        }
        let text: String = self.moves.iter().map(|(k, (t, g))| format!("{k}\t{t}\t{g}\n")).collect();
        if card_write(&self.root, "albums.txt", text).is_err() {
            self.status = "Couldn't save the move. Is the card locked?".into();
        }
    }

    fn move_body(&mut self, ui: &mut egui::Ui, i: usize) {
        let mut target = None;
        fold_body(ui, |ui| {
            ui.add(egui::TextEdit::singleline(&mut self.move_text).id(egui::Id::new("move_album")).hint_text("Album name"));
            let typed = self.move_text.trim().to_string();
            let here = self.songs[i].album.clone();
            let albums: BTreeSet<AlbumId> = self.songs.iter().map(|s| s.album.clone()).collect();
            if !typed.is_empty() && !albums.iter().any(|a| a.0 == typed) && ui.button(format!("New album “{typed}”")).clicked() {
                target = Some(Some((typed.replace(['\t', '\n'], " "), "Moved".to_string())));
            }
            if self.moves.contains_key(&self.songs[i].key) && ui.button("Back to its original album").clicked() {
                target = Some(None);
            }
            ui.separator();
            egui::ScrollArea::vertical().max_height(220.0).id_source("move_albums").show(ui, |ui| {
                let low = typed.to_lowercase();
                for id in albums.iter().filter(|a| **a != here && a.0.to_lowercase().contains(&low)).take(100) {
                    if ui.button(&id.0).clicked() { target = Some(Some(id.clone())); }
                }
            });
        });
        if let Some(t) = target {
            self.move_to_album(i, t);
            self.move_text.clear();
            ui.close_menu();
        }
    }

    // the small window that links a playlist to Spotify, with the sign-in under it
    fn spotify_window(&mut self, ctx: &egui::Context) {
        let Some(name) = self.link_for.clone() else { return };
        let mut open = true;
        let mut link = false;
        let mut sign_in = false;
        let mut unlink = false;
        let mut close = false;
        ui::dialog(ctx, "Spotify playlist", &mut open, 420.0, |ui| {
            ui.label(egui::RichText::new(format!("Playlist: {name}")).strong());
            ui.label("Paste a link to the Spotify playlist. Its cover is downloaded onto the card, and its tracks are matched to the songs you have.");
            ui.add(egui::TextEdit::singleline(&mut self.spotify_text).id(egui::Id::new("spotify_link"))
                .hint_text("https://open.spotify.com/playlist/...").desired_width(380.0));
            ui.horizontal(|ui| {
                if ui.add(egui::Button::new(egui::RichText::new("Link").color(egui::Color32::BLACK)).fill(spotify_green())).clicked() { link = true; }
                if self.spotify_links.contains_key(&name) && ui.button("Unlink").clicked() { unlink = true; }
                if ui.button("Close").clicked() { close = true; }
            });
            ui.separator();
            // the public page stops at 50 tracks, and shows nothing for a private playlist
            let signed_in = self.spotify_signed_in();
            ui.label(egui::RichText::new(if signed_in { "Signed in to Spotify." } else { "Optional: sign in to import private playlists and more than 50 tracks." }).color(spotify_grey()));
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.client_id).id(egui::Id::new("spotify_client"))
                    .hint_text("Your Spotify app's Client ID").desired_width(240.0));
                let text = if signed_in { "Sign in again" } else { "Sign in" };
                if ui.add_enabled(!self.login_open, egui::Button::new(text)).clicked() { sign_in = true; }
            });
            if self.login_open { ui.horizontal(|ui| { ui.spinner(); ui.label("Waiting for your browser..."); }); }
            ui.label(egui::RichText::new("Create an app at developer.spotify.com/dashboard and add http://127.0.0.1:8880/callback as a redirect URI.").size(10.0).color(spotify_grey()));
        });
        if link { self.link_spotify(&name); }
        if sign_in { self.sign_in_spotify(ctx); }
        if unlink {
            self.spotify_links.remove(&name);
            self.linked = None;
            self.save_spotify();
            self.status = "Unlinked from Spotify".into();
        }
        if !open || close { self.link_for = None; }
    }

    // a playlist's page: its cover, Play all, its icon, and the Spotify playlist behind it.
    // Returns true when it drew the whole page and the song list should be left alone
    fn playlist_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, name: &str) -> bool {
        let songs = self.playlists.get(name).map(|l| l.len()).unwrap_or(0);
        let keys = self.playlists.get(name).cloned().unwrap_or_default();
        let icon = self.playlist_icon(ctx, name);
        let mut play_all = false;
        let mut change_icon = false;
        let mut remove_icon = false;
        let mut delete = false;
        let mut link = false;
        let mut rename: Option<String> = None;
        // the box starts out holding this playlist's current name
        if self.rename_for != name {
            self.rename_for = name.to_string();
            self.rename_text = name.to_string();
        }
        ui.horizontal_top(|ui| {
            match &icon {
                Some(t) => { ui.add(egui::Image::new(egui::load::SizedTexture::new(t.id(), egui::vec2(168.0, 168.0))).rounding(14.0)); }
                None => letter_tile(ui, name, 168.0),
            }
            ui.add_space(10.0);
            ui.vertical(|ui| {
                ui.add_space(8.0);
                ui.label(egui::RichText::new("PLAYLIST").font(ui::strong(11.0)).color(ui.visuals().weak_text_color()).extra_letter_spacing(1.0));
                ui.label(egui::RichText::new(name).font(ui::strong(34.0)).color(ui.visuals().strong_text_color()));
                let mut about = format!("{songs} song{}", if songs == 1 { "" } else { "s" });
                if let Some(spotify) = self.spotify_links.get(name) {
                    about += &format!("  ·  linked to {spotify}");
                }
                ui.label(egui::RichText::new(about).color(spotify_grey()));
                // where it sits in the list on the left, and how to move it
                let names = self.playlist_names();
                if let Some(at) = names.iter().position(|n| n == name) {
                    ui.label(egui::RichText::new(format!("{}. of {} in the list on the left  ·  ↑ ↓ or its ☰ handle moves it", at + 1, names.len())).size(11.0).color(spotify_grey()));
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui::pill(ui, Some(Icon::Play), "Play all", true).clicked() {
                        play_all = true;
                    }
                    ui.menu_button("Rename...", |ui| {
                        let edit = ui.add(egui::TextEdit::singleline(&mut self.rename_text).id(egui::Id::new("rename_playlist")).desired_width(200.0));
                        let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        if ui.button("Rename").clicked() || enter {
                            rename = Some(self.rename_text.clone());
                            ui.close_menu();
                        }
                    });
                    if ui.button("Change icon...").clicked() { change_icon = true; }
                    if self.playlist_icons.contains_key(name) && ui.button("Remove icon").clicked() { remove_icon = true; }
                    if ui.button("Link Spotify playlist...").on_hover_text("Paste a link to pull its cover and tracks").clicked() { link = true; }
                    ui.menu_button("•••", |ui| {
                        if ui.button("Delete playlist").clicked() { delete = true; ui.close_menu(); }
                    });
                });
            });
        });
        if play_all && !keys.is_empty() {
            // play only what is actually on the card, in the playlist's own order
            let order: Vec<usize> = keys.iter().filter_map(|k| self.songs.iter().position(|s| &s.key == k)).collect();
            if let Some(&first) = order.first() {
                self.queue = order;
                self.play(first);
            }
        }
        // the page was drawn with the old name, so stop here and let the next frame draw it afresh
        if let Some(new) = rename {
            self.rename_playlist(name, &new);
            return true;
        }
        if change_icon { self.choose_icon(name); }
        if remove_icon {
            if let Some(file) = self.playlist_icons.remove(name) { self.drop_icon_file(&file); }
            self.save_spotify();
        }
        if delete {
            self.delete_playlist(name);
            return true;
        }
        if link { self.link_dialog(name); }
        ui.add_space(10.0);

        // what a linked playlist has that the card doesn't, so the gap is visible rather than silent
        if let Some(linked) = self.linked.clone().filter(|l| l.playlist == name) {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(format!("On Spotify: {} tracks  ·  {} on the card", linked.total, linked.have.len())).color(spotify_grey()));
                if !linked.missing.is_empty() && ui.button("Show what's missing").clicked() { self.show_missing = !self.show_missing; }
            });
            if self.show_missing {
                egui::ScrollArea::vertical().max_height(180.0).id_source("spotify_missing").show(ui, |ui| {
                    for track in &linked.missing {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(&track.title).color(spotify_grey()));
                            ui.label(egui::RichText::new(&track.artists).size(11.0).color(spotify_grey()));
                            let url = track.link();
                            if !url.is_empty() { ui.hyperlink_to("Open in Spotify", url); }
                        });
                    }
                });
            }
            ui.add_space(8.0);
        }
        false
    }

    // copies a picture from this Mac into the card and uses it as the playlist's icon
    fn choose_icon(&mut self, name: &str) {
        let Some(src) = rfd::FileDialog::new().add_filter("Image", &["jpg", "jpeg", "png"]).pick_file() else { return };
        let ext = src.extension().map(|e| e.to_string_lossy().to_lowercase()).filter(|e| ["jpg", "jpeg", "png"].contains(&e.as_str())).unwrap_or_else(|| "png".into());
        match fs::read(&src) {
            Ok(bytes) if self.set_icon_from(name, &bytes, &ext) => self.status = "Playlist icon saved".into(),
            Ok(_) => self.status = "That file isn't a picture the player can read.".into(),
            Err(e) => self.status = format!("Couldn't read that picture: {e}"),
        }
    }

    // asks for a Spotify link, with the optional sign-in under it
    fn link_dialog(&mut self, name: &str) {
        self.link_for = Some(name.to_string());
        if let Some(link) = self.spotify_links.get(name) { if self.spotify_text.is_empty() { self.spotify_text = link.clone(); } }
    }

    // the picture this song shows: its own, one another song of the album carries, or an
    // image file from anywhere on this Mac
    fn cover_body(&mut self, ui: &mut egui::Ui, i: usize) {
        let mut pick: Option<Option<String>> = None;
        let mut from_file = false;
        let mut save_cover = false;
        let here = self.songs[i].art;
        let album = self.songs[i].album.clone();
        let picked = self.art_picks.contains_key(&self.songs[i].key);
        let ctx = ui.ctx().clone();
        fold_body(ui, |ui| {
            let arts = self.album_arts(&album);
            // one row per picture the album's files carry, so the choice can be made by eye
            for (art, count) in arts.iter().take(8) {
                let texture = self.texture(&ctx, *art);
                ui.horizontal(|ui| {
                    let size = egui::vec2(40.0, 40.0);
                    let picture = match &texture {
                        Some(t) => ui.add(egui::ImageButton::new(egui::load::SizedTexture::new(t.id(), size)).frame(false)).clicked(),
                        None => ui.add_sized(size, egui::Button::new("♪")).clicked(),
                    };
                    let source = self.art_song(*art).filter(|&j| j != i).map(|j| self.songs[j].key.clone());
                    let mark = if *art == here { "✓ " } else { "" };
                    let text = format!("{mark}{count} song{}", if *count == 1 { "" } else { "s" });
                    let label = ui.selectable_label(*art == here, text);
                    if picture || label.clicked() { pick = Some(source); }
                });
            }
            if arts.len() > 8 { ui.label(egui::RichText::new(format!("and {} more pictures", arts.len() - 8)).color(spotify_grey())); }
            ui.separator();
            if ui.button("Use an image file (saved into the song)...").on_hover_text("Picks a jpg or png from this Mac and writes it into the song's file, replacing the art it carries").clicked() { from_file = true; }
            if ui.button("Save this cover as a picture...").on_hover_text("Saves the picture this song shows as a file on this Mac").clicked() { save_cover = true; }
            if picked && ui.button("Back to the song's own cover").clicked() { pick = Some(None); }
            if picked { ui.label(egui::RichText::new("Changed by hand").color(spotify_grey())); }
        });
        if pick.is_some() || from_file || save_cover { ui.close_menu(); }
        if let Some(source) = pick { self.set_art(i, source); }
        if from_file { self.set_art_file(i); }
        if save_cover { let (art, name) = (self.songs[i].art, self.songs[i].name.clone()); self.save_cover(art, &name); }
    }

    // saves a genre for a song or album; an empty genre clears it
    fn set_genre(&mut self, key: &str, genre: &str) {
        if genre.is_empty() { self.genres.remove(key); } else { self.genres.insert(key.to_string(), genre.to_string()); }
        let lines: String = self.genres.iter().map(|(k, g)| format!("{g}\t{k}\n")).collect();
        if card_write(&self.root, "genres.txt", lines).is_err() {
            self.status = "Couldn't save the genre. Is the card locked?".into();
        }
    }

    fn genre_body(&mut self, ui: &mut egui::Ui, key: String) {
        let mut chosen: Option<String> = None;
        fold_body(ui, |ui| {
            egui::ScrollArea::vertical().max_height(240.0).id_source("genre_list").show(ui, |ui| {
                for &genre in GENRES {
                    if ui.button(genre).clicked() { chosen = Some(genre.to_string()); }
                }
                if ui.button("No genre").clicked() { chosen = Some(String::new()); }
            });
            ui.separator();
            // anything that isn't in the list: type it and press Enter
            ui.horizontal(|ui| {
                let edit = ui.add(egui::TextEdit::singleline(&mut self.genre_text).id(egui::Id::new("genre_custom")).hint_text("Your own genre").desired_width(140.0));
                let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if ui.button("Set").clicked() || enter {
                    let typed = self.genre_text.trim().replace(['\t', '\n', '\r'], " ");
                    if !typed.is_empty() {
                        chosen = Some(typed);
                        self.genre_text.clear();
                    }
                }
            });
        });
        if let Some(genre) = chosen {
            self.set_genre(&key, &genre);
            ui.close_menu();
        }
    }

    fn label_menu(&mut self, ui: &mut egui::Ui, key: String, album: bool) {
        let mut choices = vec![("E", "Explicit (E)"), ("M", "Mild swearing (M)"), ("C", "Clean (C)"), ("I", "Instrumental (I)")];
        if album {
            choices.push(("EMC", "A mix (EMC)"));
            choices.push(("EMCI", "A mix with instrumentals (EMCI)"));
        }
        choices.push(("", "No label"));
        for (label, text) in choices {
            if ui.button(text).clicked() {
                if label.is_empty() { self.labels.remove(&key); } else { self.labels.insert(key.clone(), label.into()); }
                let lines: String = self.labels.iter().map(|(k, l)| format!("{l}\t{k}\n")).collect();
                if card_write(&self.root, "labels.txt", lines).is_err() {
                    self.status = "Couldn't save the label. Is the card locked?".into();
                }
                ui.close_menu();
            }
        }
    }

    // a song is an episode when its label carries the P, which is where podcasts live on a card
    fn is_podcast(&self, key: &str) -> bool {
        self.labels.get(&format!("song\t{key}")).is_some_and(|l| l.contains('P'))
    }

    // a song's rating stays as it is; podcast is a letter of its own, so it goes beside it
    fn toggle_podcast(&mut self, key: &str) {
        let label = self.labels.get(key).cloned().unwrap_or_default();
        let letters: String = label.chars().filter(|c| *c != 'P').collect();
        let podcast = !label.contains('P');
        let next = if podcast { format!("{letters}P") } else { letters };
        if next.is_empty() { self.labels.remove(key); } else { self.labels.insert(key.to_string(), next); }
        let lines: String = self.labels.iter().map(|(k, l)| format!("{l}\t{k}\n")).collect();
        if card_write(&self.root, "labels.txt", lines).is_err() {
            self.status = "Couldn't save the label. Is the card locked?".into();
        }
    }

    // the keyboard's rewind, play/pause and fast forward keys arrive through macOS
    fn connect_media_keys(&mut self, ctx: egui::Context, hwnd: Option<*mut std::ffi::c_void>) {
        if cfg!(windows) && hwnd.is_none() { return; }
        if cfg!(target_os = "linux") && std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_none()
            && !std::env::var_os("XDG_RUNTIME_DIR").is_some_and(|dir| Path::new(&dir).join("bus").exists()) {
            return;
        }
        let config = PlatformConfig { dbus_name: "cardify", display_name: "Cardify", hwnd };
        let Ok(mut media) = MediaControls::new(config) else { return };
        let (sender, receiver) = mpsc::channel();
        if media.attach(move |event| {
            let _ = sender.send(event);
            ctx.request_repaint();
        }).is_ok() {
            self.media = Some(media);
            self.events = Some(receiver);
        }
    }

    fn handle_media_keys(&mut self) {
        let events: Vec<_> = self.events.iter().flat_map(|r| r.try_iter()).collect();
        for event in events {
            let playing = self.sink.as_ref().is_some_and(|s| !s.is_paused());
            match event {
                MediaControlEvent::Toggle => self.play_pause(),
                MediaControlEvent::Play if !playing => self.play_pause(),
                MediaControlEvent::Pause if playing => self.play_pause(),
                // the headset and keyboard buttons labelled next and previous move through the
                // queue; seeking has its own events (Mpris SeekBy, the Windows rewind and fast
                // forward buttons) and those keep the 5 second skip
                MediaControlEvent::Previous => self.step(false),
                MediaControlEvent::Next => self.step(true),
                MediaControlEvent::Seek(d) | MediaControlEvent::SeekBy(d, _) => {
                    self.media_seek(if matches!(d, souvlaki::SeekDirection::Backward) { -1.0 } else { 1.0 });
                }
                MediaControlEvent::SetPosition(MediaPosition(pos)) => {
                    let at = pos.as_secs_f32();
                    if self.jump_to(at).is_err() { self.status = "This file type can't skip around.".into(); }
                }
                MediaControlEvent::Stop => self.sink = None,
                _ => {}
            }
        }
        // tell macOS what's playing, so it sends the keys to this app
        let Some(i) = self.now else { return };
        let playing = self.sink.as_ref().is_some_and(|s| !s.is_paused());
        if self.reported == Some((i, playing)) { return; }
        if let Some(media) = &mut self.media {
            let song = &self.songs[i];
            let _ = media.set_metadata(MediaMetadata { title: Some(&song.name), artist: Some(&song.artist), ..Default::default() });
            let _ = media.set_playback(if playing { MediaPlayback::Playing { progress: None } } else { MediaPlayback::Paused { progress: None } });
        }
        self.reported = Some((i, playing));
    }

    // "Tyler, The Creator, YG" is really two artists. A name that is a whole artist
    // on some other song ("Tyler, The Creator") stays together; the rest is split on commas
    fn split_artists(&mut self) {
        split_artists_in(&mut self.songs);
    }

    // every artist name the card already knows, so "Tyler, The Creator" is not cut in two
    fn known_artists(&self) -> HashSet<String> { self.songs.iter().map(|s| s.artist.clone()).collect() }

    // opens the song's album, scrolls to the song and makes it glow for a moment
    fn show_song(&mut self, i: usize) {
        self.search.clear();
        self.view = View::Album(self.songs[i].album.clone());
        self.glow = Some((i, Instant::now(), false));
    }

    // the Mac's rewind / fast forward keys: a tap skips 5s, and when the key keeps
    // sending (because you're holding it) the song speeds along like the on-screen buttons
    fn media_seek(&mut self, dir: f32) {
        let now = Instant::now();
        self.media_hold = match self.media_hold {
            Some((d, last, _)) if d == dir && now.duration_since(last) < Duration::from_millis(700) => Some((dir, now, true)),
            _ => {
                self.skip(5.0 * dir);
                Some((dir, now, false))
            }
        };
    }

    // rodio counts a sink's position in the seconds you hear, and at 1.25x a song's own
    // second goes by in 0.8 of them, so everything is converted here: the app works in the
    // song's own seconds, which is what the length, the bar and the number keys are in
    fn heard(&self) -> f32 {
        heard_seconds(self.sink.as_ref().map_or(0.0, |s| s.get_pos().as_secs_f32()), self.speed)
    }

    // jumps to a place in the song, in the song's own seconds
    fn seek_heard(&self, seconds: f32) -> Result<(), rodio::source::SeekError> {
        match &self.sink {
            Some(sink) => sink.try_seek(Duration::from_secs_f32(played_seconds(seconds, self.speed))),
            None => Ok(()),
        }
    }

    // the same jump for the buttons and the keys: leaving the repeating part turns the repeat off
    fn jump_to(&mut self, seconds: f32) -> Result<(), rodio::source::SeekError> {
        let inside = self.dj_marked().is_some_and(|(a, b)| seconds >= a - 0.05 && seconds <= b + 0.05);
        if self.dj_marked().is_some() && !inside { self.dj_on = false; }
        self.seek_heard(seconds)
    }

    // the song the playhead belongs to: what plays, or else what the page is about
    fn dj_song(&self) -> Option<usize> {
        self.now.or_else(|| if self.view == View::Dj { self.visible().first().copied() } else { None })
    }

    // A and B belong to one song; another song starts with none, so marks never leak across songs
    fn dj_bind(&mut self, key: &str) {
        if self.dj_key == key { return; }
        self.dj_key = key.to_string();
        self.dj_a = None;
        self.dj_b = None;
        self.dj_on = false;
        self.dj_a_text.clear();
        self.dj_b_text.clear();
    }

    // another card, or none at all: its marks, its typed times and the length read for it go
    fn dj_clear(&mut self) {
        self.dj_a = None;
        self.dj_b = None;
        self.dj_on = false;
        self.dj_key.clear();
        self.dj_a_text.clear();
        self.dj_b_text.clear();
        self.dj_len = (String::new(), 0.0);
    }

    // where the end being marked goes: the playhead, or the song's start when nothing plays
    fn dj_spot(&self) -> f32 {
        let total = if self.seek_len > 0.0 { self.seek_len } else { self.length };
        if self.sink.is_some() { self.heard() } else { 0.0 }.clamp(0.0, total.max(0.0))
    }

    // A and B mark where a repeating part starts and ends, where the playhead is. A closed part is
    // kept on the card and repeats while Repeat is on; marking B again moves its end while it runs
    fn dj_set_a(&mut self) {
        if let Some(i) = self.dj_song() { let key = self.songs[i].key.clone(); self.dj_bind(&key); }
        let spot = self.dj_spot();
        self.dj_a = Some(spot);
        self.dj_a_text = clock(spot);
        if self.dj_b.is_some_and(|b| b <= spot + 0.05) { self.dj_b = None; self.dj_b_text.clear(); }
        self.status = format!("A at {}", clock(spot));
    }

    fn dj_set_b(&mut self) {
        let Some(i) = self.dj_song() else { return };
        let spot = self.dj_spot();
        let Some((a, b)) = repeat_span(true, self.dj_a, Some(spot)) else {
            self.status = if self.dj_a.is_some() { "Mark A earlier than B.".into() } else { "Mark A first, then mark B.".into() };
            return;
        };
        self.dj_b = Some(spot);
        self.dj_b_text = clock(spot);
        let key = self.songs[i].key.clone();
        self.dj_bind(&key);
        let list = self.loops.entry(key).or_default();
        if !list.iter().any(|&(x, y)| (x - a).abs() < 0.05 && (y - b).abs() < 0.05) { list.push((a, b)); }
        self.save_loops();
        self.dj_on = true;
        self.status = format!("Repeating {} to {} ({:.1} s). Repeat turns it off.", clock(a), clock(b), b - a);
    }

    fn save_loops(&mut self) {
        if card_write(&self.root, "loops.txt", loops_text(&self.loops)).is_err() {
            self.status = "Couldn't save the repeating part. Is the card locked?".into();
        }
    }

    // the part as (from, to), in the song's own seconds: dj_part is what A and B mark, dj_marked is what repeats now
    fn dj_part(&self) -> Option<(f32, f32)> { repeat_span(true, self.dj_a, self.dj_b) }

    fn dj_marked(&self) -> Option<(f32, f32)> { repeat_span(self.dj_on, self.dj_a, self.dj_b) }

    fn dj_loop(&mut self) {
        let Some((a, b)) = self.dj_marked() else { return };
        let Some(sink) = &self.sink else { return };
        if sink.is_paused() || sink.empty() || self.scrub.is_some() { return; }
        if self.heard() >= b {
            if self.seek_heard(a).is_err() {
                self.dj_on = false;
                self.status = "This file type can't repeat a part of itself.".into();
            }
        }
    }

    // the playhead moves even when nothing else does, so the DJ page keeps drawing; a repeating
    // part is caught within a few hundredths of a second, whatever page you are on
    fn dj_repaint(&self, ctx: &egui::Context) {
        let playing = self.sink.as_ref().is_some_and(|s| !s.is_paused());
        if playing && self.dj_marked().is_some() {
            ctx.request_repaint_after(Duration::from_millis(25));
        } else if self.view == View::Dj {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }

    fn dj_play(&mut self, from: f32) {
        let total = if self.seek_len > 0.0 { self.seek_len } else { self.length };
        let from = from.clamp(0.0, total.max(0.0));
        match self.now {
            None => {
                let queue = self.visible();
                let Some(&first) = queue.first() else { return };
                self.queue = queue;
                if !self.play(first) { return; }
            }
            Some(i) if self.sink.is_none() => { if !self.play(i) { return; } }
            Some(_) => { if let Some(s) = self.sink.as_ref().filter(|s| s.is_paused()) { s.play(); } }
        }
        self.last_seek = None;
        if self.seek_heard(from).is_err() { self.status = "This file type can't skip around.".into(); }
    }

    // jumps to a timestamp, after the number keys would have taken it for a jump in the song
    fn dj_jump(&mut self, at: f32) {
        if self.dj_marked().is_some_and(|(a, b)| at < a - 0.05 || at > b + 0.05) { self.dj_on = false; }
        self.dj_play(at);
    }

    fn dj_add(&mut self) {
        let Some(i) = self.dj_song() else { return };
        let typed = stamp(&self.dj_time);
        if typed.is_none() && !self.dj_time.trim().is_empty() {
            self.status = "Type a time like 1:24.5, or leave the box empty to use where the song is.".into();
            return;
        }
        let at = typed.unwrap_or_else(|| self.dj_spot());
        let key = self.songs[i].key.clone();
        let list = self.cues.entry(key).or_default();
        if !list.iter().any(|&c| (c - at).abs() < 0.05) { list.push(at); }
        list.sort_by(|a, b| a.total_cmp(b));
        self.dj_time.clear();
        if card_write(&self.root, "cues.txt", cues_text(&self.cues)).is_err() {
            self.status = "Couldn't save the timestamp. Is the card locked?".into();
        } else {
            self.status = format!("Timestamp at {}", clock(at));
        }
    }

    fn dj_remove_cue(&mut self, i: usize, at: f32) {
        let key = self.songs[i].key.clone();
        if let Some(list) = self.cues.get_mut(&key) {
            list.retain(|&c| (c - at).abs() >= 0.05);
            if list.is_empty() { self.cues.remove(&key); }
        }
        if card_write(&self.root, "cues.txt", cues_text(&self.cues)).is_err() {
            self.status = "Couldn't save the timestamps. Is the card locked?".into();
        }
    }

    fn dj_play_part(&mut self, i: usize, part: (f32, f32)) {
        let key = self.songs[i].key.clone();
        if self.now != Some(i) { self.queue = self.visible(); self.play(i); }
        self.dj_bind(&key);
        self.dj_a = Some(part.0);
        self.dj_b = Some(part.1);
        self.dj_a_text = clock(part.0);
        self.dj_b_text = clock(part.1);
        self.dj_on = true;
        self.dj_play(part.0);
        self.status = format!("Repeating part {} to {}", clock(part.0), clock(part.1));
    }

    fn dj_remove_part(&mut self, i: usize, at: (f32, f32)) {
        let key = self.songs[i].key.clone();
        if let Some(list) = self.loops.get_mut(&key) {
            list.retain(|&(a, b)| (a - at.0).abs() >= 0.05 || (b - at.1).abs() >= 0.05);
            if list.is_empty() { self.loops.remove(&key); }
        }
        if card_write(&self.root, "loops.txt", loops_text(&self.loops)).is_err() {
            self.status = "Couldn't save the repeating parts. Is the card locked?".into();
        }
    }

    // jump backwards or forwards inside the current song
    fn skip(&mut self, seconds: f32) {
        if self.sink.is_none() { return; }
        let total = if self.seek_len > 0.0 { self.seek_len } else { self.length };
        let to = (self.heard() + seconds).clamp(0.0, total.max(0.0));
        if self.jump_to(to).is_err() {
            self.status = "This file type can't skip around.".into();
        }
    }

    // music videos are copied into a "videos" folder on the card, so they travel with it
    fn import_video(&mut self, i: usize) {
        let Some(src) = rfd::FileDialog::new().add_filter("Music video", &["mp4", "mov", "m4v", "mkv", "webm", "avi"]).pick_file() else { return };
        self.copy_video(i, src);
    }

    fn pick_video(&mut self) {
        if self.songs.is_empty() {
            self.status = "Open a card first, then add its music videos.".into();
            return;
        }
        let Some(src) = rfd::FileDialog::new().add_filter("Music video", &["mp4", "mov", "m4v", "mkv", "webm", "avi"]).pick_file() else { return };
        let stem = src.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        let guess = stem.rsplit(" - ").next().unwrap_or(&stem).split(['(', '[']).next().unwrap_or("").trim().to_string();
        self.video_pick = Some((src, guess));
    }

    fn video_window(&mut self, ctx: &egui::Context) {
        let Some((src, mut find)) = self.video_pick.clone() else { return };
        let mut open = true;
        let mut chosen = None;
        let file = src.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        ui::dialog(ctx, "Which song is this video for?", &mut open, 420.0, |ui| {
            ui.label(egui::RichText::new(&file).color(ui.visuals().weak_text_color()));
            ui.add(egui::TextEdit::singleline(&mut find).id(egui::Id::new("video_find")).hint_text("Search your songs").desired_width(f32::INFINITY));
            let needle = find.to_lowercase();
            egui::ScrollArea::vertical().max_height(320.0).auto_shrink([false, true]).show(ui, |ui| {
                let mut shown = 0;
                for (i, song) in self.songs.iter().enumerate() {
                    if !needle.is_empty() && !song.name.to_lowercase().contains(&needle) && !song.artist.to_lowercase().contains(&needle) { continue; }
                    let text = if song.artist.is_empty() { song.name.clone() } else { format!("{}  ·  {}", song.name, song.artist) };
                    if ui.selectable_label(false, text).clicked() { chosen = Some(i); }
                    shown += 1;
                    if shown == 200 { break; }
                }
                if shown == 0 { ui.label("No song matches. Try fewer letters."); }
            });
        });
        if let Some(i) = chosen {
            self.video_pick = None;
            self.copy_video(i, src);
        } else if !open {
            self.video_pick = None;
        } else if let Some(pick) = &mut self.video_pick {
            pick.1 = find;
        }
    }

    fn copy_video(&mut self, i: usize, src: PathBuf) {
        let dir = self.root.join("videos");
        let original = src.file_name().map_or("video.mp4".into(), |n| n.to_string_lossy().replace(['\t', '\n', '\r'], " "));
        let (mut name, mut n) = (original.clone(), 1);
        while dir.join(&name).exists() {
            name = format!("{n}-{original}");
            n += 1;
        }
        let key = self.songs[i].key.clone();
        let tx = self.video_tx.clone();
        let root = self.root.clone();
        self.status = format!("Copying the music video for {}...", self.songs[i].name);
        // copied in the background, so a big video doesn't freeze the player
        std::thread::spawn(move || {
            let result = fs::create_dir_all(&dir).and_then(|_| fs::copy(&src, dir.join(&name))).map(|_| ()).map_err(|e| e.to_string());
            let _ = tx.send((root, key, name, result));
        });
    }

    fn finish_videos(&mut self) {
        let done: Vec<_> = self.video_rx.try_iter().collect();
        for (root, key, name, result) in done {
            // the video went onto the card it was copied to, so another card open now is left alone
            if root != self.root { continue; }
            match result {
                Ok(()) => {
                    self.videos.insert(key, name);
                    self.save_videos();
                    self.clips = self.find_clips();
                    self.status = "Music video added".into();
                }
                Err(e) => self.status = format!("Couldn't copy the video: {e}"),
            }
        }
    }

    fn save_videos(&mut self) {
        let text: String = self.videos.iter().map(|(key, name)| format!("{key}\t{name}\n")).collect();
        if card_write(&self.root, "videos.txt", text).is_err() {
            self.status = "Couldn't save the video. Is the card locked?".into();
        }
    }

    // plays the video in a window inside the app, and pauses the song
    fn watch_video(&mut self, i: usize) {
        let Some(name) = self.videos.get(&self.songs[i].key) else { return };
        let path = self.root.join("videos").join(name);
        if !path.is_file() {
            self.status = "That video file isn't on the card anymore.".into();
            return;
        }
        self.start_video(path);
    }

    fn start_video(&mut self, path: PathBuf) {
        if let Some(s) = &self.sink { s.pause(); }
        if self.handle.is_none() { self.reopen_sound(); }
        let Some(handle) = self.handle.clone() else {
            self.status = "No sound output was found. Connect speakers or headphones, then try again.".into();
            return;
        };
        self.video = video::Player::new(path, handle, 0.0, 1.0);
        if self.video.is_none() {
            self.status = "Install ffmpeg to watch videos.".into();
            return;
        }
        if self.video_place == video::Place::Inline { self.view = View::Watch; }
    }

    fn video_ask(&mut self, ctx: &egui::Context, ask: video::Ask) {
        let was = self.video_place;
        match ask {
            video::Ask::Close => {
                self.video = None;
                if self.view == View::Watch { self.view = View::Videos; }
                if self.video_full && was == video::Place::Inline { ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false)); }
                self.video_full = false;
            }
            video::Ask::Full => {
                self.video_full = !self.video_full;
                if was == video::Place::Inline { ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.video_full)); }
                return;
            }
            video::Ask::Inline => { self.video_place = video::Place::Inline; self.view = View::Watch; }
            video::Ask::Window => self.video_place = video::Place::Window,
            video::Ask::Pip => self.video_place = if was == video::Place::Pip { video::Place::Inline } else { video::Place::Pip },
        }
        if self.video_place != video::Place::Inline && self.view == View::Watch { self.view = View::Videos; }
        if self.video_full && was == video::Place::Inline { ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false)); }
        self.video_full = false;
        if self.video_place == video::Place::Inline && self.video.is_some() { self.view = View::Watch; }
    }

    fn video_windows(&mut self, ctx: &egui::Context) {
        let place = self.video_place;
        if place == video::Place::Inline { return; }
        let full = self.video_full;
        let Some(player) = self.video.as_mut() else { return };
        let (w, h) = player.size();
        let wide = if place == video::Place::Pip { 400.0 } else { 960.0 };
        let id = egui::ViewportId::from_hash_of(("cardify_video", place as u8));
        let mut builder = egui::ViewportBuilder::default().with_title("Cardify video").with_inner_size([wide, wide * h / w + if place == video::Place::Pip { 0.0 } else { 54.0 }])
            .with_min_inner_size([240.0, 135.0]);
        if place == video::Place::Pip { builder = builder.with_always_on_top(); }
        let ask = ctx.show_viewport_immediate(id, builder, |vctx, _| {
            let mut ask = None;
            egui::CentralPanel::default().frame(egui::Frame::none().fill(egui::Color32::BLACK)).show(vctx, |ui| {
                ask = player.view(ui, place, full);
            });
            if vctx.input(|i| i.viewport().close_requested()) { ask = Some(video::Ask::Inline); }
            if full && vctx.input(|i| i.key_pressed(egui::Key::Escape)) { ask = Some(video::Ask::Full); }
            if let Some(video::Ask::Full) = ask { vctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!full)); }
            ask
        });
        if let Some(ask) = ask { self.video_ask(ctx, ask); }
    }

    fn remove_video(&mut self, i: usize) {
        if let Some(name) = self.videos.remove(&self.songs[i].key) {
            let _ = fs::remove_file(self.root.join("videos").join(&name));
            self.save_videos();
            self.clips.retain(|c| c.file != name);
            self.status = "Music video removed".into();
        }
    }

    // every video on the card: the ones imported into its "videos" folder, plus any video
    // in a folder named Videos or Music Videos, so a card filled by hand works too
    fn find_clips(&self) -> Vec<Clip> {
        find_clips_in(&self.root, &self.videos, &self.songs)
    }

    // writes a name, artist or album into the song's file, so the card keeps it; None leaves that tag alone
    fn write_tags(&mut self, i: usize, name: Option<&str>, artist: Option<&str>, album: Option<&str>) -> Result<(), lofty::error::LoftyError> {
        let path = self.songs[i].path.clone();
        let mut file = lofty::read_from_path(&path)?;
        let tag_type = file.primary_tag_type();
        if file.tag(tag_type).is_none() {
            file.insert_tag(lofty::tag::Tag::new(tag_type));
        }
        let tag = file.tag_mut(tag_type)
            .ok_or_else(|| lofty::error::LoftyError::new(lofty::error::ErrorKind::UnsupportedTag))?;
        // an empty box means "no tag", so the song shows up here again if that is what it needs
        if let Some(name) = name {
            let name = name.trim();
            if name.is_empty() { tag.remove_title(); } else { tag.set_title(name.to_string()); }
        }
        if let Some(artist) = artist {
            let artist = artist.trim();
            if artist.is_empty() { tag.remove_artist(); } else { tag.set_artist(artist.to_string()); }
        }
        if let Some(album) = album {
            let album = album.trim();
            if album.is_empty() { tag.remove_album(); } else { tag.set_album(album.to_string()); }
        }
        file.save_to_path(&path, lofty::config::WriteOptions::default())?;
        // what the player shows comes from the card, so read the file again
        let song = &mut self.songs[i];
        let folder = song.folder.clone();
        let stem = song.path.file_stem().map_or(String::new(), |s| nfc(&s.to_string_lossy()));
        let Tags { album: id, artist, order, name: title, missing } = tags(&song.path, &folder);
        song.name = title.unwrap_or(stem);
        song.album = id.clone();
        song.orig = id;
        song.artist = artist;
        song.order = order;
        song.missing = missing;
        // a song moved to another album by hand now says so in its own tags, so the move goes
        if self.moves.remove(&song.key).is_some() {
            let text: String = self.moves.iter().map(|(k, (t, g))| format!("{k}\t{t}\t{g}\n")).collect();
            let _ = card_write(&self.root, "albums.txt", text);
        }
        self.split_artists();
        self.covers.clear();
        self.reported = None;
        // "Not now" keeps it away until the card is loaded again
        if self.untagged.is_some() {
            let left = self.songs.iter().filter(|s| s.missing != 0).count();
            self.untagged = Some(left);
        }
        Ok(())
    }

    fn save_tags(&mut self, i: usize, name: &str, artist: &str, album: &str) {
        match self.write_tags(i, Some(name), Some(artist), Some(album)) {
            Ok(()) => self.status = format!("Saved tags for {}", self.songs[i].name),
            Err(e) => self.status = format!("Couldn't save the tags: {e}"),
        }
    }

    fn edit_song(&mut self, i: usize) {
        let s = &self.songs[i];
        self.edit = Some(Edit { songs: vec![s.key.clone()], whole_album: false, title: s.name.clone(), artist: s.artist.clone(), album: s.album.0.clone(), cover: None });
    }

    fn edit_album(&mut self, id: &AlbumId) {
        let songs: Vec<String> = self.songs.iter().filter(|s| &s.album == id).map(|s| s.key.clone()).collect();
        if songs.is_empty() { return; }
        self.edit = Some(Edit { songs, whole_album: true, title: String::new(), artist: String::new(), album: id.0.clone(), cover: None });
    }

    fn apply_edit(&mut self, edit: Edit) {
        let found: Vec<usize> = edit.songs.iter().filter_map(|k| self.songs.iter().position(|s| &s.key == k)).collect();
        if found.is_empty() {
            self.status = "That song isn't on the card anymore.".into();
            return;
        }
        let mut failed = None;
        for i in found {
            let written = if edit.whole_album {
                self.write_tags(i, None, None, Some(&edit.album))
            } else {
                self.write_tags(i, Some(&edit.title), Some(&edit.artist), Some(&edit.album))
            };
            if let Err(e) = written {
                failed = Some(e.to_string());
                continue;
            }
            if let Some(bytes) = &edit.cover {
                if let Some(art) = write_art(&self.songs[i].path, bytes) {
                    let key = self.songs[i].key.clone();
                    self.songs[i].art = art;
                    if self.art_picks.remove(&key).is_some() { self.save_art_picks(); }
                } else {
                    failed = Some("the cover couldn't be written".into());
                }
            }
        }
        self.covers.clear();
        self.apply_art_picks();
        self.clips = self.find_clips();
        if edit.whole_album {
            if let View::Album(old) = self.view.clone() {
                if let Some(song) = edit.songs.iter().find_map(|k| self.songs.iter().find(|s| &s.key == k)) {
                    if song.album != old { self.view = View::Album(song.album.clone()); }
                }
            }
        }
        self.status = match failed {
            Some(e) => format!("Couldn't save the details: {e}"),
            None if edit.whole_album => "Album saved into its songs' files".into(),
            None => "Details saved into the song's file".into(),
        };
    }

    // the Edit details window: writes the title, artist, album and cover into the song's own file on the card
    fn edit_window(&mut self, ctx: &egui::Context) {
        let Some(mut edit) = self.edit.take() else { return };
        let mut open = true;
        let mut save = false;
        let mut cancel = false;
        let mut pick = false;
        ui::dialog(ctx, if edit.whole_album { "Edit album" } else { "Edit details" }, &mut open, 420.0, |ui| {
            let field = |ui: &mut egui::Ui, label: &str, text: &mut String, id: &str| {
                ui.horizontal(|ui| {
                    ui.add_sized([54.0, 24.0], egui::Label::new(label));
                    ui.add(egui::TextEdit::singleline(text).id(egui::Id::new(id)).desired_width(300.0));
                });
            };
            if !edit.whole_album {
                field(ui, "Title", &mut edit.title, "edit_title");
                field(ui, "Artist", &mut edit.artist, "edit_artist");
            }
            field(ui, "Album", &mut edit.album, "edit_album");
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.add_sized([54.0, 24.0], egui::Label::new("Cover"));
                if ui::pill(ui, Some(Icon::Upload), "Choose a picture...", false).on_hover_text("A jpg or png from this Mac, written into the song's file, replacing the art it carries").clicked() { pick = true; }
                if edit.cover.is_some() && ui.button("No cover change").clicked() { edit.cover = None; }
            });
            if edit.cover.is_some() {
                ui.label(egui::RichText::new("A new cover is chosen. It is written into the file when you press Save.").size(12.5).color(ui.visuals().weak_text_color()));
            }
            ui.add_space(4.0);
            let note = if edit.whole_album { format!("Saved into the file of each of the {} songs in this album on the card. An empty box removes that tag.", edit.songs.len()) }
                else { "Saved into the song's file on the card, so every player shows the same. An empty box removes that tag.".to_string() };
            ui.label(egui::RichText::new(note).size(12.0).color(ui.visuals().weak_text_color()));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui::pill(ui, Some(Icon::Check), "Save", true).clicked() { save = true; }
                if ui::pill(ui, None, "Cancel", false).clicked() { cancel = true; }
            });
        });
        if pick {
            if let Some(src) = rfd::FileDialog::new().add_filter("Image", &["jpg", "jpeg", "png"]).pick_file() {
                match fs::read(&src) {
                    Ok(bytes) if decode_cover(bytes.clone()).is_some() => edit.cover = Some(bytes),
                    Ok(_) => self.status = "That file isn't a picture the player can read.".into(),
                    Err(e) => self.status = format!("Couldn't read that picture: {e}"),
                }
            }
        }
        if save {
            self.apply_edit(edit);
        } else if open && !cancel {
            self.edit = Some(edit);
        }
    }

    // the review page: songs on the card whose file has no name, artist or album tag
    fn untagged_page(&mut self, ui: &mut egui::Ui) {
        let total = self.songs.iter().filter(|s| s.missing != 0).count();
        if self.untagged.is_none() { self.untagged = Some(total); }
        let list: Vec<usize> = (0..self.songs.len()).filter(|&i| self.songs[i].missing != 0).collect();
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Tags to check").font(ui::strong(22.0)).color(ui.visuals().strong_text_color()));
            if total > 0 {
                ui.label(egui::RichText::new(format!("{total}")).font(ui::strong(22.0)).color(ui.visuals().weak_text_color()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui::pill(ui, None, "Hide for now", false).on_hover_text("Hides this until the card is opened again").clicked() {
                        self.untagged = None;
                        self.view = View::All;
                    }
                });
            }
        });
        ui.label(egui::RichText::new("These songs play fine. Their files just don't say their title, artist or album, so Cardify shows the file and folder names instead. Fill them in if you'd like, and Cardify writes them into the file.").color(ui.visuals().weak_text_color()));
        ui.add_space(6.0);
        if list.is_empty() {
            ui.add_space(12.0);
            ui.label("Every song on the card is fully tagged.");
            return;
        }
        egui::ScrollArea::vertical().id_source("untagged").auto_shrink(false).show(ui, |ui| {
            for &i in &list {
                let missing = missing_text(self.songs[i].missing);
                let key = self.songs[i].key.clone();
                let weak = ui.visuals().weak_text_color();
                let line = ui.visuals().widgets.noninteractive.bg_stroke.color;
                egui::Frame::none().rounding(12.0).stroke(egui::Stroke::new(1.0_f32, line)).inner_margin(egui::Margin::symmetric(14.0, 10.0)).outer_margin(egui::Margin::symmetric(0.0, 4.0)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new(&self.songs[i].name).font(ui::strong(15.0)).color(ui.visuals().strong_text_color()));
                            ui.label(egui::RichText::new(format!("{key}  ·  missing {missing}")).size(12.0).color(weak));
                        });
                        if !self.fixes.contains_key(&key) {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui::pill(ui, None, "Fill in tags", false).clicked() {
                                    let s = &self.songs[i];
                                    let album = if s.missing & NO_ALBUM != 0 { s.folder.clone() } else { s.album.0.clone() };
                                    self.fixes.insert(key.clone(), (s.name.clone(), s.artist.clone(), album));
                                }
                                if ui::pill(ui, Some(Icon::Play), "Play", false).clicked() {
                                    self.queue = list.clone();
                                    self.play(i);
                                }
                            });
                        }
                    });
                    if let Some(fix) = self.fixes.get_mut(&key) {
                        ui.add_space(6.0);
                        egui::Grid::new(("fix_grid", &key)).num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
                            for (label, value, id) in [("Title", &mut fix.0, "fix_name"), ("Artist", &mut fix.1, "fix_artist"), ("Album", &mut fix.2, "fix_album")] {
                                ui.label(egui::RichText::new(label).color(weak));
                                ui.add(egui::TextEdit::singleline(value).id(egui::Id::new((id, &key))).desired_width(320.0));
                                ui.end_row();
                            }
                        });
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            if ui::pill(ui, Some(Icon::Check), "Save into the file", true).clicked() {
                                if let Some((name, artist, album)) = self.fixes.remove(&key) { self.save_tags(i, &name, &artist, &album); }
                            }
                            if ui::pill(ui, None, "Cancel", false).clicked() { self.fixes.remove(&key); }
                            ui.label(egui::RichText::new("An empty box removes that tag.").color(weak));
                        });
                    }
                });
            }
        });
    }

    // the videos section: every music video on the card, playable in the video window
    fn videos_page(&mut self, ui: &mut egui::Ui) {
        let mut add = false;
        ui.horizontal(|ui| {
            ui.heading(format!("{} music video{}", self.clips.len(), if self.clips.len() == 1 { "" } else { "s" }));
            ui.add_space(10.0);
            add = ui::pill(ui, Some(Icon::Plus), "Add a music video...", true).clicked();
        });
        if add { self.pick_video(); }
        ui.label(egui::RichText::new("Pick a video file, then the song it belongs to. It's copied into the card's Videos folder so it travels with the card. A video already in a Videos folder on the card, named like its song (\"Song.mp4\" or \"Artist - Song.mp4\"), is matched on its own.").color(ui.visuals().weak_text_color()));
        if self.clips.is_empty() {
            ui.add_space(12.0);
            ui.label("No music videos yet.");
            return;
        }
        let mut play = None;
        let mut remove = None;
        let mut show = None;
        let mut sound = None;
        egui::ScrollArea::vertical().id_source("videos").auto_shrink(false).show_rows(ui, 64.0, self.clips.len(), |ui, range| {
            for n in range {
                let clip = &self.clips[n];
                let (artist, path) = (clip.artist.clone(), clip.path.clone());
                let song_key = clip.key.clone();
                let title = nfc(&clip.file_stem());
                let linked = song_key.as_ref().and_then(|k| self.songs.iter().find(|s| &s.key == k)).map(|s| s.name.clone());
                let second = match (&linked, artist.is_empty()) {
                    (Some(song), _) => format!("Music video for {song}"),
                    (None, false) => artist,
                    (None, true) => "Not linked to a song yet".to_string(),
                };
                let confirming = self.removing.as_deref() == Some(clip.path.as_str());
                ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 58.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let (tile, hit) = ui.allocate_exact_size(egui::vec2(48.0, 48.0), egui::Sense::click());
                    ui.painter().rect_filled(tile, 10.0, ui.visuals().strong_text_color().gamma_multiply(0.08));
                    ui::paint(ui.painter(), tile.shrink(13.0), Icon::Film, ui.visuals().strong_text_color());
                    if hit.on_hover_text("Play the video").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() { play = Some(path.clone()); }
                    ui.add_space(4.0);
                    let room = (ui.available_width() - if confirming { 260.0 } else { 420.0 }).max(120.0);
                    if ui::song_title(ui, room, 48.0, &title, &second, false).clicked() { play = Some(path.clone()); }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if confirming {
                            if ui::pill(ui, None, "Keep it", false).clicked() { self.removing = None; }
                            if ui::pill(ui, Some(Icon::Close), "Delete the file", true).clicked() { remove = Some((path.clone(), clip.file.clone())); }
                        } else {
                            if ui::icon_button(ui, Icon::Close, 32.0, false).on_hover_text("Delete the video from the card").clicked() { self.removing = Some(clip.path.clone()); }
                            if song_key.is_none() {
                                ui.add_space(32.0 + ui.spacing().item_spacing.x);
                            } else if ui::icon_button(ui, Icon::Link, 32.0, false).on_hover_text("Open its song").clicked() { show = song_key.clone(); }
                            if ui::pill(ui, Some(Icon::Volume), "Sound only", false).on_hover_text("Play just the song, without the picture").clicked() { sound = Some(path.clone()); }
                            if ui::pill(ui, Some(Icon::Play), "Play", true).clicked() { play = Some(path.clone()); }
                        }
                    });
                });
            }
        });
        if let Some(i) = show.and_then(|k| self.songs.iter().position(|s| s.key == k)) { self.show_song(i); }
        if let Some((path, file)) = remove { self.removing = None; self.remove_clip(&path, &file); }
        if let Some(path) = play { self.play_clip(&path); }
        if let Some(path) = sound {
            self.play_clip(&path);
            if let Some(v) = self.video.as_mut() { v.sound_only(); }
        }
    }

    // plays a video, by where it sits inside the card
    fn play_clip(&mut self, path: &str) {
        let path = self.root.join(path);
        if !path.is_file() {
            self.status = "That video file isn't on the card anymore.".into();
            return;
        }
        self.start_video(path);
    }

    // deletes a video from the card, and forgets the song it belonged to
    fn remove_clip(&mut self, path: &str, file: &str) {
        let _ = fs::remove_file(self.root.join(path));
        self.videos.retain(|_, name| name != file);
        self.clips = self.find_clips();
        self.save_videos();
        self.status = "Music video removed".into();
    }

    // holding rewind or fast forward: a tap skips 5s, holding speeds up the longer you hold
    fn scan_step(&mut self, ctx: &egui::Context, dir: Option<f32>, from_key: bool) {
        let Some(dir) = dir else { self.scan = None; return };
        let now = Instant::now();
        let (start, last) = match self.scan {
            Some(s) => s,
            None => {
                self.scanned = false;
                if from_key { self.skip(5.0 * dir); }
                (now, now)
            }
        };
        ctx.request_repaint();
        let held = now.duration_since(start).as_secs_f32();
        if held < 0.4 || now.duration_since(last) < Duration::from_millis(80) {
            self.scan = Some((start, last));
            return;
        }
        // starts at 10 seconds per second and builds up to 60
        let speed = (10.0 + (held - 0.4) * 20.0).min(60.0);
        self.skip(dir * speed * now.duration_since(last).as_secs_f32());
        self.scanned = true;
        self.scan = Some((start, now));
    }

    // like YouTube: 0 jumps to the start, 5 to the middle, 9 to 90% of the song
    fn seek_to(&mut self, fraction: f32) {
        if self.sink.is_none() { return; }
        let total = if self.seek_len > 0.0 { self.seek_len } else { self.length };
        let from = self.heard();
        // never aim at the very last second
        let to = (total * fraction).min((total - 1.0).max(0.0));
        if self.jump_to(to).is_err() {
            self.status = "This file type can't skip around.".into();
        } else {
            self.last_seek = Some((Instant::now(), to, from));
        }
    }

    fn play_pause(&mut self) {
        // while a video is open, Space and the media keys control it
        if let Some(video) = &self.video { return video.toggle(); }
        if let Some(s) = &self.sink {
            if s.is_paused() { s.play(); } else { s.pause(); self.save_last(); }
            return;
        }
        if let Some(i) = self.now {
            let at = self.resume.take();
            if self.play(i) {
                if let Some(at) = at {
                    if self.seek_heard(at).is_err() { self.status = "This file type can't skip around.".into(); }
                }
            }
        } else {
            self.queue = self.visible();
            if let Some(&i) = self.queue.first() { self.play(i); }
        }
    }

    // progress bar: drag or click it to jump around the song
    fn progress(&mut self, ui: &mut egui::Ui) {
        let time = |s: f32| format!("{}:{:02}", s as u32 / 60, s as u32 % 60);
        let total = if self.seek_len > 0.0 { self.seek_len } else { self.length };
        let mut pos = (if self.sink.is_some() { self.heard() } else { self.resume.unwrap_or(0.0) }).min(total);
        // the bar has a colour and a thickness of its own, set in the colours window
        let [r, g, b] = self.look.bar;
        let bar_colour = if self.look.bar == Look::default().bar { ui.visuals().selection.bg_fill } else { egui::Color32::from_rgb(r, g, b) };
        ui.horizontal(|ui| {
            let full = ui.available_width();
            let label_w = 44.0;
            ui.add_sized([label_w, 18.0], egui::Label::new(egui::RichText::new(time(pos)).size(12.5).color(ui.visuals().weak_text_color())));
            ui.spacing_mut().slider_width = (full - 2.0 * label_w - 2.0 * ui.spacing().item_spacing.x).max(100.0);
            ui::slim_slider(ui, self.look.bar_height);
            // the filled part of a slider is drawn in the selection colour
            ui.visuals_mut().selection.bg_fill = bar_colour;
            let bar = egui::Slider::new(&mut pos, 0.0..=total.max(1.0)).show_value(false).trailing_fill(true);
            let live = self.sink.is_some();
            let knob = ui.add(bar);
            // while held still, replay one second from that spot instead of jumping every frame
            let held = live && knob.is_pointer_button_down_on();
            let jump = if held {
                self.scrub.map_or(true, |(spot, since)| (pos - spot).abs() > 0.5 || since.elapsed() >= Duration::from_secs(1))
            } else {
                live && knob.changed() && self.scrub.is_none()
            };
            if jump {
                if self.jump_to(pos).is_err() {
                    self.status = "This file type can't skip around.".into();
                }
            }
            if !held {
                self.scrub = None;
            } else if jump {
                self.scrub = Some((pos, Instant::now()));
            }
            ui.add_sized([label_w, 18.0], egui::Label::new(egui::RichText::new(time(total)).size(12.5).color(ui.visuals().weak_text_color())));
        });
    }

    fn visible(&self) -> Vec<usize> {
        let q = self.search.to_lowercase();
        let mut list: Vec<usize> = (0..self.songs.len()).filter(|&i| {
            let s = &self.songs[i];
            let in_view = match &self.view {
                View::All | View::Albums | View::Artists | View::Wrapped(_) | View::Suggestions | View::Videos | View::Visualizer | View::Watch | View::Dj => true,
                View::Podcasts => self.is_podcast(&s.key),
                View::Missing => s.missing != 0,
                View::Artist(a) => s.artists.contains(a),
                View::Album(a) => &s.album == a,
                View::Liked => self.liked.contains(&s.key),
                View::Folder(f) => &s.folder == f,
                View::Recent => self.recent.contains(&s.key),
                View::RecentAlbums => true,
                View::Most => self.plays(&s.key) > 0,
                View::Playlist(p) => self.playlists.get(p).is_some_and(|l| l.contains(&s.key)),
            };
            in_view
                && (q.is_empty() || [&s.name, &s.artist, &s.album.0, &s.key].iter().any(|t| t.to_lowercase().contains(&q)))
                && (self.filter.is_empty() || self.label_ok(&format!("song\t{}", s.key)))
        }).collect();
        if self.view == View::Suggestions {
            // the suggestions are already in their own order, and there are only a few
            return self.suggestions.iter().map(|(i, _)| *i).filter(|i| list.contains(i)).collect();
        }
        if matches!(self.view, View::Album(_)) {
            list.sort_by_key(|&i| self.rank(i));
        }
        if matches!(self.view, View::Artist(_)) {
            list.sort_by_key(|&i| (&self.songs[i].album, self.rank(i)));
        }
        if self.view == View::Recent {
            list.sort_by_key(|&i| self.recent.iter().position(|k| k == &self.songs[i].key));
        }
        if self.view == View::Most {
            list.sort_by_key(|&i| std::cmp::Reverse(self.plays(&self.songs[i].key)));
            list.truncate(50);
        }
        if let View::Playlist(p) = &self.view {
            list.sort_by_key(|&i| self.playlists.get(p).and_then(|l| l.iter().position(|k| k == &self.songs[i].key)));
        }
        list
    }

    // every album with its artist and song count, in alphabetical order
    fn albums(&self) -> Vec<(AlbumId, String, usize)> {
        let mut map: BTreeMap<&AlbumId, (&str, usize)> = BTreeMap::new();
        for s in &self.songs {
            let entry = map.entry(&s.album).or_insert((&s.artist, 0));
            if entry.0 != s.artist { entry.0 = "Various artists"; }
            entry.1 += 1;
        }
        let q = self.search.to_lowercase();
        // albums with at least one song by the chosen artist, guest spots included
        let wanted = self.album_artist.trim().to_lowercase();
        let by_artist: HashSet<&AlbumId> = self.songs.iter()
            .filter(|s| s.artist.to_lowercase().contains(&wanted))
            .map(|s| &s.album)
            .collect();
        let mut albums: Vec<_> = map.into_iter()
            .filter(|(id, (artist, _))| (id.0.to_lowercase().contains(&q) || artist.to_lowercase().contains(&q)) && (wanted.is_empty() || by_artist.contains(id)) && self.label_ok(&self.album_key(id)))
            .map(|(id, (artist, n))| (id.clone(), artist.to_string(), n))
            .collect();
        albums.sort_by_key(|a| a.0 .0.to_lowercase());
        if self.view == View::RecentAlbums {
            // newest first, going by where the album's last played song sits
            let order: Vec<&AlbumId> = self.recent.iter()
                .filter_map(|key| self.songs.iter().find(|s| &s.key == key).map(|s| &s.album))
                .collect();
            albums.retain(|a| order.contains(&&a.0));
            albums.sort_by_key(|a| order.iter().position(|id| **id == a.0));
        }
        albums
    }

    // the theme you chose, with Spotify's green buttons and roomier rows when that's the one
    // the theme you chose. In the Spotify theme the soft buttons are green (the ones with a
    // background of their own, such as the selected row, are set in `spotify` and left alone)
    fn backdrop(&mut self, ctx: &egui::Context) -> bool {
        let shade = if self.prefs.backdrop == ui::Backdrop::Theme { self.prefs.dim * 0.4 } else { self.prefs.dim };
        let sigma = self.prefs.blur;
        let grey = self.prefs.grey;
        let tone = move |picture: Option<egui::ColorImage>| if grey { picture.map(ui::greyed) } else { picture };
        let looks = ctx.style().visuals.clone();
        let theme_key = format!("theme {} {grey} {:?} {:?}", self.theme, looks.panel_fill, looks.selection.bg_fill);
        let theme = self.theme.clone();
        let theme_picture = move || tone(ui::theme_backdrop(&theme).or_else(|| Some(ui::visuals_backdrop(&looks))));
        let shown = match self.prefs.backdrop.clone() {
            ui::Backdrop::Plain => false,
            ui::Backdrop::Theme => ui::paint_backdrop(ctx, &theme_key, theme_picture, shade),
            ui::Backdrop::Colour(rgb) => ui::paint_backdrop(ctx, &format!("colour {rgb:?} {grey}"), || tone(Some(ui::solid(rgb))), self.prefs.dim * 0.4),
            ui::Backdrop::Picture(path) => ui::paint_backdrop(ctx, &format!("picture {} {sigma} {grey}", path.display()), || tone(fs::read(&path).ok().and_then(|b| ui::blurred(&b, sigma))), shade),
            ui::Backdrop::Cover => match self.now {
                Some(i) => {
                    let (art, path) = (self.songs[i].art, self.songs[i].path.clone());
                    ui::paint_backdrop(ctx, &format!("cover {art} {sigma} {grey}"), || tone(cover_bytes(&path).and_then(|b| ui::blurred(&b, sigma))), shade)
                }
                None => ui::paint_backdrop(ctx, &theme_key, theme_picture, shade),
            },
        };
        ui::set_glass(ctx, shown.then_some(self.prefs.glass));
        shown
    }

    fn save_prefs(&self) {
        let _ = fs::write(prefs_file(), self.prefs.to_text());
    }

    fn accent(&self) -> egui::Color32 {
        if self.theme == glass::NAME { glass::accent() } else { accent_of(self.colours) }
    }

    fn plain_theme(&self, ctx: &egui::Context) {
        let mut look = if self.theme == "Custom" { custom(self.colours) } else { visuals(&self.theme) };
        if self.theme == glass::NAME { look.selection.bg_fill = glass::accent(); }
        if let (Some([r, g, b]), true) = (self.prefs.accent, self.theme != "Custom") {
            look.selection.bg_fill = egui::Color32::from_rgb(r, g, b);
            look.selection.stroke.color = ui::ink_on(look.selection.bg_fill);
        }
        look.selection.stroke.color = ui::ink_on(look.selection.bg_fill);
        for w in [&mut look.widgets.noninteractive, &mut look.widgets.inactive, &mut look.widgets.hovered, &mut look.widgets.active, &mut look.widgets.open] {
            w.rounding = egui::Rounding::same(8.0);
        }
        look.window_rounding = egui::Rounding::same(14.0);
        look.menu_rounding = egui::Rounding::same(10.0);
        ctx.set_visuals(look);
        if self.theme != "Spotify" {
            let mut style = (*ctx.style()).clone();
            ui::studio_spacing(&mut style);
            if style.spacing.item_spacing != ctx.style().spacing.item_spacing || style.spacing.button_padding != ctx.style().spacing.button_padding {
                ctx.set_style(style);
            }
            return;
        }
        if self.theme != "Spotify" { return; }
        let mut style = (*ctx.style()).clone();
        style.visuals.widgets.inactive.weak_bg_fill = spotify_green().linear_multiply(0.22);
        style.visuals.widgets.hovered.weak_bg_fill = spotify_green().linear_multiply(0.35);
        style.visuals.widgets.active.weak_bg_fill = spotify_green().linear_multiply(0.5);
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        ctx.set_style(style);
    }

    // the list of songs, with the buttons on each row and dragging to reorder
    fn song_rows(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, list: Vec<usize>) {
        self.song_rows_inner(ui, ctx, list, true)
    }

    // the same rows, without a scroll area of their own (the suggestions page already has one)
    fn song_rows_inline(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, list: Vec<usize>) {
        self.song_rows_inner(ui, ctx, list, false)
    }

    fn song_rows_inner(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, list: Vec<usize>, scrolling: bool) {
        let (mut add, mut remove, mut moved) = (None, None, None);
        let sortable = matches!(self.view, View::Album(_) | View::Playlist(_)) && self.search.is_empty();
        let (mut clicked, mut like) = (None, None);
        let mut pause_now = false;
        let mut video_action: Option<(usize, VideoAction)> = None;
        let mut edit_song = None;
        // show_rows only draws what is on screen, so big cards stay smooth
        let height = 46.0;
        let area = egui::ScrollArea::vertical().auto_shrink(false);
        let mut rows = |ui: &mut egui::Ui, range: std::ops::Range<usize>| {
            let mut edges = Vec::new(); // where each row sits, for dropping
            for row in range {
                let i = list[row];
                let art = self.texture(ctx, self.songs[i].art);
                let line = ui.horizontal(|ui| {
                    ui.set_height(height);
                    // hold this handle and drag the song to its new place
                    if sortable {
                        ui.dnd_drag_source(egui::Id::new(("drag", i)), row, |ui| {
                            let (spot, _) = ui.allocate_exact_size(egui::vec2(24.0, height), egui::Sense::hover());
                            ui::paint(ui.painter(), egui::Rect::from_center_size(spot.center(), egui::vec2(16.0, 16.0)), Icon::Grip, ui.visuals().weak_text_color());
                        });
                    }
                    // albums use the track number from the file, other lists count down the page
                    let track = self.songs[i].order.1;
                    let number = if matches!(self.view, View::Album(_)) && track > 0 && !self.positions.contains_key(&self.songs[i].key) { track as usize } else { row + 1 };
                    let ink = if self.now == Some(i) { ui.visuals().selection.bg_fill } else { ui.visuals().weak_text_color() };
                    ui.add_sized([28.0, height], egui::Label::new(egui::RichText::new(number.to_string()).color(ink)));
                    let this_playing = self.now == Some(i) && self.sink.as_ref().is_some_and(|s| !s.is_paused());
                    if ui::icon_button(ui, if this_playing { Icon::Pause } else { Icon::Play }, 32.0, self.now == Some(i))
                        .on_hover_text(if this_playing { "Pause" } else { "Play" }).clicked() {
                        if self.now == Some(i) { pause_now = true; } else { clicked = Some(i); }
                    }
                    match &art {
                        Some(t) => { ui.add(egui::Image::new(egui::load::SizedTexture::new(t.id(), egui::vec2(height, height))).rounding(8.0)); }
                        None => { ui.add_sized([height, height], egui::Label::new("♪")); }
                    }
                    let song_key = format!("song\t{}", self.songs[i].key);
                    let plays = if self.view == View::Most { format!("  ·  {} plays", self.plays(&self.songs[i].key)) } else { String::new() };
                    let genre = self.genres.get(&song_key).or_else(|| self.genres.get(&self.album_key(&self.songs[i].album)))
                        .map_or(String::new(), |g| format!("  ·  {g}"));
                    let arrows = sortable && ui.available_width() > 560.0;
                    let actions = if arrows { 290.0 } else { 210.0 } + if self.labels.contains_key(&song_key) { 48.0 } else { 0.0 };
                    let room = (ui.available_width() - actions).max(120.0);
                    let subtitle = format!("{}{genre}{plays}", self.songs[i].artist);
                    if ui::song_title(ui, room, height, &self.songs[i].name, &subtitle, self.now == Some(i)).clicked() { clicked = Some(i); }
                    ui::quiet_buttons(ui);
                    if let Some(l) = self.labels.get(&song_key) {
                        badge(ui, l);
                    }
                    if self.videos.contains_key(&self.songs[i].key) {
                        if ui::icon_button(ui, Icon::Film, 32.0, false).on_hover_text("Play music video").clicked() { video_action = Some((i, VideoAction::Watch)); }
                    } else {
                        ui.add_space(40.0);
                    }
                    let liked = self.liked.contains(&self.songs[i].key);
                    if ui::icon_button(ui, if liked { Icon::HeartFill } else { Icon::Heart }, 32.0, liked).on_hover_text(if liked { "Liked" } else { "Like" }).clicked() { like = Some(i); }
                    if arrows {
                        if ui::icon_button(ui, Icon::ChevronUp, 32.0, false).on_hover_text("Move up").clicked() { moved = Some((row, row.saturating_sub(1))); }
                        if ui::icon_button(ui, Icon::ChevronDown, 32.0, false).on_hover_text("Move down").clicked() { moved = Some((row, row + 1)); }
                    }
                    ui.menu_button(egui::RichText::new("+").size(20.0), |ui| {
                        if self.playlists.is_empty() { ui.label("Create a playlist first"); }
                        for name in self.playlist_names() {
                            if ui.button(format!("Add to {name}")).clicked() {
                                add = Some((name.clone(), i));
                                ui.close_menu();
                            }
                        }
                        if let View::Playlist(p) = &self.view {
                            if ui.button("Remove from this playlist").clicked() {
                                remove = Some((p.clone(), i));
                                ui.close_menu();
                            }
                        }
                    }).response.on_hover_text("Add to a playlist");
                    ui.menu_button(egui::RichText::new("•••").size(15.0), |ui| {
                        if ui.button("Edit details...").on_hover_text("Title, artist, album and cover, written into the song's file").clicked() { edit_song = Some(i); ui.close_menu(); }
                        ui.separator();
                        self.label_menu(ui, song_key.clone(), false);
                        ui.separator();
                        if fold_row(ui, "Genre", "genre") { self.genre_body(ui, song_key.clone()); }
                        if fold_row(ui, "Move to another album", "move") { self.move_body(ui, i); }
                        if fold_row(ui, "Cover", "cover") { self.cover_body(ui, i); }
                        ui.separator();
                        if self.videos.contains_key(&self.songs[i].key) {
                            if ui.button("Watch music video").clicked() { video_action = Some((i, VideoAction::Watch)); ui.close_menu(); }
                            if ui.button("Remove music video").clicked() { video_action = Some((i, VideoAction::Remove)); ui.close_menu(); }
                        } else if ui.button("Add music video...").clicked() {
                            video_action = Some((i, VideoAction::Import));
                            ui.close_menu();
                        }
                        ui.separator();
                        let podcast = self.labels.get(&song_key).is_some_and(|l| l.contains('P'));
                        if ui.add(egui::SelectableLabel::new(podcast, "Podcast")).on_hover_text("Mark this as a podcast, for an episode rather than a song").clicked() {
                            self.toggle_podcast(&song_key);
                            ui.close_menu();
                        }
                    });
                }).response;
                if let Some((g, since, scrolled)) = self.glow {
                    if g == i {
                        let t = since.elapsed().as_secs_f32();
                        if !scrolled {
                            ui.scroll_to_rect(line.rect, Some(egui::Align::Center));
                            if let Some(glow) = &mut self.glow { glow.2 = true; }
                        }
                        if t < 3.0 {
                            let fade = 1.0 - t / 3.0;
                            let pulse = 0.65 + 0.35 * (t * 7.0).sin();
                            let accent = ui.visuals().selection.bg_fill;
                            ui.painter().rect_filled(line.rect.expand(3.0), 8.0, accent.linear_multiply(0.45 * fade * pulse));
                            ui.painter().rect_stroke(line.rect.expand(3.0), 8.0, egui::Stroke::new(2.0_f32, accent.linear_multiply(fade)));
                            ui.ctx().request_repaint();
                        }
                    }
                }
                edges.push(line.rect);
            }
            if !sortable { return; }
            let Some(from) = egui::DragAndDrop::payload::<usize>(ui.ctx()).map(|p| *p) else { return };
            let Some(pointer) = ui.input(|i| i.pointer.interact_pos()) else { return };
            let view = ui.clip_rect();
            if !view.x_range().contains(pointer.x) { return; }
            // near the top or bottom of the list, scroll while holding the song
            let speed = 600.0 * ui.input(|i| i.stable_dt).min(0.05);
            if pointer.y < view.top() + 50.0 { ui.scroll_with_delta(egui::vec2(0.0, speed)); }
            if pointer.y > view.bottom() - 50.0 { ui.scroll_with_delta(egui::vec2(0.0, -speed)); }
            ui.ctx().request_repaint();
            // above the first row means the very top, below the last means the end
            let y = pointer.y.clamp(view.top(), view.bottom());
            let Some(to) = edges.iter().position(|e| y <= e.bottom()).or(edges.len().checked_sub(1)) else { return };
            let line = if from < to { edges[to].bottom() } else { edges[to].top() };
            ui.painter().hline(edges[to].x_range(), line, ui.visuals().selection.stroke);
            if ui.input(|i| i.pointer.any_released()) {
                egui::DragAndDrop::clear_payload(ui.ctx());
                moved = Some((from, to));
            }
        };
        // every row stays loaded while sorting, so a dragged song isn't lost when scrolled away
        if !scrolling {
            // the page around it already scrolls, so all the rows go in at once
            rows(ui, 0..list.len());
        } else if sortable {
            area.show(ui, |ui| rows(ui, 0..list.len()));
        } else {
            area.show_rows(ui, height, list.len(), rows);
        }
        if let Some(i) = like { self.toggle_like(i); }
        if let Some(i) = edit_song { self.edit_song(i); }
        match video_action {
            Some((i, VideoAction::Import)) => self.import_video(i),
            Some((i, VideoAction::Watch)) => self.watch_video(i),
            Some((i, VideoAction::Remove)) => self.remove_video(i),
            None => {}
        }
        if let Some((from, to)) = moved { self.move_song(from, to); }
        if let Some((name, i)) = add {
            let key = self.songs[i].key.clone();
            let songs = self.playlists.entry(name).or_default();
            if !songs.contains(&key) { songs.push(key); }
            self.save_playlists();
        }
        if let Some((name, i)) = remove {
            let key = &self.songs[i].key;
            if let Some(songs) = self.playlists.get_mut(&name) { songs.retain(|k| k != key); }
            self.save_playlists();
        }
        if pause_now { self.play_pause(); }
        if let Some(i) = clicked {
            self.queue = list;
            self.play(i);
        }
    }
}

impl eframe::App for App {
    // see-through only when there is real glass behind the window to show
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        if self.theme == glass::NAME && glass::installed() { [0.0; 4] } else { [0.07, 0.08, 0.11, 1.0] }
    }

    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) { self.save_last(); self.own_flush(); }

    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.finish_load();
        self.dj_loop();
        if self.sink.as_ref().is_some_and(|s| s.empty()) {
            // a number-key jump that made the song end at once ran past the real end of the file
            let overshot = self.last_seek.filter(|(when, to, _)| when.elapsed() < Duration::from_millis(1500) && self.length - to > 3.0);
            match (self.now, overshot) {
                // go back to where it was, and remember the song is shorter than it looked
                (Some(i), Some((_, to, from))) => {
                    self.last_seek = None;
                    if self.play(i) {
                        self.seek_len = to;
                        if self.seek_heard(from).is_err() { self.status = "This file type can't skip around.".into(); }
                        self.status = "Couldn't jump that far in this song, so it went back.".into();
                    }
                }
                // a lone song repeats by itself; with more songs, Repeat decides
                (Some(i), _) if self.queue.len() <= 1 || self.repeat => { self.play(i); }
                _ if self.queue.len() <= 1 => self.sink = None,
                _ => self.step(true),
            }
        }

        self.check_card();
        self.watch_card();
        // Cmd+R (Ctrl+R on Windows and Linux) reloads the card
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::R)) { self.refresh(); }
        // pinch on the trackpad to zoom; Command + / - / 0 is handled by egui itself
        let pinch = ctx.input(|i| i.zoom_delta());
        if pinch != 1.0 {
            ctx.set_zoom_factor((ctx.zoom_factor() * pinch).clamp(0.5, 3.0));
        }
        // remember the size for next time, once the fingers or keys are let go
        let zoom = ctx.zoom_factor();
        let saved = egui::Id::new("saved_zoom");
        if pinch == 1.0 && ctx.data(|d| d.get_temp::<f32>(saved)) != Some(zoom) {
            let _ = fs::write(zoom_file(), zoom.to_string());
            ctx.data_mut(|d| d.insert_temp(saved, zoom));
        }
        self.plain_theme(ctx);
        let mut changed = false;
        // the accent as it was, so a progress bar wearing it can follow it
        let accent_before = self.colours[3];
        self.spotify_done();
        self.spotify_window(ctx);
        let mut pick_picture = false;
        let mut open = self.show_colours;
        let (mut sign_in, mut link_list, mut add_video, mut review_tags) = (false, None, false, false);
        if open && self.settings_tab == 2 && self.ffmpeg_at.is_none() { self.ffmpeg_at = Some(video::ffmpeg_found()); }
        ui::dialog(ctx, "Settings", &mut open, 470.0, |ui| {
            let mut prefs_changed = false;
            let heading = |ui: &mut egui::Ui, text: &str| { ui.add_space(4.0); ui.label(egui::RichText::new(text).font(ui::strong(13.5)).color(ui.visuals().strong_text_color())); };
            let note = |ui: &mut egui::Ui, text: &str| { ui.label(egui::RichText::new(text).color(ui.visuals().weak_text_color())); };
            ui.horizontal(|ui| {
                for (n, name) in ["Appearance", "Spotify", "Music videos", "Tags"].into_iter().enumerate() {
                    if ui.selectable_label(self.settings_tab == n, name).clicked() { self.settings_tab = n; }
                }
            });
            ui.separator();
            if self.settings_tab == 1 {
                let signed_in = self.token.is_some() || load_token().is_some();
                heading(ui, "Account");
                note(ui, if signed_in { "Signed in to Spotify." } else { "Not signed in. Public playlists link without signing in; signing in adds private playlists and more than 50 tracks." });
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.client_id).id(egui::Id::new("settings_spotify_client")).hint_text("Your Spotify app's Client ID").desired_width(250.0));
                    if ui.add_enabled(!self.login_open, egui::Button::new(if signed_in { "Sign in again" } else { "Sign in" })).clicked() { sign_in = true; }
                });
                if self.login_open { ui.horizontal(|ui| { ui.spinner(); ui.label("Waiting for your browser..."); }); }
                note(ui, "Make an app at developer.spotify.com/dashboard, add http://127.0.0.1:8880/callback as its redirect URI, and paste its Client ID here.");
                heading(ui, "Link a playlist");
                note(ui, "A linked playlist gets its Spotify cover, and its tracks are matched to the songs on your card.");
                let names = self.playlist_names();
                if names.is_empty() {
                    note(ui, "Make a playlist first: type a name under Your playlists in the sidebar.");
                }
                for name in names {
                    ui.horizontal(|ui| {
                        ui.label(&name);
                        let linked = self.spotify_links.contains_key(&name);
                        if ui.button(if linked { "Linked: change" } else { "Link..." }).clicked() { link_list = Some(name.clone()); }
                    });
                }
            } else if self.settings_tab == 2 {
                heading(ui, "Adding a music video");
                ui.label("1. Drag a video file onto Cardify, or press Add a music video below, then pick its song.");
                ui.label("2. Or, on any song, open ••• and choose Add music video.");
                ui.label("3. Or put video files in a folder named Videos on the card. A file named like the song, \"Song.mp4\" or \"Artist - Song.mp4\", is matched to it.");
                note(ui, "The first two copy the video into the card's Videos folder, so it travels with the card.");
                ui.add_space(4.0);
                if ui::pill(ui, Some(Icon::Film), "Add a music video...", true).clicked() { add_video = true; }
                heading(ui, "Player");
                match &self.ffmpeg_at {
                    Some(Some(path)) => note(ui, &format!("Videos play with the ffmpeg at {}", path.display())),
                    _ => note(ui, "No ffmpeg was found, so videos can't play. The release packages include one; from source, run ./cardify ffmpeg."),
                }
                note(ui, &format!("{} music videos on this card.", self.clips.len()));
            } else if self.settings_tab == 3 {
                heading(ui, "Song tags");
                let n = self.songs.iter().filter(|s| s.missing != 0).count();
                note(ui, "Most music files carry their title, artist and album inside them. When one doesn't, Cardify uses the file and folder names instead, and the song still plays.");
                if n == 0 { ui.label("Every song on this card has its tags."); } else {
                    ui.label(format!("{n} songs are using their file name for a missing title, artist or album."));
                    if ui::pill(ui, Some(Icon::Check), "Review them", true).clicked() { review_tags = true; }
                }
            }
            if self.settings_tab == 0 {
            heading(ui, "Theme");
            ui.horizontal_wrapped(|ui| {
                for name in THEMES {
                    if ui.selectable_label(self.theme == name, name).clicked() {
                        self.theme = name.into();
                        let _ = fs::write(theme_file(), name);
                    }
                }
            });
            heading(ui, "Accent colour");
            ui.horizontal_wrapped(|ui| {
                if ui.selectable_label(self.prefs.accent.is_none(), "Theme's own").clicked() { self.prefs.accent = None; prefs_changed = true; }
                for (name, rgb) in ui::ACCENTS {
                    let (spot, hit) = ui.allocate_exact_size(egui::vec2(24.0, 24.0), egui::Sense::click());
                    let on = self.prefs.accent == Some(rgb);
                    ui.painter().circle_filled(spot.center(), 10.0, egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
                    if on { ui.painter().circle_stroke(spot.center(), 12.0, egui::Stroke::new(2.0_f32, ui.visuals().strong_text_color())); }
                    if hit.on_hover_text(name).clicked() { self.prefs.accent = Some(rgb); prefs_changed = true; }
                }
                let mut mine = self.prefs.accent.unwrap_or([52, 222, 150]);
                if ui.color_edit_button_srgb(&mut mine).on_hover_text("Any colour").changed() { self.prefs.accent = Some(mine); prefs_changed = true; }
            });
            heading(ui, "Background");
            ui.horizontal_wrapped(|ui| {
                for (choice, label) in [(ui::Backdrop::Theme, "Theme gradient"), (ui::Backdrop::Cover, "Album art"), (ui::Backdrop::Plain, "None")] {
                    if ui.selectable_label(self.prefs.backdrop == choice, label).clicked() {
                        self.prefs.backdrop = choice;
                        prefs_changed = true;
                    }
                }
                let flat = match self.prefs.backdrop { ui::Backdrop::Colour(rgb) => Some(rgb), _ => None };
                if ui.selectable_label(flat.is_some(), "Colour").on_hover_text("One colour behind the glass").clicked() {
                    self.prefs.backdrop = ui::Backdrop::Colour(flat.unwrap_or([18, 40, 34]));
                    prefs_changed = true;
                }
                let mut rgb = flat.unwrap_or([18, 40, 34]);
                if ui.color_edit_button_srgb(&mut rgb).on_hover_text("Pick the background colour").changed() {
                    self.prefs.backdrop = ui::Backdrop::Colour(rgb);
                    prefs_changed = true;
                }
            });
            prefs_changed |= ui.checkbox(&mut self.prefs.grey, "Black and white").on_hover_text("Shows the background, your pictures and album art in black and white").changed();
            ui.add_space(2.0);
            ui.label(egui::RichText::new("Your pictures").color(ui.visuals().weak_text_color()));
            let mut pictures = backgrounds();
            if let ui::Backdrop::Picture(path) = &self.prefs.backdrop {
                if !pictures.contains(path) { pictures.insert(0, path.clone()); }
            }
            let mut remove = None;
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                for path in &pictures {
                    let texture = self.thumbs.entry(path.clone()).or_insert_with(|| ui::thumbnail(path).map(|t| ui.ctx().load_texture(format!("thumb {}", path.display()), t, egui::TextureOptions::LINEAR)));
                    let (spot, hit) = ui.allocate_exact_size(egui::vec2(72.0, 46.0), egui::Sense::click());
                    let on = self.prefs.backdrop == ui::Backdrop::Picture(path.clone());
                    match texture {
                        Some(t) => {
                            let [w, h] = t.size().map(|n| n as f32);
                            let k = (spot.width() / w).max(spot.height() / h);
                            let (u, v) = (spot.width() / (w * k) / 2.0, spot.height() / (h * k) / 2.0);
                            let uv = egui::Rect::from_min_max(egui::pos2(0.5 - u, 0.5 - v), egui::pos2(0.5 + u, 0.5 + v));
                            egui::Image::new(egui::load::SizedTexture::new(t.id(), spot.size())).uv(uv).rounding(6.0).paint_at(ui, spot);
                        }
                        None => { ui.painter().rect_filled(spot, 6.0, ui.visuals().faint_bg_color); }
                    }
                    let edge = if on { egui::Stroke::new(2.0_f32, ui.visuals().selection.bg_fill) } else if hit.hovered() { egui::Stroke::new(1.0_f32, ui.visuals().strong_text_color()) } else { egui::Stroke::new(1.0_f32, ui.visuals().widgets.noninteractive.bg_stroke.color) };
                    ui.painter().rect_stroke(spot, 6.0, edge);
                    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                    let hit = hit.on_hover_text(format!("{name}\nRight-click to remove"));
                    if hit.clicked() { self.prefs.backdrop = ui::Backdrop::Picture(path.clone()); prefs_changed = true; }
                    hit.context_menu(|ui| { if ui.button("Remove from Cardify").clicked() { remove = Some(path.clone()); ui.close_menu(); } });
                }
                let (spot, hit) = ui.allocate_exact_size(egui::vec2(72.0, 46.0), egui::Sense::click());
                let ink = if hit.hovered() { ui.visuals().strong_text_color() } else { ui.visuals().weak_text_color() };
                ui.painter().rect_stroke(spot, 6.0, egui::Stroke::new(1.0_f32, ink));
                ui::paint(ui.painter(), egui::Rect::from_center_size(spot.center(), egui::vec2(18.0, 18.0)), ui::Icon::Plus, ink);
                if hit.on_hover_text("Upload pictures: any PNG or JPEG, shown blurred behind the glass. Cardify keeps its own copy").clicked() { pick_picture = true; }
            });
            if let Some(path) = remove {
                if path.starts_with(backgrounds_dir()) { let _ = fs::remove_file(&path); }
                self.thumbs.remove(&path);
                if self.prefs.backdrop == ui::Backdrop::Picture(path) { self.prefs.backdrop = ui::Backdrop::Theme; }
                prefs_changed = true;
            }
            egui::Grid::new("glass_settings").num_columns(2).spacing([14.0, 8.0]).show(ui, |ui| {
                ui.label("Glass");
                prefs_changed |= ui.add(egui::Slider::new(&mut self.prefs.glass, 0.15..=0.95).show_value(false))
                    .on_hover_text("How solid the panels are over the background. Left is clearer").changed();
                ui.end_row();
                ui.label("Blur");
                let blurs = matches!(self.prefs.backdrop, ui::Backdrop::Picture(_) | ui::Backdrop::Cover);
                prefs_changed |= ui.add_enabled(blurs, egui::Slider::new(&mut self.prefs.blur, 1.0..=16.0).show_value(false))
                    .on_hover_text("How soft your picture or the album art is behind the glass")
                    .on_disabled_hover_text("Blur softens a picture or the album art. Pick one of those under Background to use it").changed();
                ui.end_row();
                ui.label("Dim");
                prefs_changed |= ui.add(egui::Slider::new(&mut self.prefs.dim, 0.0..=0.85).show_value(false))
                    .on_hover_text("Darkens the background so text stays easy to read").changed();
                ui.end_row();
            });
            heading(ui, "Albums on Home");
            ui.horizontal(|ui| {
                prefs_changed |= ui.selectable_value(&mut self.prefs.carousel, false, "Row").changed();
                prefs_changed |= ui.selectable_value(&mut self.prefs.carousel, true, "Carousel").changed();
            });
            if cfg!(target_os = "linux") {
                heading(ui, "Window");
                if ui.checkbox(&mut self.prefs.desktop_frame, "Use the desktop's title bar").on_hover_text("Shows your desktop's own title bar, with the menus in a row under it").changed() {
                    prefs_changed = true;
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Decorations(self.prefs.desktop_frame));
                }
            }
            if prefs_changed { let _ = fs::write(prefs_file(), self.prefs.to_text()); }
            ui.add_space(6.0);
            egui::CollapsingHeader::new("Custom theme colours and the play button").show(ui, |ui| {
            for (colour, name) in self.colours.iter_mut().zip(["Background", "Highlight and buttons", "Text", "Accent: title, play button, progress bar"]) {
                ui.horizontal(|ui| {
                    changed |= ui.color_edit_button_srgb(colour).changed();
                    ui.label(name);
                });
            }
            ui.separator();
            // the icons on the round button: any character or emoji you like
            let mut icon_changed = false;
            ui.horizontal(|ui| {
                ui.label("Play icon");
                icon_changed |= ui.add(egui::TextEdit::singleline(&mut self.look.play_icon).id(egui::Id::new("play_icon"))
                    .desired_width(46.0).char_limit(4)).changed();
                ui.label("Pause icon");
                icon_changed |= ui.add(egui::TextEdit::singleline(&mut self.look.pause_icon).id(egui::Id::new("pause_icon"))
                    .desired_width(46.0).char_limit(4)).changed();
            });
            ui.horizontal(|ui| {
                ui.label("Progress bar");
                icon_changed |= ui.color_edit_button_srgb(&mut self.look.bar).changed();
                ui.add(egui::DragValue::new(&mut self.look.bar_height).clamp_range(2.0..=24.0).speed(0.5))
                    .on_hover_text("How thick it is");
            });
            if icon_changed { save_look(&self.look); }
            });
            }
        });
        self.show_colours = open;
        if !open { self.ffmpeg_at = None; }
        if sign_in { self.sign_in_spotify(ctx); }
        if let Some(name) = link_list { self.link_for = Some(name); }
        if review_tags {
            if self.untagged.is_none() { self.untagged = Some(self.songs.iter().filter(|s| s.missing != 0).count()); }
            self.view = View::Missing;
            self.show_colours = false;
        }
        if add_video { self.pick_video(); }
        self.video_window(ctx);
        self.drop_window(ctx);
        self.edit_window(ctx);
        if pick_picture {
            if let Some(path) = upload_backgrounds() {
                self.prefs.backdrop = ui::Backdrop::Picture(path);
                self.save_prefs();
            }
        }
        if changed {
            self.theme = "Custom".into();
            let numbers: Vec<String> = self.colours.iter().flatten().map(u8::to_string).collect();
            let _ = fs::write(colour_file(), numbers.join(" "));
            let _ = fs::write(theme_file(), "Custom");
            // a progress bar still wearing the old accent moves with it, unless you picked its own
            let accent = self.colours[3];
            if accent != accent_before && self.look.bar == accent_before {
                self.look.bar = accent;
                save_look(&self.look);
            }
        }
        // Space pauses, unless you're typing; taken before buttons can react to it
        let typing = typing(ctx, &self.fixes);
        if !typing && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Space)) {
            self.play_pause();
        }
        // up and down arrows move the playlist you picked in the list on the left, one place per
        // press (the page you're on when you never picked one); left alone while typing
        if ctx.memory(|m| m.focused().is_none() && !m.any_popup_open()) {
            let names = self.playlist_names();
            let picked = self.side_sel.clone().filter(|n| names.contains(n));
            let target = picked.or(match &self.view { View::Playlist(n) => Some(n.clone()), _ => None });
            if let Some(name) = target {
                if let Some(at) = names.iter().position(|n| n == &name) {
                    let mut to = at;
                    for (key, dir) in [(egui::Key::ArrowUp, -1isize), (egui::Key::ArrowDown, 1)] {
                        let pressed = ctx.input_mut(|i| i.count_and_consume_key(egui::Modifiers::NONE, key));
                        for _ in 0..pressed { to = (to as isize + dir).clamp(0, names.len() as isize - 1) as usize; }
                    }
                    if to != at {
                        self.move_playlist(at, to);
                        self.side_sel = Some(name);
                    }
                }
            }
        }
        // arrow keys: tap to skip 5s, hold to speed through the song
        let mut key_dir = None;
        for (key, dir) in [(egui::Key::ArrowLeft, -1.0), (egui::Key::ArrowRight, 1.0)] {
            if typing { break; }
            while ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key)) {}
            if ctx.input(|i| i.key_down(key)) { key_dir = Some(dir); }
        }
        let mut button_dir = None;
        let digits = [egui::Key::Num0, egui::Key::Num1, egui::Key::Num2, egui::Key::Num3, egui::Key::Num4, egui::Key::Num5, egui::Key::Num6, egui::Key::Num7, egui::Key::Num8, egui::Key::Num9];
        for (n, key) in digits.into_iter().enumerate() {
            if !typing && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key)) {
                self.seek_to(n as f32 / 10.0);
            }
        }
        if self.glow.is_some_and(|(_, t, _)| t.elapsed() > Duration::from_secs(4)) { self.glow = None; }
        self.finish_videos();
        self.handle_media_keys();
        self.track_listening();
        if let Some(v) = self.video.as_mut() { v.tick(ctx, self.volume); }
        if self.video.is_some() && self.video_place == video::Place::Inline && self.view != View::Watch && !self.video_full {
            self.video_place = video::Place::Pip;
        }
        self.video_windows(ctx);
        self.take_drops(ctx);
        if self.vis_windows(ctx) { return; }
        if self.video_full && self.video_place == video::Place::Inline {
            if let Some(v) = self.video.as_mut() {
                let mut ask = None;
                egui::CentralPanel::default().frame(egui::Frame::none().fill(egui::Color32::BLACK)).show(ctx, |ui| { ask = v.view(ui, video::Place::Inline, true); });
                if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { ask = Some(video::Ask::Full); }
                if let Some(ask) = ask { self.video_ask(ctx, ask); }
                return;
            }
            // the video went away (the card was removed, another song played) while full screen
            self.video_full = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
        }
        self.dj_repaint(ctx);
        if self.view != View::Visualizer { self.own_flush(); }
        let mut actions = chrome::native_actions();
        actions.extend(chrome::shortcuts(ctx, typing));
        let own_frame = chrome::uses_own_frame(self.prefs.desktop_frame);
        if own_frame { chrome::resize_edges(ctx); }
        #[cfg(target_os = "android")]
        if let Some(dir) = android::folder_window(ctx) { self.open(dir); }
        chrome::about(ctx, &mut self.show_about);
        glass::font(ctx, self.theme == glass::NAME);
        if self.theme == glass::NAME { glass::install(); }
        let glassy = if self.theme == glass::NAME && glass::installed() {
            ui::set_glass(ctx, Some(self.prefs.glass));
            true
        } else {
            self.backdrop(ctx)
        };
        let ground = if glassy { egui::Color32::TRANSPARENT } else { ctx.style().visuals.panel_fill };
        egui::TopBottomPanel::top("top")
            .frame(egui::Frame::none().fill(ground).inner_margin(egui::Margin { left: 18.0, right: 16.0, top: 12.0, bottom: 4.0 }))
            .show_separator_line(false)
            .show_animated(ctx, !self.mini, |ui| {
            if own_frame { chrome::drag_bar(ui, ui.max_rect()); }
            ui.horizontal(|ui| {
                ui.set_min_height(38.0);
                let mark = ui::brand_mark(ctx);
                ui.add(egui::Image::new(egui::load::SizedTexture::new(mark.id(), egui::vec2(30.0, 26.0))));
                if ctx.screen_rect().width() >= 820.0 { ui.label(egui::RichText::new("Cardify").font(ui::strong(19.0)).color(ui.visuals().strong_text_color())); }
                ui.add_space(8.0);
                if !cfg!(target_os = "macos") {
                    actions.extend(chrome::menu_bar(ui, self.shuffle, self.repeat, ctx.screen_rect().width() < 1240.0));
                    ui.add_space(6.0);
                }
                let field = if ui.visuals().dark_mode { ui.visuals().extreme_bg_color } else { egui::Color32::from_black_alpha(14) };
                egui::Frame::none().fill(field).rounding(19.0).inner_margin(egui::Margin::symmetric(12.0, 7.0)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (spot, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
                        ui::paint(ui.painter(), spot, Icon::Search, ui.visuals().weak_text_color());
                        let right_group = ctx.data(|d| d.get_temp::<f32>(egui::Id::new("top_right_w"))).unwrap_or(if own_frame { 560.0 } else { 430.0 });
                        let room = (ui.available_width() - right_group - 40.0).clamp(60.0, 340.0);
                        ui.add(egui::TextEdit::singleline(&mut self.search).id(egui::Id::new("search")).hint_text("Search songs, artists or albums").frame(false).desired_width(room));
                    });
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.spacing_mut().interact_size.y = 34.0;
                    if own_frame {
                        chrome::caption_buttons(ui);
                        ui.add_space(6.0);
                    }
                    if ui::pill(ui, Some(Icon::Card), "Open card", false).on_hover_text("Open a music card or any music folder").clicked() {
                        self.pick_card();
                    }
                    let shortcut = if cfg!(target_os = "macos") { "Cmd+R" } else { "Ctrl+R" };
                    if self.new_on_card {
                        if ui::pill(ui, Some(Icon::Refresh), "Card changed", true).on_hover_text(format!("Songs were added or removed on the card. Refresh ({shortcut})")).clicked() { self.refresh(); }
                    } else if ui::icon_button(ui, Icon::Refresh, 34.0, false).on_hover_text(format!("Reload the card ({shortcut})")).clicked() {
                        self.refresh();
                    }
                    if ui::icon_button(ui, Icon::Gear, 34.0, self.show_colours && self.settings_tab != 1).on_hover_text("Settings: theme and background, Spotify, music videos and tags").clicked() {
                        self.show_colours = !(self.show_colours && self.settings_tab != 1);
                        if self.settings_tab == 1 { self.settings_tab = 0; }
                    }
                    if ui::icon_button(ui, Icon::Link, 34.0, self.show_colours && self.settings_tab == 1).on_hover_text("Spotify: sign in, and link your playlists").clicked() {
                        self.show_colours = !(self.show_colours && self.settings_tab == 1);
                        self.settings_tab = 1;
                    }
                    ui::quiet_buttons(ui);
                    if ctx.screen_rect().width() >= 900.0 {
                        egui::ComboBox::from_id_source("rating").selected_text(format!("Rating · {}", if self.filter.is_empty() { "All" } else { self.filter.as_str() })).show_ui(ui, |ui| {
                            for (value, text) in [("", "All"), ("E", "Explicit (E)"), ("M", "Mild (M)"), ("C", "Clean (C)"), ("I", "Instrumental (I)"), ("EMC", "Mix (EMC)"), ("EMCI", "Mix (EMCI)")] {
                                ui.selectable_value(&mut self.filter, value.to_string(), text);
                            }
                        });
                    }
                    let used = ui.min_rect().width();
                    ctx.data_mut(|d| d.insert_temp(egui::Id::new("top_right_w"), used));
                });
            });
        });

        let mut mini_toggle = false;
        egui::TopBottomPanel::bottom("player")
            .frame(egui::Frame::none().fill(ground).inner_margin(egui::Margin { left: 8.0, right: 8.0, top: 0.0, bottom: 2.0 }))
            .show_separator_line(false)
            .show(ctx, |ui| {
            if self.mini && own_frame { chrome::drag_bar(ui, ui.max_rect()); }
            ui::glass_panel(ui, ctx, 12.0, |ui| {
            let now_song = self.now;
            let cover_art = now_song.and_then(|i| {
                let art = self.songs[i].art;
                self.texture(ctx, art)
            });
            // three areas laid out by hand: the volume area keeps the room it needs, the buttons stay
            // centred when there's space, and when the window is really narrow the buttons drop to their own row
            let right_w = self.right_w.max(240.0) + 10.0;
            let mid_want = self.controls_w.max(300.0) + 16.0;
            let width = ui.available_width();
            let narrow = width < 130.0 + mid_want + right_w;
            let (full, _) = ui.allocate_exact_size(egui::vec2(width, if narrow { 152.0 } else { 80.0 }), egui::Sense::hover());
            let at = |x: f32, y: f32, w: f32, h: f32| egui::Rect::from_min_size(full.min + egui::vec2(x, y), egui::vec2(w, h));
            let rects = if narrow {
                [at(0.0, 0.0, (width - right_w).max(100.0), 72.0), at(0.0, 74.0, width, 78.0), at(width - right_w, 0.0, right_w, 72.0)]
            } else if width >= 2.0 * right_w.max(260.0) + mid_want {
                let side = right_w.max(260.0);
                [at(0.0, 0.0, side, 80.0), at(side, 0.0, width - 2.0 * side, 80.0), at(width - side, 0.0, side, 80.0)]
            } else {
                let mut left_w = ((width - mid_want) / 2.0).max(130.0);
                if left_w + mid_want + right_w > width { left_w = (width - mid_want - right_w).max(130.0); }
                let mid_w = (width - left_w - right_w).max(200.0);
                [at(0.0, 0.0, left_w, 80.0), at(left_w, 0.0, mid_w, 80.0), at(width - right_w, 0.0, right_w, 80.0)]
            };
            let mut cols = [
                ui.child_ui(rects[0], egui::Layout::top_down(egui::Align::Min)),
                ui.child_ui(rects[1], egui::Layout::top_down(egui::Align::Min)),
                ui.child_ui(rects[2], egui::Layout::top_down(egui::Align::Min)),
            ];
            {
                // left: what's playing. Click the cover for the album, the name for the song, an artist for all their songs
                let left_w = rects[0].width();
                cols[0].add_space(((rects[0].height() - 56.0) / 2.0).max(0.0));
                cols[0].allocate_ui_with_layout(egui::vec2(left_w, 56.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let Some(i) = now_song else {
                        let mark = ui::brand_mark(ctx);
                        ui.add_sized([56.0, 56.0], egui::Image::new(egui::load::SizedTexture::new(mark.id(), egui::vec2(52.0, 45.0))));
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(egui::RichText::new("Nothing playing").font(ui::strong(15.0)).color(ui.visuals().strong_text_color()));
                            ui.label(egui::RichText::new(&self.status).color(ui.visuals().weak_text_color()));
                        });
                        return;
                    };
                    let size = egui::vec2(56.0, 56.0);
                    let cover = match &cover_art {
                        Some(t) => ui.add(egui::ImageButton::new(egui::Image::new(egui::load::SizedTexture::new(t.id(), size)).rounding(10.0)).frame(false)),
                        None => ui.add_sized(size, egui::Button::new("♪").rounding(10.0)),
                    };
                    if cover.on_hover_text("Open album").clicked() {
                        self.search.clear();
                        self.view = View::Album(self.songs[i].album.clone());
                    }
                    let liked = self.liked.contains(&self.songs[i].key);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        // a long title or a long list of artists scrolls instead of being cut off
                        let needed = ui.fonts(|f| {
                            let title = f.layout_no_wrap(self.songs[i].name.clone(), ui::strong(15.0), egui::Color32::WHITE).size().x;
                            let by = f.layout_no_wrap(self.songs[i].artists.join(", "), egui::FontId::proportional(14.0), egui::Color32::WHITE).size().x;
                            title.max(by) + 8.0
                        });
                        let room = needed.min((ui.available_width() - 44.0).max(60.0));
                        let song_id = egui::Id::new(("now_playing", i, self.songs[i].key.clone()));
                        marquee(ui, song_id.with("title"), room, |ui| {
                            let title = egui::RichText::new(&self.songs[i].name).font(ui::strong(15.0));
                            if ui.link(title).on_hover_text("Show this song in its album").clicked() { self.show_song(i); }
                        });
                        marquee(ui, song_id.with("artists"), room, |ui| {
                            let artists = self.songs[i].artists.clone();
                            for (n, name) in artists.iter().enumerate() {
                                if n > 0 { ui.label(", "); }
                                let shown = if name.is_empty() { "Unknown artist" } else { name.as_str() };
                                if ui.link(egui::RichText::new(shown).color(ui.visuals().text_color())).on_hover_text("Show all songs by this artist").clicked() {
                                    self.search.clear();
                                    self.view = View::Artist(name.clone());
                                }
                            }
                        });
                    });
                    ui.vertical(|ui| {
                        let heart = if liked { Icon::HeartFill } else { Icon::Heart };
                        if ui::icon_button(ui, heart, 32.0, liked).on_hover_text(if liked { "Liked" } else { "Like this song" }).clicked() { self.toggle_like(i); }
                    });
                });

                // middle: buttons, with the progress bar under them
                cols[1].vertical_centered(|ui| {
                    ui.add_space(7.0);
                    let songs = if self.now.is_some() { self.queue.len() } else { self.visible().len() };
                    ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 44.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.add_space(((ui.available_width() - self.controls_w) / 2.0).max(0.0));
                        let x0 = ui.cursor().left();
                        ui.spacing_mut().item_spacing.x = 6.0;
                        if songs > 1 && ui::icon_button(ui, Icon::Shuffle, 34.0, self.shuffle).on_hover_text("Shuffle").clicked() { self.shuffle = !self.shuffle; }
                        if ui::icon_button(ui, Icon::Prev, 34.0, false).on_hover_text("Previous").clicked() { self.step(false); }
                        let playing = self.sink.as_ref().is_some_and(|s| !s.is_paused());
                        let back = ui::icon_button(ui, Icon::Back, 34.0, false).on_hover_text("Back 5 seconds. Hold to rewind faster");
                        if back.clicked() && !self.scanned { self.skip(-5.0); }
                        if back.is_pointer_button_down_on() { button_dir = Some(-1.0); }
                        let default = Look::default();
                        let custom = if playing && self.look.pause_icon != default.pause_icon { Some(self.look.pause_icon.as_str()) }
                            else if !playing && self.look.play_icon != default.play_icon { Some(self.look.play_icon.as_str()) } else { None };
                        if ui::play_button(ui, playing, 44.0, custom).on_hover_text(if playing { "Pause" } else { "Play" }).clicked() { self.play_pause(); }
                        let forward = ui::icon_button(ui, Icon::Forward, 34.0, false).on_hover_text("Forward 5 seconds. Hold to fast forward");
                        if forward.clicked() && !self.scanned { self.skip(5.0); }
                        if forward.is_pointer_button_down_on() { button_dir = Some(1.0); }
                        if ui::icon_button(ui, Icon::Next, 34.0, false).on_hover_text("Next").clicked() { self.step(true); }
                        if songs > 1 && ui::icon_button(ui, Icon::Repeat, 34.0, self.repeat).on_hover_text("Repeat").clicked() { self.repeat = !self.repeat; }
                        if ui::icon_button(ui, Icon::Stop, 34.0, false).on_hover_text("Stop").clicked() { self.sink = None; }
                        self.controls_w = ui.cursor().left() - x0;
                    });
                    self.progress(ui);
                    if self.now.is_some_and(|i| self.status != self.songs[i].name) { ui.small(self.status.clone()); }
                });

                // right: volume and speed
                cols[2].vertical(|ui| {
                    ui.add_space(7.0);
                    ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 44.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.add_space((ui.available_width() - self.right_w).max(0.0));
                        let x0 = ui.cursor().left();
                        let (spot, _) = ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::hover());
                        ui::paint(ui.painter(), spot, Icon::Volume, ui.visuals().text_color());
                        let volume = ui.scope(|ui| {
                            ui::slim_slider(ui, 4.0);
                            ui.spacing_mut().slider_width = 110.0;
                            ui.add(egui::Slider::new(&mut self.volume, 0.0..=1.0).show_value(false)).on_hover_text("Volume")
                        }).inner;
                        if volume.changed() {
                            if let Some(s) = &self.sink { s.set_volume(self.volume); }
                        }
                        if (volume.changed() && !volume.dragged()) || volume.drag_stopped() { self.prefs.volume = self.volume; self.save_prefs(); }
                        ui::quiet_buttons(ui);
                        let speed = ui.scope(|ui| {
                            ui::slim_slider(ui, 4.0);
                            ui.spacing_mut().slider_width = 90.0;
                            ui.add(egui::Slider::new(&mut self.speed, 0.25..=5.0).step_by(0.025).show_value(false))
                        }).inner.on_hover_text("Playback speed: 0.25x to 5x");
                        if speed.changed() {
                            if let Some(s) = &self.sink { s.set_speed(self.speed); }
                        }
                        if (speed.changed() && !speed.dragged()) || speed.drag_stopped() { self.save_last(); }
                        let speed_popup = ui.make_persistent_id("speed").with("popup");
                        let first = !ui.ctx().data(|d| d.get_temp::<bool>(speed_popup).unwrap_or(false));
                        egui::ComboBox::from_id_source("speed").width(62.0).height(320.0).selected_text(speed_text(self.speed)).show_ui(ui, |ui| {
                            for k in 0..=190 {
                                let x = (0.25_f64 + k as f64 * 0.025) as f32;
                                let here = (self.speed - x).abs() < 0.0125;
                                let row = ui.selectable_value(&mut self.speed, x, speed_text(x));
                                if first && here { row.scroll_to_me(Some(egui::Align::Center)); }
                                if row.clicked() {
                                    if let Some(s) = &self.sink { s.set_speed(x); }
                                    self.save_last();
                                }
                            }
                        }).response.on_hover_text("Pick a speed from the list, or drag the slider for any other");
                        let popup_open = ui.memory(|m| m.is_popup_open(speed_popup));
                        ui.ctx().data_mut(|d| d.insert_temp(speed_popup, popup_open));
                        let (icon, tip) = if self.mini { (Icon::Expand, "Back to the full window") } else { (Icon::Shrink, "Mini player: just this bar, on top of other windows") };
                        if ui::icon_button(ui, icon, 32.0, self.mini).on_hover_text(tip).clicked() { mini_toggle = true; }
                        self.right_w = ui.cursor().left() - x0;
                    });
                });
            }
            });
        });

        if mini_toggle { self.set_mini(ctx, !self.mini); }
        // let go of the media key = no more events, so scanning stops
        if self.media_hold.is_some_and(|(_, last, _)| last.elapsed() > Duration::from_millis(700)) { self.media_hold = None; }
        let media_dir = self.media_hold.and_then(|(dir, _, held)| held.then_some(dir));
        self.scan_step(ctx, key_dir.or(button_dir).or(media_dir), key_dir.is_some());

        egui::SidePanel::left("folders")
            .frame(egui::Frame::none().fill(ground).inner_margin(egui::Margin { left: 8.0, right: 0.0, top: 0.0, bottom: 0.0 }))
            .show_separator_line(false)
            .default_width(250.0)
            .width_range(200.0..=(ctx.screen_rect().width() * 0.24).clamp(200.0, 340.0))
            .show_animated(ctx, ctx.screen_rect().width() >= 900.0 && !self.mini, |ui| {
            ui::glass_panel(ui, ctx, 10.0, |ui| {
            ui.set_min_height(ui.available_height());
            egui::ScrollArea::vertical().id_source("sidebar").auto_shrink([false, true]).show(ui, |ui| {
                let mut go = None;
                let mut add_card = false;
                // the cards and folders you have added: the open one is first, and each row
                // switches to it; right-click one to open it or to take it off the list
                let cards = self.cards();
                ui::section(ui, "Cards");
                let mut chosen_card: Option<PathBuf> = None;
                let mut forget: Option<PathBuf> = None;
                for path in &cards {
                    let name = path.file_name().map(|n| nfc(&n.to_string_lossy())).filter(|n| !n.is_empty()).unwrap_or_else(|| path.to_string_lossy().into_owned());
                    let open_now = path == &self.root;
                    let here = self.cards_here.get(path).copied().unwrap_or(true);
                    let label = if here { name.clone() } else { format!("{name}  (not connected)") };
                    let row = ui::nav(ui, Icon::Card, &label, open_now);
                    let tip = if open_now { "Open now. Right-click to remove it from the list".to_string() } else { format!("Open {name}\n{}", path.display()) };
                    let row = row.on_hover_text(tip);
                    row.context_menu(|ui| {
                        if ui.button(format!("Open {name}")).clicked() { chosen_card = Some(path.clone()); ui.close_menu(); }
                        if ui.button("Remove from the list").on_hover_text("The music stays where it is").clicked() { forget = Some(path.clone()); ui.close_menu(); }
                    });
                    if row.clicked() && !open_now { chosen_card = Some(path.clone()); }
                }
                if ui::nav(ui, Icon::Plus, "Add a card or folder...", false).on_hover_text("Pick another memory card or music folder; it joins this list").clicked() {
                    add_card = true;
                }
                if let Some(path) = chosen_card { self.open(path); }
                if let Some(path) = forget { self.forget_card(&path); }
                ui::section(ui, "Discover");
                for (view, icon, label) in [(View::All, Icon::Home, "Home"), (View::Suggestions, Icon::Sparkle, "Made For You"), (View::Visualizer, Icon::Wave, "Visualizer"), (View::Dj, Icon::Dj, "DJ mode")] {
                    if ui::nav(ui, icon, label, self.view == view).clicked() { go = Some(view); }
                }
                ui::section(ui, "Library");
                for (view, icon, label) in [
                    (View::Liked, Icon::Heart, "Liked songs"), (View::Recent, Icon::Clock, "Recently played"),
                    (View::RecentAlbums, Icon::Disc, "Recent albums"), (View::Most, Icon::Chart, "Most played"),
                    (View::Albums, Icon::Stack, "Albums"), (View::Artists, Icon::Person, "Artists"),
                ] {
                    if ui::nav(ui, icon, label, self.view == view).clicked() { go = Some(view); }
                }
                let clips = self.clips.len();
                let videos = if clips > 0 { format!("Music videos  {clips}") } else { "Music videos".into() };
                if ui::nav(ui, Icon::Film, &videos, matches!(self.view, View::Videos | View::Watch)).clicked() { go = Some(View::Videos); }
                let episodes = self.songs.iter().filter(|s| self.is_podcast(&s.key)).count();
                let podcasts = if episodes > 0 { format!("Podcasts  {episodes}") } else { "Podcasts".into() };
                if ui::nav_logo(ui, &podcasts, self.view == View::Podcasts).clicked() { go = Some(View::Podcasts); }
                if let Some(n) = self.untagged.or((self.view == View::Missing).then_some(0)) {
                    let (icon, text) = if n == 0 { (Icon::Check, "All songs tagged".to_string()) } else { (Icon::Check, format!("Tags to check  {n}")) };
                    if ui::nav(ui, icon, &text, self.view == View::Missing).clicked() { go = Some(View::Missing); }
                }
                let folders: BTreeSet<&String> = self.songs.iter().map(|s| &s.folder).collect();
                if !folders.is_empty() || !self.past_years.is_empty() { ui::section(ui, "On the card"); }
                for f in folders {
                    let shown = if f.is_empty() { "Card" } else { f.as_str() };
                    if ui::nav(ui, Icon::Folder, shown, self.view == View::Folder(f.clone())).clicked() { go = Some(View::Folder(f.clone())); }
                }
                for &year in &self.past_years {
                    if ui::nav(ui, Icon::Gift, &format!("Wrapped {year}"), self.view == View::Wrapped(year)).clicked() { go = Some(View::Wrapped(year)); }
                }
                if let Some(view) = go { self.view = view; }
                ui::section(ui, "Your playlists");
                // each playlist shows its own icon, or a tile of its initials
                let names = self.playlist_names();
                let mut edges = Vec::new(); // where each playlist row sits, for dropping
                let (mut open, mut start_rename, mut done_rename) = (None, None, None);
                let mut delete = None;
                for (at, name) in names.into_iter().enumerate() {
                    let chosen = self.view == View::Playlist(name.clone());
                    let icon = self.playlist_icon(ctx, &name);
                    let renaming = self.side_rename.as_deref() == Some(name.as_str());
                    let row = ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        // hold this handle and drag the playlist to its new place
                        ui.dnd_drag_source(egui::Id::new(("playlist_handle", &name)), PlaylistDrag(at), |ui| {
                            let (spot, grip) = ui.allocate_exact_size(egui::vec2(16.0, 22.0), egui::Sense::hover());
                            ui::paint(ui.painter(), egui::Rect::from_center_size(spot.center(), egui::vec2(14.0, 14.0)), Icon::Grip, ui.visuals().weak_text_color());
                            grip.on_hover_text("Drag to move this playlist");
                        });
                        match &icon {
                            Some(t) => { ui.add(egui::Image::new(egui::load::SizedTexture::new(t.id(), egui::vec2(22.0, 22.0))).rounding(4.0)); }
                            None => letter_tile(ui, &name, 22.0),
                        }
                        // a playlist is renamed where it sits, in the list
                        let name_row = if renaming {
                            ui.add(egui::TextEdit::singleline(&mut self.side_text).id(egui::Id::new("playlist_rename")).desired_width(150.0))
                        } else {
                            ui.selectable_label(chosen, &name)
                        };
                        // right-click a playlist for its two choices: rename it here, or delete it
                        name_row.context_menu(|ui| {
                            if ui.button("Rename").clicked() { start_rename = Some(name.clone()); ui.close_menu(); }
                            if ui.button("Delete").clicked() { delete = Some(name.clone()); ui.close_menu(); }
                        });
                        name_row
                    });
                    let name_row = row.inner;
                    edges.push(row.response.rect);
                    // typing a new name: Enter or clicking away keeps it, Escape drops it
                    if renaming {
                        if !name_row.has_focus() && !name_row.lost_focus() { name_row.request_focus(); }
                        let (enter, escape) = ctx.input(|i| (i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Escape)));
                        if escape || enter || name_row.lost_focus() {
                            if !escape { done_rename = Some((name.clone(), self.side_text.clone())); }
                            self.side_rename = None;
                        }
                    } else if name_row.clicked() {
                        // a click opens the playlist and remembers it, for the arrow keys
                        open = Some(name.clone());
                    }
                }
                // show where the held playlist would land, and move it when you let go
                if let Some(from) = egui::DragAndDrop::payload::<PlaylistDrag>(ctx).map(|p| p.0) {
                    if let Some(pointer) = ctx.input(|i| i.pointer.interact_pos()) {
                        let view = ui.clip_rect();
                        if view.x_range().contains(pointer.x) && !edges.is_empty() {
                            // near the top or bottom of the list, scroll while holding the playlist
                            let speed = 600.0 * ctx.input(|i| i.stable_dt).min(0.05);
                            if pointer.y < view.top() + 50.0 { ui.scroll_with_delta(egui::vec2(0.0, speed)); }
                            if pointer.y > view.bottom() - 50.0 { ui.scroll_with_delta(egui::vec2(0.0, -speed)); }
                            ctx.request_repaint();
                            let y = pointer.y.clamp(view.top(), view.bottom());
                            let to = edges.iter().position(|e| y <= e.bottom()).unwrap_or(edges.len() - 1);
                            let line = if from < to { edges[to].bottom() } else { edges[to].top() };
                            ui.painter().hline(edges[to].x_range(), line, ui.visuals().selection.stroke);
                            if ctx.input(|i| i.pointer.any_released()) {
                                egui::DragAndDrop::clear_payload(ctx);
                                self.move_playlist(from, to);
                            }
                        }
                    }
                }
                // the list's own menu, and a name just typed
                if let Some(name) = open { self.side_sel = Some(name.clone()); self.view = View::Playlist(name); }
                if let Some(name) = start_rename {
                    self.side_text = name.clone();
                    self.side_rename = Some(name);
                }
                if let Some((old, new)) = done_rename { self.rename_playlist(&old, &new); }
                if let Some(name) = delete { self.delete_playlist(&name); }
                ui.add_space(6.0);
                // Enter is read before the box is drawn: a single-line box drops its focus on Enter
                let entered = ctx.memory(|m| m.has_focus(egui::Id::new("new_playlist"))) && ctx.input(|i| i.key_pressed(egui::Key::Enter));
                let create = ui.horizontal(|ui| {
                    ui.add_space(8.0);
                    ui.add(egui::TextEdit::singleline(&mut self.new_name).id(egui::Id::new("new_playlist")).hint_text("New playlist")
                        .margin(egui::vec2(10.0, 7.0)).desired_width((ui.available_width() - 30.0 - 20.0 - 2.0 * ui.spacing().item_spacing.x).max(80.0)));
                    ui::icon_button(ui, Icon::Plus, 30.0, false).on_hover_text("Create playlist").clicked()
                }).inner;
                if (create || entered) && !self.songs.is_empty() {
                    let name = self.new_name.trim().replace('\t', " ");
                    if !name.is_empty() {
                        self.playlists.entry(name.clone()).or_default();
                        self.side_sel = Some(name.clone());
                        self.view = View::Playlist(name);
                        self.new_name.clear();
                        self.save_playlists();
                    }
                }
                if add_card { self.add_card(); }
            });
            });
        });

        if !self.mini {
            egui::CentralPanel::default()
                .frame(egui::Frame::none().fill(ground).inner_margin(egui::Margin { left: if ctx.screen_rect().width() >= 900.0 { 0.0 } else { 8.0 }, right: 8.0, top: 0.0, bottom: 0.0 }))
                .show(ctx, |ui| {
                ui::glass_panel(ui, ctx, 18.0, |ui| {
                ui.set_min_size(ui.available_size());
                self.main_page(ui, ctx);
                });
            });
        }

        for action in actions { self.act(ctx, action); }
        ctx.request_repaint_after(Duration::from_millis(250));
    }
}

impl App {
    fn act(&mut self, ctx: &egui::Context, action: chrome::Action) {
        use chrome::{Action as A, Page};
        let volume = |app: &mut App, by: f32| {
            app.volume = (app.volume + by).clamp(0.0, 1.0);
            if let Some(s) = &app.sink { s.set_volume(app.volume); }
            app.prefs.volume = app.volume;
            app.save_prefs();
        };
        match action {
            A::OpenCard => self.pick_card(),
            A::Refresh => { self.refresh(); }
            A::Appearance => self.show_colours = true,
            A::NewPlaylist => ctx.memory_mut(|m| m.request_focus(egui::Id::new("new_playlist"))),
            A::PlayPause => self.play_pause(),
            A::Stop => self.sink = None,
            A::Next => self.step(true),
            A::Previous => self.step(false),
            A::Forward => self.skip(5.0),
            A::Back => self.skip(-5.0),
            A::Shuffle => self.shuffle = !self.shuffle,
            A::Repeat => self.repeat = !self.repeat,
            A::VolumeUp => volume(self, 0.1),
            A::VolumeDown => volume(self, -0.1),
            A::Go(page) => {
                self.search.clear();
                self.view = match page {
                    Page::Home => View::All, Page::ForYou => View::Suggestions, Page::Visualizer => View::Visualizer,
                    Page::Liked => View::Liked, Page::Recent => View::Recent, Page::Albums => View::Albums,
                    Page::Artists => View::Artists, Page::Videos => View::Videos, Page::Podcasts => View::Podcasts, Page::Dj => View::Dj,
                };
            }
            A::About => self.show_about = true,
            A::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            A::Minimize => ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true)),
            A::Zoom => {
                let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
            }
            A::Fullscreen => {
                let full = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!full));
            }
            A::Mini => self.set_mini(ctx, !self.mini),
        }
    }

    fn set_mini(&mut self, ctx: &egui::Context, on: bool) {
        self.mini = on;
        if on {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(egui::vec2(640.0, 124.0)));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(1000.0, 124.0)));
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(egui::WindowLevel::AlwaysOnTop));
        } else {
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(egui::WindowLevel::Normal));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(1280.0, 820.0)));
            ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(egui::vec2(980.0, 640.0)));
        }
    }

    fn play_list(&mut self, list: Vec<usize>, shuffled: bool) {
        if list.is_empty() { return; }
        let n = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.subsec_nanos()) as usize;
        let first = if shuffled { list[n / 1000 % list.len()] } else { list[0] };
        self.shuffle = shuffled;
        self.queue = list;
        self.play(first);
    }

    // DJ mode: the song's own timeline, with its timestamps and repeating parts on it, and buttons
    // that mark A and B where the playhead is, so a part can be found by ear and typed from the clock
    fn dj_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let Some(i) = self.dj_song() else {
            ui.heading("DJ mode");
            ui.label(egui::RichText::new("Open a card first, then play a song to mark its parts.").color(ui.visuals().weak_text_color()));
            return;
        };
        let key = self.songs[i].key.clone();
        self.dj_bind(&key);
        let (name, artist, art) = (self.songs[i].name.clone(), self.songs[i].artists.join(", "), self.songs[i].art);
        let playing = self.now == Some(i);
        // a song that isn't playing has no length the player knows yet, so its file is asked once
        if !playing && self.dj_len.0 != key {
            self.dj_len = (key.clone(), lofty::read_from_path(&self.songs[i].path).map_or(0.0, |f| f.properties().duration().as_secs_f32()));
        }
        let total = if playing { if self.seek_len > 0.0 { self.seek_len } else { self.length } } else { self.dj_len.1 };
        let (mut jump, mut use_time, mut remove_cue, mut mark_a, mut mark_b, mut use_part, mut remove_part) = (None, None, None, false, false, None, None);
        let (mut start_play, mut take_now, mut clear_part, mut play_song) = (false, false, false, None);
        let mut cue_text = self.dj_time.clone();

        egui::ScrollArea::vertical().id_source("dj").auto_shrink(false).show(ui, |ui| {
            let art_tex = self.texture(ctx, art);
            ui.horizontal(|ui| {
                let size = egui::vec2(96.0, 96.0);
                match &art_tex {
                    Some(t) => { ui.add(egui::Image::new(egui::load::SizedTexture::new(t.id(), size)).rounding(12.0)); }
                    None => { ui.add_sized(size, egui::Button::new(egui::RichText::new("♪").size(28.0)).rounding(12.0)); }
                }
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.add_space(6.0);
                    ui.label(egui::RichText::new("DJ MODE").font(ui::strong(11.0)).color(ui.visuals().weak_text_color()).extra_letter_spacing(1.0));
                    ui.label(egui::RichText::new(&name).font(ui::strong(26.0)).color(ui.visuals().strong_text_color()));
                    let by = if artist.is_empty() { "Unknown artist".to_string() } else { artist.clone() };
                    ui.label(egui::RichText::new(by).color(ui.visuals().weak_text_color()));
                    if !playing {
                        ui.label(egui::RichText::new("Press Play, or pick a song under All songs.").size(12.5).color(ui.visuals().weak_text_color()));
                    }
                });
            });
            ui.add_space(12.0);

            // the timeline: one line per timestamp, the repeating part drawn behind them
            let width = ui.available_width();
            let (lane, hit) = ui.allocate_exact_size(egui::vec2(width, 96.0), egui::Sense::click());
            let now_at = if playing { self.heard() } else { 0.0 };
            dj_lane(ui, lane, total, &self.cues.get(&key).cloned().unwrap_or_default(), self.dj_part(), now_at);
            if hit.clicked() {
                if let Some(pos) = hit.interact_pointer_pos() {
                    jump = Some(((pos.x - lane.left()) / lane.width()).clamp(0.0, 1.0) * total);
                }
            }

            ui.horizontal(|ui| {
                if ui::pill(ui, Some(Icon::Play), if playing { "Play from the playhead" } else { "Play" }, true).clicked() { start_play = true; }
                ui.label(egui::RichText::new(clock(now_at)).font(ui::strong(15.0)).color(ui.visuals().strong_text_color()));
                ui.label(egui::RichText::new(format!("of {}", clock(total))).color(ui.visuals().weak_text_color()));
                if self.dj_part().is_some() {
                    let on = self.dj_marked().is_some();
                    if ui.add(egui::Button::new(if on { "Repeat: on" } else { "Repeat: off" }).selected(on)).on_hover_text("Play A to B again and again").clicked() { self.dj_on = !on; }
                    if ui::icon_button(ui, Icon::Close, 26.0, false).on_hover_text("Clear A and B").clicked() { clear_part = true; }
                }
            });
            ui.add_space(10.0);

            // A and B, typed or marked where the song is
            egui::Frame::none().fill(ui.visuals().faint_bg_color).rounding(12.0).inner_margin(egui::Margin::symmetric(12.0, 10.0)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Repeating part").font(ui::strong(14.0)).color(ui.visuals().strong_text_color()));
                    if self.dj_part().is_some() {
                        let (a, b) = self.dj_part().unwrap();
                        ui.label(egui::RichText::new(format!("{}  to  {}  ·  {:.1} s", clock(a), clock(b), b - a)).color(ui.visuals().weak_text_color()));
                    } else {
                        ui.label(egui::RichText::new("Mark A and B where the part starts and ends.").color(ui.visuals().weak_text_color()));
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("A");
                    if ui.add(egui::TextEdit::singleline(&mut self.dj_a_text).id(egui::Id::new("dj_a")).hint_text("0:00.0").desired_width(76.0)).changed() {
                        self.dj_a = stamp(&self.dj_a_text);
                    }
                    if ui::pill(ui, None, "Mark A here", false).on_hover_text("Where the part starts, at the playhead").clicked() { mark_a = true; }
                    ui.add_space(10.0);
                    ui.label("B");
                    if ui.add(egui::TextEdit::singleline(&mut self.dj_b_text).id(egui::Id::new("dj_b")).hint_text("0:00.0").desired_width(76.0)).changed() {
                        self.dj_b = stamp(&self.dj_b_text);
                    }
                    if ui::pill(ui, None, "Mark B here", false).on_hover_text("Where the part ends, at the playhead").clicked() { mark_b = true; }
                });
            });
            ui.add_space(10.0);

            // a timestamp, typed or taken from the playhead
            egui::Frame::none().fill(ui.visuals().faint_bg_color).rounding(12.0).inner_margin(egui::Margin::symmetric(12.0, 10.0)).show(ui, |ui| {
                ui.label(egui::RichText::new("Add a timestamp").font(ui::strong(14.0)).color(ui.visuals().strong_text_color()));
                ui.horizontal(|ui| {
                    let field = egui::TextEdit::singleline(&mut cue_text).id(egui::Id::new("dj_time")).hint_text("1:24.5, or empty for now").desired_width(190.0);
                    let response = ui.add(field);
                    let entered = response.lost_focus() && ui.input(|k| k.key_pressed(egui::Key::Enter));
                    if ui::pill(ui, Some(Icon::Plus), "Add", true).clicked() || entered { use_time = Some(cue_text.clone()); }
                    if ui::pill(ui, Some(Icon::Clock), "Now", false).on_hover_text("Put where the song is now in the box").clicked() { take_now = true; }
                    if let Some(s) = stamp(&cue_text) { ui.label(egui::RichText::new(&clock(s)).color(ui.visuals().weak_text_color())); }
                });
                ui.label(egui::RichText::new("A timestamp is a place worth finding again: a chorus, a drop, a line. Click it on the left to jump there.").size(12.5).color(ui.visuals().weak_text_color()));
            });
            ui.add_space(12.0);

            let cues = self.cues.get(&key).cloned().unwrap_or_default();
            let loops = self.loops.get(&key).cloned().unwrap_or_default();
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(if cues.is_empty() { "No timestamps yet".to_string() } else { format!("Timestamps  {}", cues.len()) }).font(ui::strong(16.0)).color(ui.visuals().strong_text_color()));
                ui.label(egui::RichText::new(if loops.is_empty() { "No repeating parts yet".to_string() } else { format!("Repeating parts  {}", loops.len()) }).font(ui::strong(16.0)).color(ui.visuals().strong_text_color()));
            });
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width((width * 0.5 - 12.0).max(160.0));
                    for at in &cues {
                        ui.horizontal(|ui| {
                            if ui.add(egui::Button::new(egui::RichText::new(clock(*at)).font(ui::strong(13.5))).frame(false)).on_hover_text("Play from here").clicked() { jump = Some(*at); }
                            if ui::icon_button(ui, Icon::Close, 22.0, false).on_hover_text("Remove this timestamp").clicked() { remove_cue = Some(*at); }
                        });
                    }
                });
                ui.vertical(|ui| {
                    ui.set_width((width * 0.5 - 12.0).max(160.0));
                    for part in &loops {
                        ui.horizontal(|ui| {
                            let label = format!("{} to {}  ·  {:.1} s", clock(part.0), clock(part.1), part.1 - part.0);
                            if ui::pill(ui, Some(Icon::Repeat), &label, false).on_hover_text("Play this part on repeat").clicked() { use_part = Some(*part); }
                            if ui::icon_button(ui, Icon::Close, 22.0, false).on_hover_text("Remove this part").clicked() { remove_part = Some(*part); }
                        });
                    }
                });
            });
            ui.add_space(16.0);
            // the songs already prepped, so a set can be played from this page
            let marked: Vec<usize> = (0..self.songs.len())
                .filter(|&n| self.cues.contains_key(&self.songs[n].key) || self.loops.contains_key(&self.songs[n].key))
                .collect();
            if !marked.is_empty() {
                ui.label(egui::RichText::new("Marked songs").font(ui::strong(18.0)).color(ui.visuals().strong_text_color()));
                ui.add_space(2.0);
                for n in marked {
                    let song_key = self.songs[n].key.clone();
                    let cues = self.cues.get(&song_key).map_or(0, Vec::len);
                    let parts = self.loops.get(&song_key).map_or(0, Vec::len);
                    let counts = match (cues, parts) {
                        (0, p) => format!("{p} part{}", if p == 1 { "" } else { "s" }),
                        (c, 0) => format!("{c} timestamp{}", if c == 1 { "" } else { "s" }),
                        (c, p) => format!("{c} timestamp{}, {p} part{}", if c == 1 { "" } else { "s" }, if p == 1 { "" } else { "s" }),
                    };
                    let label = format!("{}  ·  {}", self.songs[n].name, counts);
                    let here = self.now == Some(n);
                    if ui.selectable_label(here, label).on_hover_text("Play this song from the top").clicked() { play_song = Some(n); }
                }
            }
            ui.add_space(14.0);
            ui.label(egui::RichText::new("All songs").font(ui::strong(18.0)).color(ui.visuals().strong_text_color()));
            ui.add_space(2.0);
            let list = self.visible();
            self.song_rows_inline(ui, ctx, list);
        });

        // the page draws nothing itself: what its buttons were asked to do happens here
        let acted = mark_a || mark_b || clear_part || use_time.is_some() || jump.is_some() || start_play || take_now
            || remove_cue.is_some() || use_part.is_some() || remove_part.is_some() || play_song.is_some();
        self.dj_time = cue_text;
        if clear_part { self.dj_a = None; self.dj_b = None; self.dj_on = false; self.dj_a_text.clear(); self.dj_b_text.clear(); }
        if start_play { self.dj_play(if playing { self.heard() } else { 0.0 }); }
        if take_now { self.dj_time = clock(self.dj_spot()); }
        if mark_a { self.dj_set_a(); }
        if mark_b { self.dj_set_b(); }
        if let Some(at) = use_time.take() { self.dj_time = at; self.dj_add(); }
        if let Some(at) = jump { self.dj_jump(at); }
        if let Some(at) = remove_cue { self.dj_remove_cue(i, at); }
        if let Some(part) = use_part { self.dj_play_part(i, part); }
        if let Some(part) = remove_part { self.dj_remove_part(i, part); }
        if let Some(n) = play_song { self.queue = self.visible(); self.play(n); }
        if acted { ui.ctx().request_repaint(); }
    }

    // the podcasts page: the mark the sidebar carries, and the episodes it stands for
    fn podcasts_header(&mut self, ui: &mut egui::Ui, list: &[usize]) {
        let mut play = None;
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(88.0, 88.0), egui::Sense::hover());
            ui::podcast_logo(ui.painter(), rect);
            ui.add_space(10.0);
            ui.vertical(|ui| {
                ui.add_space(8.0);
                ui.label(egui::RichText::new("PODCASTS").font(ui::strong(11.0)).color(ui.visuals().weak_text_color()).extra_letter_spacing(1.0));
                ui.label(egui::RichText::new("Your episodes").font(ui::strong(30.0)).color(ui.visuals().strong_text_color()));
                if list.is_empty() {
                    ui.label(egui::RichText::new("Nothing here yet. Open a song's ••• menu and choose Podcast to make it an episode.").color(ui.visuals().weak_text_color()));
                } else {
                    ui.label(egui::RichText::new(format!("{} episode{}", list.len(), if list.len() == 1 { "" } else { "s" })).color(ui.visuals().weak_text_color()));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui::pill(ui, Some(Icon::Play), "Play all", true).clicked() { play = Some(false); }
                        if ui::pill(ui, Some(Icon::Shuffle), "Shuffle", false).clicked() { play = Some(true); }
                    });
                }
            });
        });
        if let Some(shuffled) = play { self.play_list(list.to_vec(), shuffled); }
        ui.add_space(12.0);
    }

    fn visualizer_page(&mut self, ui: &mut egui::Ui) {
        let ours = visualizer::NAMES.len();
        let count = ours + self.owns.len();
        let now = self.own_at.and_then(|n| self.owns.get(n).map(|_| ours + n)).unwrap_or(self.visual.current);
        let mut chosen = now;
        let mut ask = None;
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Visualizer").font(ui::strong(22.0)).color(ui.visuals().strong_text_color()));
            ui.add_space(12.0);
            if ui::icon_button(ui, Icon::ChevronLeft, 32.0, false).on_hover_text("Previous visualizer").clicked() { chosen = (chosen + count - 1) % count; }
            egui::ComboBox::from_id_source("visualizer_pick").width(190.0)
                .selected_text(visualizer_name(&self.owns, chosen))
                .show_ui(ui, |ui| {
                    if !self.owns.is_empty() {
                        ui.label(egui::RichText::new("Yours").small().color(ui.visuals().weak_text_color()));
                        for (n, o) in self.owns.iter().enumerate() { ui.selectable_value(&mut chosen, ours + n, ui::short(&o.name, 28)); }
                        ui.separator();
                    }
                    for (n, name) in visualizer::NAMES.iter().enumerate() {
                        ui.selectable_value(&mut chosen, n, format!("{:02}  {name}", n + 1));
                    }
                });
            if ui::icon_button(ui, Icon::ChevronRight, 32.0, false).on_hover_text("Next visualizer").clicked() { chosen = (chosen + 1) % count; }
            if self.own_at.is_some() && ui::icon_button(ui, Icon::Gear, 32.0, self.own_edit).on_hover_text("Edit your visualizer").clicked() { self.own_edit = !self.own_edit; }
            self.own_menu(ui);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui::icon_button(ui, Icon::Expand, 32.0, false).on_hover_text("Full screen (Esc to leave)").clicked() { ask = Some(video::Ask::Full); }
                if ui::icon_button(ui, Icon::PopOut, 32.0, self.vis_place == video::Place::Window).on_hover_text("Open in its own window").clicked() { ask = Some(video::Ask::Window); }
                if ui::icon_button(ui, Icon::Pip, 32.0, self.vis_place == video::Place::Pip).on_hover_text("Picture in picture: a small window that stays on top").clicked() { ask = Some(video::Ask::Pip); }
                ui.add_space(8.0);
                let playing = self.sink.as_ref().is_some_and(|s| !s.is_paused());
                let words = match self.now {
                    Some(i) if playing => format!("Reacting to {}", self.songs[i].name),
                    Some(_) => "Paused".to_string(),
                    None => "Play a song and it moves with the music".to_string(),
                };
                let ink = ui.visuals().weak_text_color();
                let line = ui.painter().layout_no_wrap(ui::short(&words, 60), egui::FontId::proportional(14.0), ink);
                if line.size().x + 12.0 < ui.available_width() { ui.label(line); }
            });
        });
        if ui.input(|i| i.key_pressed(egui::Key::PageDown)) { chosen = (chosen + 1) % count; }
        if ui.input(|i| i.key_pressed(egui::Key::PageUp)) { chosen = (chosen + count - 1) % count; }
        if chosen != now {
            self.own_flush();
            if chosen < ours { (self.visual.current, self.own_at, self.own_edit) = (chosen, None, false); } else { self.own_at = Some(chosen - ours); }
            self.own_delete = false;
            self.own_remember();
        }
        ui.add_space(8.0);
        let stage = self.stage(ui.ctx());
        let mut area = ui.available_rect_before_wrap();
        if self.own_edit && self.own_at.is_some() {
            let panel = if area.width() >= 560.0 {
                let (left, right) = area.split_left_right_at_x(area.right() - 290.0);
                area = left;
                egui::Rect::from_min_max(right.min + egui::vec2(14.0, 0.0), right.max)
            } else {
                let (top, bottom) = area.split_top_bottom_at_fraction(0.42);
                area = top;
                egui::Rect::from_min_max(bottom.min + egui::vec2(0.0, 10.0), bottom.max)
            };
            let failed = self.visual.failed(&stage);
            let mut side = ui.child_ui(panel, egui::Layout::top_down(egui::Align::Min));
            self.own_panel(&mut side, failed);
        }
        let hit = ui.allocate_rect(area, egui::Sense::click());
        let rect = area;
        ui.painter().rect_filled(rect, 14.0, egui::Color32::BLACK);
        if self.vis_place == video::Place::Inline {
            let tap = self.tap.clone();
            self.visual.show(ui, rect.shrink(1.0), &tap, &stage);
            if hit.double_clicked() { ask = Some(video::Ask::Full); }
            if let Some(problem) = self.visual.failed(&stage).filter(|_| !self.own_edit) {
                ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, format!("This visualizer couldn't start: {problem}"), egui::FontId::proportional(14.0), egui::Color32::WHITE);
            }
        } else {
            ui.painter().text(rect.center() - egui::vec2(0.0, 18.0), egui::Align2::CENTER_CENTER, "The visualizer is playing in its own window", egui::FontId::proportional(15.0), egui::Color32::GRAY);
            let back = egui::Rect::from_center_size(rect.center() + egui::vec2(0.0, 20.0), egui::vec2(150.0, 36.0));
            if ui.put(back, egui::Button::new("Bring it back here").rounding(18.0)).clicked() { ask = Some(video::Ask::Inline); }
        }
        if let Some(ask) = ask { self.vis_ask(ui.ctx(), ask); }
    }

    fn now_cover(&mut self, ctx: &egui::Context) -> Option<egui::TextureId> {
        let art = self.songs.get(self.now?)?.art;
        self.texture(ctx, art).map(|t| t.id())
    }

    fn vis_ask(&mut self, ctx: &egui::Context, ask: video::Ask) {
        let was = self.vis_place;
        match ask {
            video::Ask::Full => {
                self.vis_full = !self.vis_full;
                if was == video::Place::Inline {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.vis_full));
                    if self.vis_full { self.view = View::Visualizer; }
                } else {
                    let id = egui::ViewportId::from_hash_of(("cardify_visualizer", was as u8));
                    ctx.send_viewport_cmd_to(id, egui::ViewportCommand::Fullscreen(self.vis_full));
                }
                return;
            }
            video::Ask::Inline | video::Ask::Close => self.vis_place = video::Place::Inline,
            video::Ask::Window => self.vis_place = if was == video::Place::Window { video::Place::Inline } else { video::Place::Window },
            video::Ask::Pip => self.vis_place = if was == video::Place::Pip { video::Place::Inline } else { video::Place::Pip },
        }
        if self.vis_full && was == video::Place::Inline { ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false)); }
        self.vis_full = false;
    }

    fn vis_overlay(ui: &mut egui::Ui, rect: egui::Rect, place: video::Place, full: bool) -> Option<video::Ask> {
        if !ui.rect_contains_pointer(rect) { return None; }
        let strip = egui::Rect::from_min_max(egui::pos2(rect.max.x - 150.0, rect.min.y + 8.0), egui::pos2(rect.max.x - 8.0, rect.min.y + 46.0));
        ui.painter().rect_filled(strip, 19.0, egui::Color32::from_black_alpha(150));
        let mut ask = None;
        let mut child = ui.child_ui(strip.shrink2(egui::vec2(8.0, 3.0)), egui::Layout::right_to_left(egui::Align::Center));
        if ui::icon_button(&mut child, Icon::Close, 30.0, false).on_hover_text("Close this window").clicked() { ask = Some(video::Ask::Inline); }
        let icon = if full { Icon::Shrink } else { Icon::Expand };
        if ui::icon_button(&mut child, icon, 30.0, full).on_hover_text("Full screen").clicked() { ask = Some(video::Ask::Full); }
        if place != video::Place::Inline && ui::icon_button(&mut child, Icon::ChevronDown, 30.0, false).on_hover_text("Back into Cardify").clicked() { ask = Some(video::Ask::Inline); }
        ask
    }

    fn vis_windows(&mut self, ctx: &egui::Context) -> bool {
        let place = self.vis_place;
        if place == video::Place::Inline {
            if !self.vis_full { return false; }
            let mut ask = None;
            let tap = self.tap.clone();
            let stage = self.stage(ctx);
            egui::CentralPanel::default().frame(egui::Frame::none().fill(egui::Color32::BLACK)).show(ctx, |ui| {
                let rect = ui.max_rect();
                let hit = ui.allocate_rect(rect, egui::Sense::click());
                self.visual.show(ui, rect, &tap, &stage);
                if hit.double_clicked() { ask = Some(video::Ask::Full); }
                ask = ask.or(Self::vis_overlay(ui, rect, place, true));
            });
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { ask = Some(video::Ask::Full); }
            if let Some(ask) = ask { self.vis_ask(ctx, ask); }
            return true;
        }
        let full = self.vis_full;
        let tap = self.tap.clone();
        let id = egui::ViewportId::from_hash_of(("cardify_visualizer", place as u8));
        let size = if place == video::Place::Pip { [400.0, 225.0] } else { [960.0, 540.0] };
        let mut builder = egui::ViewportBuilder::default().with_title("Cardify visualizer").with_inner_size(size).with_min_inner_size([240.0, 135.0]);
        if place == video::Place::Pip { builder = builder.with_always_on_top(); }
        let stage = self.stage(ctx);
        let visual = &mut self.visual;
        let ask = ctx.show_viewport_immediate(id, builder, |vctx, _| {
            let mut ask = None;
            egui::CentralPanel::default().frame(egui::Frame::none().fill(egui::Color32::BLACK)).show(vctx, |ui| {
                let rect = ui.max_rect();
                let hit = ui.allocate_rect(rect, egui::Sense::click());
                visual.show(ui, rect, &tap, &stage);
                if hit.double_clicked() { ask = Some(video::Ask::Full); }
                ask = ask.or(Self::vis_overlay(ui, rect, place, full));
            });
            if vctx.input(|i| i.viewport().close_requested()) { ask = Some(video::Ask::Inline); }
            if full && vctx.input(|i| i.key_pressed(egui::Key::Escape)) { ask = Some(video::Ask::Full); }
            if ask == Some(video::Ask::Full) { vctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!full)); }
            vctx.request_repaint();
            ask
        });
        if let Some(ask) = ask {
            if ask == video::Ask::Full { self.vis_full = !self.vis_full; } else { self.vis_ask(ctx, ask); }
        }
        false
    }

    fn album_carousel(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, picks: &[AlbumId]) -> Option<AlbumId> {
        let count = picks.len();
        let at_id = egui::Id::new("home_carousel_at");
        let mut target = ctx.data(|d| d.get_temp::<i64>(at_id)).unwrap_or(0);
        let pos = ctx.animate_value_with_time(at_id.with("pos"), target as f32, 0.32);
        let at = target.rem_euclid(count as i64) as usize;
        let width = ui.available_width();
        let big = (width * 0.26).clamp(150.0, 230.0);
        let (area, swipe) = ui.allocate_exact_size(egui::vec2(width, big + 84.0), egui::Sense::click_and_drag());
        let centre = egui::pos2(area.center().x, area.top() + 12.0 + big / 2.0);
        let push_id = at_id.with("push");
        let mut push = ctx.data(|d| d.get_temp::<f32>(push_id)).unwrap_or(0.0);
        if swipe.dragged() { push -= swipe.drag_delta().x; }
        if swipe.hovered() {
            let wheel = ui.input(|i| i.smooth_scroll_delta);
            if wheel.x.abs() > wheel.y.abs() { push -= wheel.x; }
        }
        let step = big * 0.45;
        while push > step { target += 1; push -= step; }
        while push < -step { target -= 1; push += step; }
        if !swipe.dragged() { push *= 0.6; }
        ctx.data_mut(|d| d.insert_temp(push_id, push));
        let reach: i64 = if count == 1 { 0 } else { 3 };
        let base = pos.floor() as i64;
        let frac = pos - pos.floor();
        let mut slots: Vec<(f32, usize)> = (-reach..=reach + 1).map(|s| (s as f32 - frac, (base + s).rem_euclid(count as i64) as usize)).collect();
        slots.retain(|(o, _)| o.abs() <= reach as f32 + 0.01);
        slots.sort_by(|a, b| b.0.abs().total_cmp(&a.0.abs()));
        let mut open = None;
        let mut hits: Vec<(f32, f32, usize, egui::Rect)> = Vec::new();
        let painter = ui.painter_at(area);
        for (offset, k) in slots {
            let d = offset.abs();
            let near = (1.0 - d / (reach as f32 + 1.0)).max(0.0);
            let side = big * (1.0 - 0.2 * d.min(2.5));
            let gap = d.min(1.0) * big * 0.78 + (d - 1.0).max(0.0) * big * 0.5;
            let x = centre.x + offset.signum() * gap;
            let card = egui::Rect::from_center_size(egui::pos2(x, centre.y + d.min(2.5) * 6.0), egui::vec2(side, side));
            let id = &picks[k];
            let depth = if ui.visuals().dark_mode { 110.0 } else { 45.0 };
            painter.add(egui::epaint::Shadow { offset: egui::vec2(0.0, 10.0), blur: 26.0, spread: 0.0, color: egui::Color32::from_black_alpha((depth * near) as u8) }.tessellate(card, 16.0));
            let tint = egui::Color32::from_gray((95.0 + 160.0 * near) as u8);
            match self.texture(ctx, self.album_art(id)) {
                Some(t) => egui::Image::new(egui::load::SizedTexture::new(t.id(), card.size())).rounding(16.0).tint(tint).paint_at(ui, card),
                None => {
                    painter.rect_filled(card, 16.0, ui.visuals().widgets.inactive.weak_bg_fill.gamma_multiply(0.4 + 0.6 * near));
                    painter.text(card.center(), egui::Align2::CENTER_CENTER, "♪", egui::FontId::proportional(side * 0.3), ui.visuals().weak_text_color());
                }
            }
            let rim = match (ui.visuals().dark_mode, d < 0.5) {
                (true, true) => egui::Color32::from_white_alpha(70),
                (true, false) => egui::Color32::from_white_alpha(22),
                (false, true) => egui::Color32::from_black_alpha(40),
                (false, false) => egui::Color32::from_black_alpha(16),
            };
            painter.rect_stroke(card, 16.0, egui::Stroke::new(1.0_f32, rim));
            hits.push((d, offset, k, card));
        }
        if swipe.clicked() {
            if let Some(p) = swipe.interact_pointer_pos() {
                hits.sort_by(|a, b| a.0.total_cmp(&b.0));
                if let Some(&(d, offset, k, _)) = hits.iter().find(|h| h.3.contains(p)) {
                    if d < 0.5 { open = Some(picks[k].clone()); } else { target += offset.round() as i64; }
                }
            }
        }
        if swipe.hovered() { ctx.set_cursor_icon(if swipe.dragged() { egui::CursorIcon::Grabbing } else { egui::CursorIcon::PointingHand }); }
        let current = &picks[at];
        let title = if current.0.is_empty() { "Unknown album".to_string() } else { current.0.clone() };
        let by = self.songs.iter().find(|s| &s.album == current).map(|s| s.artist.clone()).unwrap_or_default();
        let strong = ui.visuals().strong_text_color();
        let weak = ui.visuals().weak_text_color();
        let below = area.top() + 12.0 + big;
        ui.painter().text(egui::pos2(centre.x, below + 22.0), egui::Align2::CENTER_CENTER, title, ui::strong(15.0), strong);
        ui.painter().text(egui::pos2(centre.x, below + 42.0), egui::Align2::CENTER_CENTER, by, egui::FontId::proportional(12.5), weak);
        let arrow = |ui: &mut egui::Ui, x: f32, icon: Icon, name: &str| {
            let spot = egui::Rect::from_center_size(egui::pos2(x, centre.y), egui::vec2(38.0, 38.0));
            let hit = ui.interact(spot, egui::Id::new(("carousel_arrow", name)), egui::Sense::click()).on_hover_text(name).on_hover_cursor(egui::CursorIcon::PointingHand);
            let dark = ui.visuals().dark_mode;
            let (fill, edge, ink) = if dark {
                (egui::Color32::from_black_alpha(if hit.hovered() { 170 } else { 110 }), egui::Color32::from_white_alpha(36), egui::Color32::WHITE)
            } else {
                (egui::Color32::from_white_alpha(if hit.hovered() { 250 } else { 200 }), egui::Color32::from_black_alpha(30), ui.visuals().strong_text_color())
            };
            ui.painter().circle(spot.center(), 19.0, fill, egui::Stroke::new(1.0_f32, edge));
            ui::paint(ui.painter(), spot.shrink(10.0), icon, ink);
            hit.clicked()
        };
        if count > 1 && arrow(ui, area.left() + 26.0, Icon::ChevronLeft, "Previous album") { target -= 1; }
        if count > 1 && arrow(ui, area.right() - 26.0, Icon::ChevronRight, "Next album") { target += 1; }
        let at = target.rem_euclid(count as i64) as usize;
        let dots = count.min(12);
        let start = centre.x - (dots as f32 - 1.0) * 7.0;
        for d in 0..dots {
            let on = d == at % dots;
            let c = if on { ui.visuals().selection.bg_fill } else { ui.visuals().strong_text_color().gamma_multiply(0.25) };
            ui.painter().circle_filled(egui::pos2(start + d as f32 * 14.0, below + 64.0), if on { 3.5 } else { 2.5 }, c);
        }
        ui.add_space(14.0);
        ctx.data_mut(|d| d.insert_temp(at_id, target));
        open
    }

    fn home_header(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 184.0), egui::Sense::hover());
        let fade = if ui.visuals().dark_mode { 0.5 } else { 0.25 };
        let hero = ui::palette(&self.theme).map_or([ui::BLUE, ui::VIOLET, ui::ACCENT], |p| p.hero);
        ui::gradient(ui.painter(), rect, 18.0, hero, fade);
        if width > 620.0 {
            let mark = ui::brand_mark_for(ctx, true);
            let tall = rect.height() - 34.0;
            let spot = egui::Rect::from_center_size(rect.right_center() - egui::vec2(tall * 0.6 + 34.0, 0.0), egui::vec2(tall * 320.0 / 278.0, tall));
            ui.painter().image(mark.id(), spot, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
        }
        let name = self.root.file_name().map(|n| nfc(&n.to_string_lossy())).unwrap_or_else(|| "Your music".into());
        let list = self.visible();
        let albums = self.songs.iter().map(|s| &s.album).collect::<HashSet<_>>().len();
        let mut child = ui.child_ui(rect.shrink2(egui::vec2(28.0, 24.0)), egui::Layout::top_down(egui::Align::Min));
        let white = egui::Color32::WHITE;
        child.visuals_mut().dark_mode = true;
        child.visuals_mut().override_text_color = Some(white);
        child.label(egui::RichText::new("YOUR CARD").font(ui::strong(11.0)).color(white.gamma_multiply(0.8)).extra_letter_spacing(1.0));
        child.label(egui::RichText::new(&name).font(ui::strong(36.0)).color(white));
        let clips = self.clips.len();
        let plural = |n: usize, one: &str, many: &str| if n == 1 { format!("1 {one}") } else { format!("{n} {many}") };
        let mut stats = format!("{}  ·  {}", plural(self.songs.len(), "song", "songs"), plural(albums, "album", "albums"));
        if clips > 0 { stats += &format!("  ·  {clips} music video{}", if clips == 1 { "" } else { "s" }); }
        child.label(egui::RichText::new(stats).color(white.gamma_multiply(0.85)));
        child.add_space(10.0);
        child.horizontal(|ui| {
            if ui::pill(ui, Some(Icon::Play), "Play all", true).clicked() { self.play_list(list.clone(), false); }
            if ui::pill(ui, Some(Icon::Shuffle), "Shuffle", false).clicked() { self.play_list(list.clone(), true); }
        });
        ui.add_space(16.0);

        let mut picks: Vec<AlbumId> = Vec::new();
        for key in &self.recent {
            if let Some(song) = self.songs.iter().find(|s| &s.key == key) {
                if !picks.contains(&song.album) { picks.push(song.album.clone()); }
            }
            if picks.len() >= 10 { break; }
        }
        let title = if picks.is_empty() { "Albums on this card" } else { "Recently played" };
        if picks.is_empty() { picks = self.albums().into_iter().map(|(id, _, _)| id).take(10).collect(); }
        if !picks.is_empty() {
            ui.label(egui::RichText::new(title).font(ui::strong(18.0)).color(ui.visuals().strong_text_color()));
            ui.add_space(4.0);
            let mut open = None;
            if self.prefs.carousel {
                open = self.album_carousel(ui, ctx, &picks);
            } else {
            egui::ScrollArea::horizontal().id_source("home_albums").show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 14.0;
                    for id in &picks {
                        let art = self.texture(ctx, self.album_art(id));
                        let card = ui.vertical(|ui| {
                            ui.set_width(132.0);
                            let size = egui::vec2(132.0, 132.0);
                            let cover = match &art {
                                Some(t) => ui.add(egui::ImageButton::new(egui::Image::new(egui::load::SizedTexture::new(t.id(), size)).rounding(12.0)).frame(false)),
                                None => ui.add_sized(size, egui::Button::new(egui::RichText::new("♪").size(32.0)).rounding(12.0)),
                            };
                            let shown = if id.0.is_empty() { "Unknown album" } else { id.0.as_str() };
                            ui.add(egui::Label::new(egui::RichText::new(shown).font(ui::strong(13.5)).color(ui.visuals().strong_text_color())).truncate(true));
                            let by = self.songs.iter().find(|s| &s.album == id).map(|s| s.artist.clone()).unwrap_or_default();
                            ui.add(egui::Label::new(egui::RichText::new(by).size(12.5).color(ui.visuals().weak_text_color())).truncate(true));
                            cover
                        });
                        if card.inner.on_hover_text("Open album").clicked() { open = Some(id.clone()); }
                    }
                });
            });
            }
            if let Some(id) = open {
                self.search.clear();
                self.view = View::Album(id);
            }
            ui.add_space(10.0);
        }
        ui.label(egui::RichText::new("All songs").font(ui::strong(18.0)).color(ui.visuals().strong_text_color()));
        ui.add_space(2.0);
    }

    fn main_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        {
            if let Some(root) = &self.loading {
                let name = nfc(&root.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default());
                ui.vertical_centered(|ui| {
                    ui.add_space(60.0);
                    ui.spinner();
                    ui.heading(format!("Reading “{name}”..."));
                    ui.label("A big card can take a few seconds. Cardify stays usable meanwhile.");
                });
                return;
            }
            if self.missing {
                let name = nfc(&self.root.file_name().unwrap_or_default().to_string_lossy());
                ui.vertical_centered(|ui| {
                    ui.add_space(60.0);
                    ui.heading(format!("Plug “{name}” back in"));
                    ui.label("It will load by itself. Or use a different card:");
                    if ui.button("Switch card").clicked() { self.pick_card(); }
                });
                return;
            }
            if let View::Wrapped(year) = self.view {
                let empty = HashMap::new();
                let stats = if year == self.year { &self.stats } else { self.wrapped.get(&year).unwrap_or(&empty) };
                egui::ScrollArea::vertical().id_source("wrapped").auto_shrink(false).show(ui, |ui| {
                    ui.heading(format!("Your {year} Wrapped"));
                    let minutes = stats.values().map(|s| s.seconds).sum::<f32>() / 60.0;
                    ui.label(format!("{} minutes of music", minutes as u32));
                    top(ui, "Favourite artists", 5, stats.values().map(|s| (s.artist.clone(), s.plays, s.seconds)));
                    top(ui, "Favourite albums", 5, stats.values().map(|s| (s.album.clone(), s.plays, s.seconds)));
                    top(ui, "On constant repeat", 10, stats.values().map(|s| (s.name.clone(), s.plays, s.seconds)));
                });
                return;
            }
            if self.view == View::Videos {
                self.videos_page(ui);
                return;
            }
            if self.view == View::Visualizer {
                self.visualizer_page(ui);
                return;
            }
            if self.view == View::Dj {
                self.dj_page(ui, ctx);
                return;
            }
            if self.view == View::Watch {
                let ask = match self.video.as_mut() {
                    Some(v) => v.view(ui, video::Place::Inline, false),
                    None => { self.view = View::Videos; None }
                };
                if let Some(ask) = ask { self.video_ask(ctx, ask); }
                return;
            }
            if self.view == View::Missing {
                self.untagged_page(ui);
                return;
            }
            if self.view == View::Artists {
                let q = self.search.to_lowercase();
                let mut artists: BTreeMap<String, usize> = BTreeMap::new();
                for s in &self.songs {
                    for a in s.artists.iter().filter(|a| a.to_lowercase().contains(&q)) {
                        *artists.entry(a.clone()).or_default() += 1;
                    }
                }
                ui.heading(format!("{} artists", artists.len()));
                egui::ScrollArea::vertical().id_source("artists").auto_shrink(false).show(ui, |ui| {
                    for (name, n) in artists {
                        let shown = if name.is_empty() { "Unknown artist" } else { &name };
                        if ui.selectable_label(false, format!("{shown} ({n})")).clicked() {
                            self.search.clear();
                            self.view = View::Artist(name);
                        }
                    }
                });
                return;
            }
            if let View::Artist(name) = self.view.clone() {
                let escape = ui.input(|i| i.key_pressed(egui::Key::Escape));
                if ui.button("✖ Close artist").clicked() || escape { self.view = View::Artists; }
                ui.heading(if name.is_empty() { "Unknown artist" } else { &name });
            }
            if matches!(self.view, View::Albums | View::RecentAlbums) {
                ui.horizontal(|ui| {
                    ui.label("Artist:");
                    ui.add(egui::TextEdit::singleline(&mut self.album_artist).id(egui::Id::new("artist_filter")).hint_text("Type a name").desired_width(220.0));
                    egui::ComboBox::from_id_source("artist_pick").selected_text("Choose").show_ui(ui, |ui| {
                        // the list narrows as you type, unless you've already picked a full name
                        let typed = self.album_artist.to_lowercase();
                        let picked = self.songs.iter().any(|s| s.artist == self.album_artist);
                        let names: BTreeSet<String> = self.songs.iter().map(|s| s.artist.clone())
                            .filter(|a| !a.is_empty() && (picked || a.to_lowercase().contains(&typed)))
                            .collect();
                        for name in names {
                            if ui.selectable_label(self.album_artist == name, &name).clicked() {
                                self.album_artist = name;
                            }
                        }
                    });
                    if !self.album_artist.is_empty() && ui.button("✖ All artists").clicked() {
                        self.album_artist.clear();
                    }
                });
                let albums = self.albums();
                ui.heading(format!("{} {}albums", albums.len(), if self.view == View::RecentAlbums { "recent " } else { "" }));
                egui::ScrollArea::vertical().auto_shrink(false).show_rows(ui, 72.0, albums.len(), |ui, range| {
                    for (id, artist, n) in &albums[range] {
                        let by = if artist.is_empty() { "Unknown artist" } else { artist };
                        let art = self.texture(ctx, self.album_art(id));
                        ui.horizontal(|ui| {
                            ui.set_height(72.0);
                            let size = egui::vec2(72.0, 72.0);
                            let clicked_art = match &art {
                                Some(t) => ui.add(egui::ImageButton::new(egui::load::SizedTexture::new(t.id(), size)).frame(false)).clicked(),
                                None => ui.add_sized(size, egui::Button::new("♪")).clicked(),
                            };
                            if let Some(l) = self.labels.get(&self.album_key(id)) { badge(ui, l); }
                            let genre = self.genres.get(&self.album_key(id)).map_or(String::new(), |g| format!("  ·  {g}"));
                            let label = ui.selectable_label(false, format!("{}\n{by}, {n} songs{genre}", id.0));
                            if clicked_art || label.clicked() {
                                self.search.clear();
                                self.view = View::Album(id.clone());
                            }
                        });
                    }
                });
                return;
            }
            if let View::Album(id) = self.view.clone() {
                let art_id = self.album_art(&id);
                let art = self.texture(ctx, art_id);
                let album_key = self.album_key(&id);
                let title = id.0.clone();
                let escape = ui.input(|i| i.key_pressed(egui::Key::Escape));
                if ui::icon_button(ui, Icon::Close, 30.0, false).on_hover_text("Close album (Esc)").clicked() || escape { self.view = View::Albums; }
                let songs: Vec<usize> = { let mut l = self.visible(); l.retain(|&i| self.songs[i].album == id); l };
                let by = self.songs.iter().find(|s| s.album == id).map(|s| s.artist.clone()).unwrap_or_default();
                let (mut edit_album, mut save_cover) = (false, false);
                ui.horizontal(|ui| {
                    let size = egui::vec2(168.0, 168.0);
                    match &art {
                        Some(t) => { ui.add(egui::Image::new(egui::load::SizedTexture::new(t.id(), size)).rounding(14.0)); }
                        None => { ui.add_sized(size, egui::Button::new(egui::RichText::new("♪").size(40.0)).rounding(14.0)); }
                    }
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        ui.add_space(14.0);
                        ui.label(egui::RichText::new("ALBUM").font(ui::strong(11.0)).color(ui.visuals().weak_text_color()).extra_letter_spacing(1.0));
                        ui.label(egui::RichText::new(if title.is_empty() { "Unknown album" } else { title.as_str() }).font(ui::strong(34.0)).color(ui.visuals().strong_text_color()));
                        let mut line = format!("{}  ·  {} song{}", if by.is_empty() { "Unknown artist" } else { by.as_str() }, songs.len(), if songs.len() == 1 { "" } else { "s" });
                        if let Some(g) = self.genres.get(&album_key) { line += &format!("  ·  {g}"); }
                        ui.label(egui::RichText::new(line).color(ui.visuals().weak_text_color()));
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if ui::pill(ui, Some(Icon::Play), "Play", true).clicked() { self.play_list(songs.clone(), false); }
                            if ui::pill(ui, Some(Icon::Shuffle), "Shuffle", false).clicked() { self.play_list(songs.clone(), true); }
                            if ui::pill(ui, Some(Icon::Save), "Save cover...", false).on_hover_text("Save this album's cover as a picture on this Mac").clicked() { save_cover = true; }
                            if let Some(l) = self.labels.get(&album_key) { badge(ui, l); }
                            ui::quiet_buttons(ui);
                            ui.menu_button(egui::RichText::new("•••").size(16.0), |ui| {
                                if ui.button("Edit album...").on_hover_text("Album name and cover, written into every song's file").clicked() { edit_album = true; ui.close_menu(); }
                                ui.separator();
                                self.label_menu(ui, album_key.clone(), true);
                                ui.separator();
                                if fold_row(ui, "Genre", "genre") { self.genre_body(ui, album_key.clone()); }
                            }).response.on_hover_text("Details, rating and genre");
                        });
                    });
                });
                if edit_album { self.edit_album(&id); }
                if save_cover { self.save_cover(art_id, &title); }
                ui.add_space(8.0);
                // an album whose files carry more than one picture, so it is clear why its
                // songs look different from each other and where each picture comes from
                let arts = self.album_arts(&id);
                if arts.len() > 1 {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(format!("{} different covers in this album:", arts.len())).color(spotify_grey()));
                        for (art, count) in arts.iter().take(12) {
                            let texture = self.texture(ctx, *art);
                            match &texture {
                                Some(t) => { ui.add(egui::Image::new(egui::load::SizedTexture::new(t.id(), egui::vec2(48.0, 48.0)))).on_hover_text(format!("{count} song{}", if *count == 1 { "" } else { "s" })); }
                                None => { ui.add_sized([48.0, 48.0], egui::Label::new("♪")).on_hover_text(format!("{count} with no picture")); }
                            }
                        }
                    });
                }
            }
            if let View::Playlist(name) = self.view.clone() {
                if self.playlist_page(ui, ctx, &name) { return; }
            }
            if self.view == View::Recent { ui.heading("Recently played"); }
            if self.view == View::Most { ui.heading("Most played"); }
            if self.view == View::All {
                let list = self.visible();
                egui::ScrollArea::vertical().id_source("home_page").auto_shrink(false).show(ui, |ui| {
                    egui::Frame::none().inner_margin(egui::Margin { left: 0.0, right: 12.0, top: 0.0, bottom: 8.0 }).show(ui, |ui| {
                        self.home_header(ui, ctx);
                        self.song_rows_inline(ui, ctx, list);
                    });
                });
                return;
            }
            if self.view == View::Suggestions {
                self.suggestions_page(ui, ctx);
                return;
            }
            let list = self.visible();
            if self.view == View::Podcasts { self.podcasts_header(ui, &list); }
            self.song_rows(ui, ctx, list);
        }
    }
}

// the song's timeline: the repeating part behind, the timestamps as marks, and the playhead
fn dj_lane(ui: &mut egui::Ui, rect: egui::Rect, total: f32, cues: &[f32], part: Option<(f32, f32)>, now: f32) {
    let at = |seconds: f32| rect.left() + rect.width() * (seconds / total.max(0.1)).clamp(0.0, 1.0);
    let v = ui.visuals();
    let accent = v.selection.bg_fill;
    let rail = rect.center().y + 6.0;
    let painter = ui.painter();
    painter.rect_filled(egui::Rect::from_min_max(egui::pos2(rect.left(), rail - 3.0), egui::pos2(rect.right(), rail + 3.0)), 3.0, v.widgets.inactive.bg_fill);
    if let Some((a, b)) = part {
        let band = egui::Rect::from_min_max(egui::pos2(at(a), rail - 7.0), egui::pos2(at(b), rail + 7.0));
        painter.rect_filled(band, 6.0, accent.gamma_multiply(0.35));
        for seconds in [a, b] {
            painter.line_segment([egui::pos2(at(seconds), rail - 16.0), egui::pos2(at(seconds), rail + 16.0)], egui::Stroke::new(1.6_f32, accent));
        }
    }
    let mut last_x = f32::NEG_INFINITY;
    for cue in cues {
        let x = at(*cue);
        painter.line_segment([egui::pos2(x, rail - 10.0), egui::pos2(x, rail + 10.0)], egui::Stroke::new(1.2_f32, v.weak_text_color()));
        if x - last_x > 46.0 {
            let label = painter.layout_no_wrap(clock(*cue), egui::FontId::proportional(11.0), v.weak_text_color());
            let lx = (x - label.size().x / 2.0).clamp(rect.left(), rect.right() - label.size().x);
            painter.galley(egui::pos2(lx, rail - 14.0 - label.size().y), label, v.weak_text_color());
            last_x = x;
        }
    }
    let step = if total > 300.0 { 60.0 } else if total > 120.0 { 30.0 } else { 10.0 };
    let mut mark = 0.0;
    while mark < total {
        let x = at(mark);
        painter.line_segment([egui::pos2(x, rail + 5.0), egui::pos2(x, rail + 9.0)], egui::Stroke::new(1.0_f32, v.widgets.inactive.bg_fill));
        mark += step;
    }
    let x = at(now);
    painter.line_segment([egui::pos2(x, rail - 18.0), egui::pos2(x, rail + 18.0)], egui::Stroke::new(1.4_f32, accent));
    painter.circle_filled(egui::pos2(x, rail), 5.0, accent);
}

// the name the visualizer picker shows for what it would switch to: a built-in one, or one of yours
fn visualizer_name(owns: &[own::Own], chosen: usize) -> String {
    let ours = visualizer::NAMES.len();
    if chosen < ours { return format!("{:02}  {}", chosen + 1, visualizer::NAMES[chosen]); }
    owns.get(chosen - ours).map_or_else(|| "Your visualizer".to_string(), |o| ui::short(&o.name, 24))
}

fn app_icon() -> egui::IconData {
    image::load_from_memory(include_bytes!("../assets/icon/cardify-256.png"))
        .map(|picture| {
            let picture = picture.into_rgba8();
            let (width, height) = picture.dimensions();
            egui::IconData { rgba: picture.into_raw(), width, height }
        })
        .unwrap_or_default()
}

#[cfg_attr(target_os = "android", allow(dead_code))]
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_icon(app_icon()).with_app_id("cardify").with_title("Cardify")
            .with_inner_size([1280.0, 820.0]).with_min_inner_size([980.0, 640.0])
            .with_decorations(!chrome::uses_own_frame(load_prefs().desktop_frame))
            .with_transparent(cfg!(target_os = "macos")),
        ..Default::default()
    };
    eframe::run_native("Cardify", options, Box::new(|cc| {
        ui::install_fonts(&cc.egui_ctx);
        chrome::install_native_menu(cc.egui_ctx.clone());
        let mut app = App::new();
        #[cfg(windows)]
        let hwnd = {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            cc.window_handle().ok().and_then(|handle| match handle.as_raw() {
                RawWindowHandle::Win32(window) => Some(window.hwnd.get() as *mut std::ffi::c_void),
                _ => None,
            })
        };
        #[cfg(not(windows))]
        let hwnd = None;
        app.connect_media_keys(cc.egui_ctx.clone(), hwnd);
        if let Some(zoom) = fs::read_to_string(zoom_file()).ok().and_then(|z| z.trim().parse::<f32>().ok()) {
            cc.egui_ctx.set_zoom_factor(zoom.clamp(0.5, 3.0));
        }
        Box::new(app)
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song(name: &str, artist: &str, artists: &[&str]) -> Song {
        Song {
            path: PathBuf::new(), key: String::new(), name: name.into(), folder: String::new(),
            album: (String::new(), String::new()), orig: (String::new(), String::new()),
            artist: artist.into(), artists: artists.iter().map(|a| a.to_string()).collect(),
            order: (1, 0), missing: 0, art: 0,
        }
    }

    fn track(title: &str, artists: &str) -> spotify::Track {
        spotify::Track { title: title.into(), artists: artists.into(), uri: String::new() }
    }

    // the artists the card knows as whole names, the way the app builds them
    fn known() -> HashSet<String> {
        ["Tyler, The Creator", "LAKEY INSPIRED", "Doechii", "Daniel Caesar", "Some Body Else"]
            .iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_track_matches_the_same_title_and_artists() {
        let s = song("St. Chroma", "Tyler, The Creator", &["Tyler, The Creator"]);
        assert!(same_track(&s, &track("St. Chroma", "Tyler, The Creator"), &known()));
        // case and extra spaces don't decide it
        assert!(same_track(&s, &track("  st. chroma ", "tyler, the creator"), &known()));
    }

    #[test]
    fn a_clean_file_never_stands_in_for_the_explicit_track() {
        let clean = song("St. Chroma (CLEAN)", "Tyler, The Creator", &["Tyler, The Creator"]);
        assert!(!same_track(&clean, &track("St. Chroma", "Tyler, The Creator"), &known()));
        let explicit = song("St. Chroma", "Tyler, The Creator", &["Tyler, The Creator"]);
        assert!(!same_track(&explicit, &track("St. Chroma (CLEAN)", "Tyler, The Creator"), &known()));
    }

    #[test]
    fn a_different_artist_is_a_different_song() {
        let s = song("Home", "LAKEY INSPIRED", &["LAKEY INSPIRED"]);
        assert!(!same_track(&s, &track("Home", "Some Body Else"), &known()));
        // a missing artist is never taken on the strength of the title alone
        assert!(!same_track(&s, &track("Home", ""), &known()));
        assert!(!same_track(&song("Home", "", &[]), &track("Home", "LAKEY INSPIRED"), &known()));
    }

    #[test]
    fn the_artists_must_be_the_same_set_not_merely_overlap() {
        let s = song("Balloon (feat. Doechii)", "Tyler, The Creator, Doechii", &["Tyler, The Creator", "Doechii"]);
        // the same two, in the other order
        assert!(same_track(&s, &track("Balloon (feat. Doechii)", "Doechii, Tyler, The Creator"), &known()));
        // a third artist on Spotify means it is not the same recording
        assert!(!same_track(&s, &track("Balloon (feat. Doechii)", "Tyler, The Creator, Doechii, Someone"), &known()));
        // and one short
        assert!(!same_track(&s, &track("Balloon (feat. Doechii)", "Tyler, The Creator"), &known()));
    }

    #[test]
    fn a_feature_in_the_title_is_part_of_the_title() {
        let s = song("St. Chroma", "Tyler, The Creator", &["Tyler, The Creator"]);
        assert!(!same_track(&s, &track("St. Chroma (feat. Daniel Caesar)", "Tyler, The Creator, Daniel Caesar"), &known()));
    }

    #[test]
    fn a_letter_tile_names_its_playlist_in_initials() {
        // the same colour and initials for one name, whatever else happens
        let colour = |name: &str| {
            let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
            for b in name.bytes() { hash ^= b as u64; hash = hash.wrapping_mul(0x100_0000_01b3); }
            (hash >> 7) as usize % 8
        };
        assert_eq!(colour("Favourite Tyler songs"), colour("Favourite Tyler songs"));
        assert_ne!(colour("Favourite Tyler songs"), colour("Gym"));
    }

    #[test]
    fn a_number_key_jump_asks_the_sink_for_its_own_seconds() {
        // 90% of a 2:46 song is 149.7 of its own seconds, which at 1.25x is 119.8 for the sink:
        // asking for 149.7 made rodio jump to 187 and the song ended on the spot
        let (song, speed) = (149.7_f32, 1.25_f32);
        let asked = played_seconds(song, speed);
        assert!((asked - 119.76).abs() < 0.01);
        // and the position the sink reports comes back as the song's own seconds again
        assert!((heard_seconds(asked, speed) - song).abs() < 0.01);
        // at 1x, and slower, the two are the same or the other way round
        assert!((played_seconds(song, 1.0) - song).abs() < 0.001);
        assert!((played_seconds(song, 0.5) - 299.4).abs() < 0.01);
        // a speed of 0 can't be asked for anything
        assert!(played_seconds(song, 0.0).is_finite());
    }

    #[test]
    fn a_colour_file_without_an_accent_keeps_the_green() {
        // files saved before the accent existed hold nine numbers, and must still load
        let old = colours_from("24 24 32 120 80 200 235 235 240");
        assert_eq!([old[0], old[1], old[2]], [[24, 24, 32], [120, 80, 200], [235, 235, 240]]);
        assert_eq!(old[3], [30, 215, 96]);
        // and a file with one keeps it
        let new = colours_from("10 10 12 90 90 200 240 240 240 200 40 90");
        assert_eq!(new[3], [200, 40, 90]);
        assert_eq!(accent_of(new), egui::Color32::from_rgb(200, 40, 90));
        // anything that isn't a colour file is the default
        assert_eq!(colours_from(""), colours_from("nonsense"));
    }

    #[test]
    fn the_icons_and_the_bar_are_read_back_from_their_file() {
        let look = look_from("⏵\n⏸\n200 40 90\n14\n");
        assert_eq!(look.play_icon, "⏵");
        assert_eq!(look.pause_icon, "⏸");
        assert_eq!(look.bar, [200, 40, 90]);
        assert_eq!(look.bar_height, 14.0);
        // a blank icon falls back rather than leaving an empty button, and the thickness stays sane
        let empty = look_from("\n\n\n99\n");
        assert_eq!(empty.play_icon, Look::default().play_icon);
        assert_eq!(empty.pause_icon, Look::default().pause_icon);
        assert_eq!(empty.bar, Look::default().bar);
        assert_eq!(empty.bar_height, 24.0);
    }

    #[test]
    fn a_playlist_moves_to_another_place_in_the_list() {
        let names: Vec<String> = ["Gym", "Focus", "Drive"].iter().map(|s| s.to_string()).collect();
        let list = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(moved_name(&names, 0, 2), list(&["Focus", "Drive", "Gym"]));
        assert_eq!(moved_name(&names, 2, 0), list(&["Drive", "Gym", "Focus"]));
        // a place outside the list leaves the order as it was
        assert_eq!(moved_name(&names, 0, 5), names);
        assert_eq!(moved_name(&names, 1, 1), names);
    }

    #[test]
    fn a_time_is_read_back_the_way_it_was_written() {
        // a timestamp is written with tenths, and read back from what people type
        assert_eq!(clock(0.0), "0:00.0");
        assert_eq!(clock(83.46), "1:23.5");
        assert_eq!(clock(3725.0), "62:05.0");
        assert_eq!(stamp("1:23.5"), Some(83.5));
        assert_eq!(stamp("1:23"), Some(83.0));
        assert_eq!(stamp("83"), Some(83.0));
        assert_eq!(stamp(" 0:07 "), Some(7.0));
        // a typed time that means nothing is not a moment in a song
        assert_eq!(stamp(""), None);
        assert_eq!(stamp("1:2:3:4"), None);
        assert_eq!(stamp("chorus"), None);
        assert_eq!(stamp("-3"), None);
        assert_eq!(stamp("1:"), None);
    }

    #[test]
    fn a_repeating_part_is_the_same_part_from_either_end() {
        // B marked before A is the same part, and a part of no length repeats nothing
        assert_eq!(repeat_span(true, Some(70.0), Some(20.0)), Some((20.0, 70.0)));
        assert_eq!(repeat_span(true, Some(20.0), None), None);
        assert_eq!(repeat_span(false, Some(20.0), Some(70.0)), None);
        assert_eq!(repeat_span(true, Some(70.0), Some(70.05)), None);
    }

    #[test]
    fn timestamps_and_parts_come_back_from_the_card_in_order() {
        // what is written to cues.txt and loops.txt is what loads from them
        let mut cues: HashMap<String, Vec<f32>> = HashMap::new();
        cues.insert("b/Two.mp3".into(), vec![95.5, 12.25]);
        cues.insert("a/One.mp3".into(), vec![7.0]);
        let text = cues_text(&cues);
        assert_eq!(text.lines().count(), 3);
        let back = cues_from(&text);
        assert_eq!(back["a/One.mp3"], vec![7.0]);
        assert_eq!(back["b/Two.mp3"], vec![12.25, 95.5]);
        // a line that isn't a place in a song is left out rather than taking the file down with it
        assert!(cues_from("a/One.mp3\tnonsense\nnot a line\n").is_empty());

        let mut loops: HashMap<String, Vec<(f32, f32)>> = HashMap::new();
        loops.insert("a/One.mp3".into(), vec![(30.0, 60.0), (5.0, 9.5)]);
        let back = loops_from(&loops_text(&loops));
        assert_eq!(back["a/One.mp3"], vec![(5.0, 9.5), (30.0, 60.0)]);
        // a part that starts and ends in the same place is not kept
        assert!(loops_from("a/One.mp3\t4\t4\n").is_empty());
    }

    #[test]
    fn the_dj_lane_draws_a_song_with_timestamps_and_a_part() {
        // the timeline is painted by hand, so it gets a frame of its own to show it doesn't
        // choke on a song of no known length or on marks at both ends
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(600.0, 200.0));
        let mut frames = 0;
        for (total, cues, part, now) in [
            (215.0, vec![12.5, 60.0, 190.0], Some((30.0, 75.5)), 42.0),
            (0.0, vec![], None, 0.0),
            (600.0, vec![0.0, 600.0], Some((0.0, 600.0)), 600.0),
        ] {
            let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(540.0, 96.0), egui::Sense::click());
                    dj_lane(ui, rect, total, &cues, part, now);
                    frames += 1;
                });
            });
        }
        assert_eq!(frames, 3);
    }

    #[test]
    fn the_dj_page_draws_without_a_song_playing() {
        // the page has to draw with nothing playing, a song that has never played and no marks at
        // all, since that is what it is opened to the first time. The fonts the app installs
        // (the semibold family) have to be there first, as they are in main()
        let mut app = App::new();
        app.songs = vec![song("Chorus", "Some Body", &["Some Body"])];
        app.songs[0].key = "Chorus.mp3".into();
        app.songs[0].path = std::path::PathBuf::from("/nowhere/Chorus.mp3");
        app.view = View::Dj;
        let ctx = egui::Context::default();
        ctx.set_fonts(ui::font_definitions());
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1100.0, 800.0));
        let mut drawn = 0;
        for _ in 0..2 {
            let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| app.dj_page(ui, ctx));
                drawn += 1;
            });
        }
        assert_eq!(drawn, 2);
        assert_eq!(app.now, None);
        // and with a part marked and no sink, nothing repeats and nothing is asked of the sound
        app.dj_a = Some(20.0);
        app.dj_b = Some(40.0);
        app.dj_on = true;
        app.dj_loop();
        assert!(app.dj_marked().is_some());
    }

    #[test]
    fn a_card_list_keeps_every_card_once_and_its_open_one_first() {
        // what is written to .card-player-card comes back in order, with blank lines and
        // duplicates (left by older versions or a hand edit) dropped
        let cards = cards_from("/Volumes/CARD A\n\n/Volumes/CARD B\n/Volumes/CARD A\n  /music/My Folder  \n");
        assert_eq!(cards, vec![PathBuf::from("/Volumes/CARD A"), PathBuf::from("/Volumes/CARD B"), PathBuf::from("/music/My Folder")]);
        assert_eq!(cards_text(&cards), "/Volumes/CARD A\n/Volumes/CARD B\n/music/My Folder");
        assert_eq!(cards_from(&cards_text(&cards)), cards);
        // an old one-path file still yields exactly one card
        assert_eq!(cards_from("/Volumes/D-V CARD\n"), vec![PathBuf::from("/Volumes/D-V CARD")]);
        assert!(cards_from("").is_empty());
    }

    // the arrow in a menu opens what it holds when it is clicked; a pointer on its way down the
    // menu used to open it, and the part that opened covered the rows below
    #[test]
    fn an_arrow_opens_on_a_click_and_never_on_the_pointer_passing_over_it() {
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
        let at = egui::pos2(40.0, 20.0);
        let button = |pressed: bool| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
        let frame = |events: Vec<egui::Event>| -> bool {
            let input = egui::RawInput { screen_rect: Some(screen), events, ..Default::default() };
            let mut open = false;
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    if fold_row(ui, "Genre", "genre") {
                        fold_body(ui, |ui| { ui.label("Pop"); });
                        open = true;
                    }
                });
            });
            open
        };
        frame(Vec::new());
        assert!(!frame(vec![egui::Event::PointerMoved(at)]), "the pointer passing over the row opened it");
        assert!(!frame(vec![egui::Event::PointerMoved(at)]));
        assert!(!frame(vec![button(true), button(false)]), "the click did not reach the row");
        assert!(frame(Vec::new()), "the click did not open the row");
        assert!(frame(vec![button(true), button(false)]));
        assert!(!frame(Vec::new()), "the second click did not close the row");
    }

    #[test]
    fn a_text_box_in_a_dialog_or_the_editor_counts_as_typing() {
        // Space, the digits and the arrows are left to the box that has focus, wherever it is:
        // the song search of the video picker and the visualizer editor's boxes included
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(500.0, 400.0));
        let fixes: HashMap<String, (String, String, String)> = HashMap::new();
        for id in ["video_find", "settings_spotify_client", "own_name", "own_code", "search", "some_other_box"] {
            let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
            let mut text = String::new();
            let mut counted = false;
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.add(egui::TextEdit::singleline(&mut text).id(egui::Id::new(id)));
                });
                ctx.memory_mut(|m| m.request_focus(egui::Id::new(id)));
                counted = typing(ctx, &fixes);
            });
            assert_eq!(counted, id != "some_other_box", "typing in {id}");
        }
    }

    #[test]
    fn the_track_keys_leave_the_arrows_alone_while_typing() {
        // Cmd or Ctrl + Left and Right move the cursor inside a text box, so they only change the
        // song when no box has focus
        let ctx = egui::Context::default();
        let arrow = egui::Event::Key { key: egui::Key::ArrowRight, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::COMMAND };
        let mut typed = None;
        let _ = ctx.run(egui::RawInput { events: vec![arrow.clone()], ..Default::default() }, |ctx| typed = chrome::shortcuts(ctx, true));
        assert_eq!(typed, None);
        let mut played = None;
        let _ = ctx.run(egui::RawInput { events: vec![arrow.clone()], ..Default::default() }, |ctx| played = chrome::shortcuts(ctx, false));
        assert_eq!(played, Some(chrome::Action::Next));
    }

    #[test]
    fn the_dj_marks_belong_to_one_song_and_leave_with_the_card() {
        let mut app = App::new();
        app.dj_key = "a.mp3".into();
        app.dj_a = Some(10.0);
        app.dj_b = Some(20.0);
        app.dj_on = true;
        app.dj_a_text = "0:10.0".into();
        app.dj_b_text = "0:20.0".into();
        app.dj_bind("a.mp3");
        assert_eq!(app.dj_marked(), Some((10.0, 20.0)));
        app.dj_bind("b.mp3");
        assert_eq!(app.dj_marked(), None);
        assert!(app.dj_a_text.is_empty() && app.dj_b_text.is_empty());
        app.dj_a = Some(5.0);
        app.dj_b = Some(9.0);
        app.dj_on = true;
        app.dj_clear();
        assert_eq!(app.dj_marked(), None);
        assert!(app.dj_key.is_empty() && app.dj_a_text.is_empty() && app.dj_b_text.is_empty());
    }

    #[test]
    fn the_visualizer_picker_names_the_one_it_wraps_to() {
        // with a visualizer of your own in the list, Previous from the first built-in wraps onto it
        // and the picker has to name it, not read a built-in that isn't there
        let owns = vec![own::Own { path: PathBuf::from("/nowhere/My visualizer.visual"), name: "My visualizer".into(), kind: own::Kind::Design(own::Design::default()) }];
        let ours = visualizer::NAMES.len();
        let last = ours - 1;
        assert_eq!(visualizer_name(&owns, 0), "01  Liquid chrome");
        assert_eq!(visualizer_name(&owns, last), format!("{:02}  {}", ours, visualizer::NAMES[last]));
        assert_eq!(visualizer_name(&owns, ours), "My visualizer");
        // an index past the end of the list still draws something rather than crashing
        assert_eq!(visualizer_name(&owns, ours + 3), "Your visualizer");
        assert_eq!(visualizer_name(&[], ours), "Your visualizer");
    }

    #[test]
    fn the_last_song_and_its_place_come_back_from_the_card() {
        let text = last_text("Folder/01 Intro.mp3", 83.456, 1.25);
        assert_eq!(text, "Folder/01 Intro.mp3\t83.46\t1.250\n");
        assert_eq!(last_from(&text), Some(("Folder/01 Intro.mp3".into(), 83.46, 1.25)));
        // a file from before the speed was kept reads as 1x, and a speed stays in the range the player offers
        assert_eq!(last_from("a.mp3\t12.5\n"), Some(("a.mp3".into(), 12.5, 1.0)));
        assert_eq!(last_from("a.mp3\t12.5\t99\n"), Some(("a.mp3".into(), 12.5, 5.0)));
        assert_eq!(last_from("a.mp3\t12.5\tnonsense\n"), Some(("a.mp3".into(), 12.5, 1.0)));
        // no song, just the speed: kept, so a speed picked before any song is back next time
        assert_eq!(last_from("\t0.00\t0.75\n"), Some((String::new(), 0.0, 0.75)));
        // anything that isn't a time is left out rather than resuming something wrong
        assert_eq!(last_from(""), None);
        assert_eq!(last_from("nonsense"), None);
        assert_eq!(last_from("a.mp3\tnonsense"), None);
        assert_eq!(last_from("a.mp3\t-4"), None);
        // a place in the first second, or in the last two, is not worth resuming at: it starts over
        assert_eq!(resume_at(30.0, 200.0), Some(30.0));
        assert_eq!(resume_at(197.0, 200.0), Some(197.0));
        assert_eq!(resume_at(0.4, 200.0), None);
        assert_eq!(resume_at(199.0, 200.0), None);
        assert_eq!(resume_at(5.0, 5.0), None);
        // a song whose length isn't known keeps the place that was saved
        assert_eq!(resume_at(199.0, 0.0), Some(199.0));
    }

    #[test]
    fn the_edit_details_window_draws_for_a_song_and_for_an_album() {
        // the window is drawn every frame while it is open and holds what was typed, so a song and
        // an album each get a frame with the boxes filled in from the card
        let mut app = App::new();
        app.songs = vec![song("Chorus", "Some Body", &["Some Body"]), song("Verse", "Some Body", &["Some Body"])];
        app.songs[0].key = "Chorus.mp3".into();
        app.songs[1].key = "Verse.mp3".into();
        app.songs[0].album = ("Record".into(), "Group".into());
        app.songs[1].album = ("Record".into(), "Group".into());
        let ctx = egui::Context::default();
        ctx.set_fonts(ui::font_definitions());
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1100.0, 800.0));
        let mut frame = |app: &mut App| {
            let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
            let _ = ctx.run(input, |ctx| app.edit_window(ctx));
        };
        app.edit_song(0);
        frame(&mut app);
        frame(&mut app);
        let edit = app.edit.as_ref().expect("the window stays open while it is drawn");
        assert!(!edit.whole_album);
        assert_eq!((edit.title.as_str(), edit.artist.as_str(), edit.album.as_str()), ("Chorus", "Some Body", "Record"));
        app.edit = None;
        app.edit_album(&("Record".into(), "Group".into()));
        frame(&mut app);
        let edit = app.edit.as_ref().expect("the album window stays open while it is drawn");
        assert!(edit.whole_album);
        assert_eq!(edit.songs.len(), 2);
        assert_eq!(edit.album, "Record");
    }

    #[test]
    fn the_volume_is_kept_in_the_settings_file() {
        // the volume is saved with the other settings, and an older file without the key keeps 0.8
        let prefs = ui::Prefs::from_text("accent=10 20 30\nvolume=0.35\n");
        assert_eq!(prefs.volume, 0.35);
        assert!(prefs.to_text().contains("volume=0.35\n"));
        assert_eq!(ui::Prefs::from_text("glass=0.6\n").volume, 0.8);
        assert_eq!(ui::Prefs::from_text("volume=5\n").volume, 1.0);
        assert_eq!(ui::Prefs::from_text("volume=-1\n").volume, 0.0);
    }

    #[test]
    fn the_speed_is_written_as_short_as_it_reads() {
        assert_eq!(speed_text(1.0), "1x");
        assert_eq!(speed_text(1.25), "1.25x");
        assert_eq!(speed_text(0.5), "0.5x");
        assert_eq!(speed_text(1.3), "1.3x");
        assert_eq!(speed_text(5.0), "5x");
        assert_eq!(speed_text(0.25), "0.25x");
        // a slider step lands on slightly-off floats; two decimals keep the label clean
        assert_eq!(speed_text(1.2500001), "1.25x");
        assert_eq!(speed_text(0.79999995), "0.8x");
        // the slider's steps are 0.025, so three decimals are shown when they matter
        assert_eq!(speed_text(1.025), "1.025x");
        assert_eq!(speed_text(1.05), "1.05x");
        assert_eq!(speed_text(1.075), "1.075x");
        assert_eq!(speed_text(2.0), "2x");
        assert_eq!(speed_text(1.0249999), "1.025x");
        // a speed saved with three decimals comes back the same
        let saved = last_text("a.mp3", 0.0, 1.075);
        assert_eq!(last_from(&saved), Some(("a.mp3".into(), 0.0, 1.075)));
    }

    #[test]
    fn a_cover_is_saved_under_its_own_name_and_format() {
        let png = include_bytes!("../assets/icon/cardify-256.png");
        assert_eq!(cover_file(png, "Record"), "Record.png");
        // characters a file name can't hold become spaces, and runs of spaces close up
        assert_eq!(cover_file(png, "  A/B: C?  "), "A B C.png");
        assert_eq!(cover_file(png, ""), "cover.png");
        // a picture whose format isn't one of the known ones is saved as jpg, the common one
        assert_eq!(cover_file(b"not a picture", "Track 1"), "Track 1.jpg");
    }

    #[test]
    fn a_picked_cover_comes_from_the_file_that_has_it() {
        // a song showing another song's picture has to read that song's file, not its own, even
        // when it comes first in the list; picks can also point at a song that borrows its picture
        let mut app = App::new();
        app.songs = vec![song("Borrower", "", &[]), song("Middle", "", &[]), song("Source", "", &[])];
        for (i, (key, art)) in [("Borrower.mp3", 10u64), ("Middle.mp3", 20), ("Source.mp3", 30)].iter().enumerate() {
            app.songs[i].key = key.to_string();
            app.songs[i].path = PathBuf::from(format!("/nowhere/{key}"));
            app.songs[i].art = *art;
        }
        app.art_picks.insert("Borrower.mp3".into(), "Middle.mp3".into());
        app.art_picks.insert("Middle.mp3".into(), "Source.mp3".into());
        app.apply_art_picks();
        assert_eq!(app.songs[0].art, 30);
        assert_eq!(app.songs[1].art, 30);
        assert_eq!(app.songs[2].art, 30);
        // the bytes are asked of Source's file, not the borrower's
        assert_eq!(app.art_song(30), Some(2));
        // a pick to a song that isn't on the card any more falls back to the song's own picture
        app.art_picks.insert("Borrower.mp3".into(), "Gone.mp3".into());
        app.apply_art_picks();
        assert_eq!(app.songs[0].art, art_of(&app.songs[0].path));
        // a pick in a circle leaves each song with its own picture instead of looping
        app.art_picks.insert("Borrower.mp3".into(), "Middle.mp3".into());
        app.art_picks.insert("Middle.mp3".into(), "Borrower.mp3".into());
        app.apply_art_picks();
        assert_eq!(app.songs[0].art, art_of(&app.songs[0].path));
        assert_eq!(app.songs[1].art, art_of(&app.songs[1].path));
    }

    #[test]
    fn enter_in_the_new_playlist_box_counts_before_the_box_is_drawn() {
        // a single-line box drops its focus on Enter while it is drawn, so the Enter has to be
        // read before the box; read after it, the key is never seen and the playlist was not made
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(500.0, 400.0));
        let id = egui::Id::new("new_playlist");
        let mut name = String::new();
        let mut frame = |events: Vec<egui::Event>| -> bool {
            let input = egui::RawInput { screen_rect: Some(screen), events, ..Default::default() };
            let mut entered = false;
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let focused = ctx.memory(|m| m.has_focus(id));
                    let enter = ctx.input(|i| i.key_pressed(egui::Key::Enter));
                    ui.add(egui::TextEdit::singleline(&mut name).id(id));
                    entered = focused && enter;
                });
            });
            entered
        };
        frame(Vec::new());
        ctx.memory_mut(|m| m.request_focus(id));
        assert!(!frame(Vec::new()));
        let enter = egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE };
        assert!(frame(vec![enter]), "Enter in the box was not seen");
        assert!(!ctx.memory(|m| m.has_focus(id)), "the box kept its focus after Enter, so the test is not holding the rule");
    }

    #[test]
    fn a_card_that_is_not_there_is_not_saved_as_a_spare() {
        // a write while the card is out must not leave a spare store holding only what was
        // written, which would hide the card's real file and overwrite it on the next write
        let missing = Path::new("/nowhere/cardify-test-card");
        assert!(store_save(missing, &[("last.txt".into(), "a.mp3\t0.00\t1.00\n".into())]).is_err());
        assert!(!spare_store(missing).exists());
    }

    #[test]
    fn an_answer_for_another_card_is_not_written_to_this_one() {
        // the Spotify request and the video copy run on their own threads; when the answer comes
        // back after another card was opened, it belongs to the old card and this card is left alone
        let mut app = App::new();
        app.root = PathBuf::from("/nowhere/cardify-test-a");
        app.playlists.insert("Gym".into(), vec![]);
        let (tx, rx) = mpsc::channel();
        app.spotify_tx = tx.clone();
        app.spotify_rx = rx;
        let list = || spotify::Playlist { name: "Gym".into(), cover: String::new(), tracks: vec![], total: 0 };
        tx.send(SpotifyDone::Linked("Gym".into(), PathBuf::from("/nowhere/cardify-test-b"), Ok(list()), Some(("access".into(), String::new())), None)).unwrap();
        app.spotify_done();
        assert!(app.linked.is_none());
        assert!(!app.spotify_links.contains_key("Gym"));
        // the fresh access token is this Mac's, not the card's, so it is kept either way
        assert_eq!(app.token.as_deref(), Some("access"));
        // the same card, but the playlist was deleted while Spotify was being asked: it is not brought back
        tx.send(SpotifyDone::Linked("Gym".into(), app.root.clone(), Ok(list()), None, None)).unwrap();
        app.playlists.remove("Gym");
        app.spotify_done();
        assert!(!app.playlists.contains_key("Gym"));
        assert!(app.linked.is_none());

        let (vtx, vrx) = mpsc::channel();
        app.video_tx = vtx.clone();
        app.video_rx = vrx;
        vtx.send((PathBuf::from("/nowhere/cardify-test-b"), "Song.mp3".into(), "Song.mp4".into(), Ok(()))).unwrap();
        app.finish_videos();
        assert!(app.videos.is_empty());
    }

    #[test]
    fn a_card_is_read_in_one_go_for_the_background_loader() {
        // the card used to be read bit by bit on the window's own thread; it is now read whole on a
        // thread of its own, and the reader must find everything the window used to read for itself
        let dir = std::env::temp_dir().join(format!("cardify-load-card-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("Album")).unwrap();
        fs::write(dir.join("Album/01 One.mp3"), []).unwrap();
        fs::write(dir.join("Album/02 Two.mp3"), []).unwrap();
        let store: String = [
            ("liked.txt", "Album/02 Two.mp3\n"),
            ("playlists.txt", "Gym\tAlbum/01 One.mp3\n"),
            ("playlist-order.txt", "Gym\n"),
            ("last.txt", "Album/02 Two.mp3\t83.46\t1.250\n"),
        ].iter().map(|(name, text)| format!("## cardify: {name}\n{text}")).collect();
        fs::write(dir.join("cardify.txt"), store).unwrap();
        let data = load_card(&dir);
        assert_eq!(data.songs.len(), 2);
        let one = &data.songs[0];
        assert_eq!(one.key, "Album/01 One.mp3");
        assert_eq!(one.name, "01 One");
        assert_eq!(one.folder, "Album");
        assert_eq!(one.album.0, "Album");
        assert_eq!(one.orig, one.album);
        assert_eq!(one.art, art_of(&one.path));
        assert!(data.liked.contains("Album/02 Two.mp3"));
        assert_eq!(data.playlists.get("Gym").map(Vec::as_slice), Some(["Album/01 One.mp3".to_string()].as_slice()));
        assert_eq!(data.playlist_order, vec!["Gym".to_string()]);
        assert!(data.cues.is_empty() && data.loops.is_empty() && data.clips.is_empty());
        assert_eq!(data.last, Some(("Album/02 Two.mp3".into(), 83.46, 1.25, 0.0)));
        let _ = fs::remove_dir_all(&dir);
    }
}
