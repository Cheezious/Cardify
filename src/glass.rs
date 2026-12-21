// the "Liquid Glass" theme: Apple's glass behind the window, see-through panes on top
use eframe::egui::{self, Color32 as C};
use std::sync::atomic::{AtomicBool, Ordering};

pub const NAME: &str = "Liquid Glass";
static INSTALLED: AtomicBool = AtomicBool::new(false);

pub fn installed() -> bool { INSTALLED.load(Ordering::Relaxed) }

fn white(a: u8) -> C { C::from_rgba_unmultiplied(255, 255, 255, a) }

pub fn accent() -> C { C::from_rgb(250, 45, 72) }

// a floating sheet, for the sidebar and the player
pub fn sheet(round: f32) -> egui::Frame {
    egui::Frame::none()
        .fill(white(14))
        .stroke(egui::Stroke::new(1.0_f32, white(28)))
        .rounding(egui::Rounding::same(round))
        .inner_margin(egui::Margin::same(14.0))
        .outer_margin(egui::Margin::same(8.0))
}

// no box at all, for the top bar and the song list
pub fn open() -> egui::Frame {
    egui::Frame::none().inner_margin(egui::Margin::symmetric(18.0, 12.0))
}

// Apple's own system font, read from the Mac it runs on
pub fn font(ctx: &egui::Context) {
    static DONE: AtomicBool = AtomicBool::new(false);
    if DONE.swap(true, Ordering::Relaxed) { return; }
    let Ok(bytes) = std::fs::read("/System/Library/Fonts/SFNS.ttf") else { return };
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert("sf".into(), egui::FontData::from_owned(bytes));
    fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "sf".into());
    ctx.set_fonts(fonts);
}

pub fn visuals() -> egui::Visuals {
    let mut v = egui::Visuals::dark();
    // a dark tint over the glass keeps text readable
    v.panel_fill = C::from_rgba_unmultiplied(20, 20, 24, 150);
    v.window_fill = C::from_rgba_unmultiplied(40, 40, 46, 244);
    v.window_stroke = egui::Stroke::new(1.0_f32, white(36));
    v.window_rounding = egui::Rounding::same(14.0);
    v.menu_rounding = egui::Rounding::same(12.0);
    v.extreme_bg_color = white(18);
    v.faint_bg_color = white(8);
    v.selection.bg_fill = white(30);
    v.selection.stroke = egui::Stroke::new(1.0_f32, C::from_rgb(255, 80, 105));
    let w = &mut v.widgets;
    // buttons are bare until the pointer is on them
    for (state, fill, back) in [(&mut w.inactive, 0, 45), (&mut w.hovered, 28, 70), (&mut w.active, 45, 90), (&mut w.open, 28, 70)] {
        state.weak_bg_fill = white(fill);
        state.bg_fill = white(back);
        state.bg_stroke = egui::Stroke::NONE;
        state.fg_stroke = egui::Stroke::new(1.0_f32, C::from_rgb(242, 242, 247));
        state.rounding = egui::Rounding::same(10.0);
    }
    w.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, C::from_rgb(235, 235, 240));
    w.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, white(18));
    v
}

// slips an NSGlassEffectView in behind what egui draws; does nothing on older systems
#[cfg(target_os = "macos")]
pub fn install() {
    use objc2::runtime::{AnyClass, AnyObject};
    use objc2::{class, msg_send};
    use objc2_foundation::NSRect;

    if installed() { return; }
    let Some(glass_class) = AnyClass::get(c"NSGlassEffectView") else { return };
    // safe: called from egui's update, which runs on the main thread
    unsafe {
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        let windows: *mut AnyObject = msg_send![app, windows];
        let count: usize = msg_send![windows, count];
        if count == 0 { return; }
        let window: *mut AnyObject = msg_send![windows, objectAtIndex: 0usize];
        let content: *mut AnyObject = msg_send![window, contentView];
        if content.is_null() { return; }
        let parent: *mut AnyObject = msg_send![content, superview];
        if parent.is_null() { return; }
        let frame: NSRect = msg_send![content, frame];
        let glass: *mut AnyObject = msg_send![glass_class, new];
        let _: () = msg_send![glass, setFrame: frame];
        // grow with the window (width and height)
        let _: () = msg_send![glass, setAutoresizingMask: 18usize];
        // -1 is "below"
        let _: () = msg_send![parent, addSubview: glass, positioned: -1isize, relativeTo: content];
    }
    INSTALLED.store(true, Ordering::Relaxed);
}

#[cfg(not(target_os = "macos"))]
pub fn install() {}
