use crate::{chrome, load_prefs, ui, zoom_file, App};
use eframe::egui;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use winit::platform::android::activity::AndroidApp;

pub mod rfd {
    use std::path::PathBuf;

    pub struct FileDialog;

    impl FileDialog {
        pub fn new() -> Self { FileDialog }
        pub fn add_filter(self, _name: &str, _extensions: &[&str]) -> Self { self }
        pub fn pick_folder(self) -> Option<PathBuf> {
            super::open_folder_picker();
            None
        }
        pub fn pick_file(self) -> Option<PathBuf> { None }
        pub fn pick_files(self) -> Option<Vec<PathBuf>> { None }
        pub fn set_file_name(self, _name: &str) -> Self { self }
        pub fn save_file(self) -> Option<PathBuf> { None }
    }
}

#[allow(dead_code)]
pub mod souvlaki {
    use std::time::Duration;

    pub struct PlatformConfig<'a> {
        pub dbus_name: &'a str,
        pub display_name: &'a str,
        pub hwnd: Option<*mut std::ffi::c_void>,
    }

    pub enum SeekDirection { Forward, Backward }

    pub struct MediaPosition(pub Duration);

    pub enum MediaControlEvent {
        Toggle, Play, Pause, Previous, Next, Stop,
        Seek(SeekDirection),
        SeekBy(SeekDirection, Duration),
        SetPosition(MediaPosition),
        Other,
    }

    #[derive(Default)]
    pub struct MediaMetadata<'a> {
        pub title: Option<&'a str>,
        pub artist: Option<&'a str>,
        pub album: Option<&'a str>,
    }

    pub enum MediaPlayback {
        Playing { progress: Option<()> },
        Paused { progress: Option<()> },
    }

    pub struct MediaControls;

    impl MediaControls {
        pub fn new(_config: PlatformConfig) -> Result<Self, ()> { Err(()) }
        pub fn attach<F: Fn(MediaControlEvent) + Send + 'static>(&mut self, _handler: F) -> Result<(), ()> { Err(()) }
        pub fn set_metadata(&mut self, _metadata: MediaMetadata) -> Result<(), ()> { Ok(()) }
        pub fn set_playback(&mut self, _playback: MediaPlayback) -> Result<(), ()> { Ok(()) }
    }
}

static PICKER: Mutex<Option<PathBuf>> = Mutex::new(None);

fn open_folder_picker() {
    let start = PathBuf::from("/storage");
    *PICKER.lock().unwrap_or_else(|e| e.into_inner()) = Some(start);
}

fn shown_name(path: &std::path::Path) -> String {
    match path.to_str() {
        Some("/storage") => "This phone and its cards".into(),
        Some("/storage/emulated/0") => "Phone storage".into(),
        _ => path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
    }
}

fn folders_in(dir: &std::path::Path) -> Vec<PathBuf> {
    if dir == std::path::Path::new("/storage") {
        let mut roots = vec![PathBuf::from("/storage/emulated/0")];
        for e in fs::read_dir(dir).into_iter().flatten().flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name != "emulated" && name != "self" && e.path().is_dir() { roots.push(e.path()); }
        }
        return roots;
    }
    let mut found: Vec<PathBuf> = fs::read_dir(dir).into_iter().flatten().flatten()
        .filter(|e| !e.file_name().to_string_lossy().starts_with('.') && e.path().is_dir())
        .map(|e| e.path())
        .collect();
    found.sort_by_key(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()));
    found
}

pub fn folder_window(ctx: &egui::Context) -> Option<PathBuf> {
    let current = PICKER.lock().unwrap_or_else(|e| e.into_inner()).clone()?;
    let mut open = true;
    let mut next = None;
    let mut chosen = None;
    ui::dialog(ctx, "Open a music folder", &mut open, 420.0, |ui| {
        ui.label(egui::RichText::new(shown_name(&current)).font(ui::strong(14.0)));
        if current.as_os_str() != "/storage" {
            ui.horizontal(|ui| {
                if ui::pill(ui, Some(ui::Icon::ChevronLeft), "Up", false).clicked() {
                    next = current.parent().map(|p| if p == std::path::Path::new("/storage/emulated") { PathBuf::from("/storage") } else { p.to_path_buf() });
                }
                if ui::pill(ui, Some(ui::Icon::Check), "Open this folder", true).clicked() { chosen = Some(current.clone()); }
            });
        }
        let inside = folders_in(&current);
        egui::ScrollArea::vertical().max_height(360.0).auto_shrink([false, true]).show(ui, |ui| {
            if inside.is_empty() {
                ui.label(egui::RichText::new("No folders here. If you expected some, allow Cardify to read your music in the phone's settings.").color(ui.visuals().weak_text_color()));
            }
            for dir in inside {
                if ui::nav(ui, ui::Icon::Folder, &shown_name(&dir), false).clicked() { next = Some(dir); }
            }
        });
    });
    let mut picker = PICKER.lock().unwrap_or_else(|e| e.into_inner());
    if !open || chosen.is_some() { *picker = None; } else if let Some(dir) = next { *picker = Some(dir); }
    chosen
}

fn sdk_version(env: &mut jni::JNIEnv) -> i32 {
    let sdk = env.get_static_field("android/os/Build$VERSION", "SDK_INT", "I").and_then(|v| v.i());
    clear_java_error(env);
    sdk.unwrap_or(26)
}

fn clear_java_error(env: &mut jni::JNIEnv) {
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_describe();
        let _ = env.exception_clear();
    }
}

fn logcat(priority: i32, text: &str) {
    #[link(name = "log")]
    extern "C" {
        fn __android_log_write(prio: i32, tag: *const std::os::raw::c_char, text: *const std::os::raw::c_char) -> i32;
    }
    let tag = std::ffi::CString::new("Cardify").unwrap_or_default();
    let text = std::ffi::CString::new(text.replace('\0', " ")).unwrap_or_default();
    unsafe { __android_log_write(priority, tag.as_ptr(), text.as_ptr()); }
}

fn ask_for_music(app: &AndroidApp) -> Result<(), jni::errors::Error> {
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) }?;
    let mut env = vm.attach_current_thread()?;
    let activity = unsafe { jni::objects::JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };
    let wanted: &[&str] = if sdk_version(&mut env) >= 33 {
        &["android.permission.READ_MEDIA_AUDIO", "android.permission.READ_MEDIA_VIDEO", "android.permission.READ_MEDIA_IMAGES"]
    } else {
        &["android.permission.READ_EXTERNAL_STORAGE"]
    };
    let list = env.new_object_array(wanted.len() as i32, "java/lang/String", jni::objects::JObject::null())?;
    for (n, name) in wanted.iter().enumerate() {
        let text = env.new_string(name)?;
        env.set_object_array_element(&list, n as i32, text)?;
    }
    let asked = env.call_method(&activity, "requestPermissions", "([Ljava/lang/String;I)V", &[(&list).into(), 1.into()]);
    clear_java_error(&mut env);
    asked.map(|_| ())
}

#[no_mangle]
fn android_main(app: AndroidApp) {
    std::panic::set_hook(Box::new(|info| logcat(6, &format!("Cardify stopped: {info}"))));
    logcat(4, "Cardify starting");
    if let Some(dir) = app.internal_data_path() { std::env::set_var("HOME", dir); }
    if let Err(e) = ask_for_music(&app) { logcat(5, &format!("Couldn't ask for the music permission: {e}")); }
    let options = eframe::NativeOptions {
        event_loop_builder: Some(Box::new(move |builder| {
            use winit::platform::android::EventLoopBuilderExtAndroid;
            builder.with_android_app(app);
        })),
        viewport: egui::ViewportBuilder::default().with_title("Cardify"),
        ..Default::default()
    };
    let _ = load_prefs();
    let started = eframe::run_native("Cardify", options, Box::new(|cc| {
        ui::install_fonts(&cc.egui_ctx);
        chrome::install_native_menu(cc.egui_ctx.clone());
        let zoom = fs::read_to_string(zoom_file()).ok().and_then(|z| z.trim().parse::<f32>().ok()).unwrap_or(1.0);
        cc.egui_ctx.set_zoom_factor(zoom.clamp(0.5, 3.0));
        Box::new(App::new())
    }));
    if let Err(e) = started { logcat(6, &format!("Cardify could not start: {e}")); }
}
