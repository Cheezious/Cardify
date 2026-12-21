// the "Liquid Glass" theme: Apple's glass behind the window, see-through panes on top
use eframe::egui::{self, Color32 as C};
use std::sync::atomic::{AtomicBool, Ordering};

pub const NAME: &str = "Liquid Glass";
static INSTALLED: AtomicBool = AtomicBool::new(false);

pub fn installed() -> bool { INSTALLED.load(Ordering::Relaxed) }

fn white(a: u8) -> C { C::from_rgba_unmultiplied(255, 255, 255, a) }

// one floating, rounded sheet
pub fn pane() -> egui::Frame {
    egui::Frame::none()
        .fill(C::from_rgba_unmultiplied(14, 18, 30, 115))
        .stroke(egui::Stroke::new(1.0_f32, white(45)))
        .rounding(egui::Rounding::same(18.0))
        .inner_margin(egui::Margin::same(12.0))
        .outer_margin(egui::Margin::same(5.0))
}

pub fn visuals() -> egui::Visuals {
    let mut v = egui::Visuals::dark();
    v.panel_fill = C::from_rgba_unmultiplied(14, 18, 30, 115);
    // menus and pop-ups stay nearly solid so they can be read
    v.window_fill = C::from_rgba_unmultiplied(30, 34, 48, 242);
    v.window_stroke = egui::Stroke::new(1.0_f32, white(50));
    v.window_rounding = egui::Rounding::same(16.0);
    v.menu_rounding = egui::Rounding::same(14.0);
    v.extreme_bg_color = C::from_black_alpha(90);
    v.faint_bg_color = white(10);
    v.override_text_color = Some(C::from_rgb(248, 249, 252));
    v.selection.bg_fill = C::from_rgb(70, 140, 255);
    v.selection.stroke = egui::Stroke::new(1.0_f32, C::WHITE);
    let w = &mut v.widgets;
    for (state, fill, edge) in [
        (&mut w.inactive, 24, 40),
        (&mut w.hovered, 48, 90),
        (&mut w.active, 70, 120),
        (&mut w.open, 48, 90),
    ] {
        state.bg_fill = white(fill);
        state.weak_bg_fill = white(fill);
        state.bg_stroke = egui::Stroke::new(1.0_f32, white(edge));
        state.rounding = egui::Rounding::same(12.0);
    }
    w.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, white(30));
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
