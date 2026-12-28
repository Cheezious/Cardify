use crate::ui;
use eframe::egui::{self, Color32, CursorIcon, ResizeDirection, Sense, Vec2, ViewportCommand};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page { Home, ForYou, Visualizer, Liked, Recent, Albums, Artists, Videos, Podcasts, Dj }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    OpenCard, Refresh, Appearance, NewPlaylist, PlayPause, Stop, Next, Previous, Forward, Back, Shuffle, Repeat,
    VolumeUp, VolumeDown, Go(Page), About, Quit, Minimize, Zoom, Fullscreen, Mini,
}

fn command_key() -> &'static str { if cfg!(target_os = "macos") { "Cmd" } else { "Ctrl" } }

pub fn menu_bar(ui: &mut egui::Ui, shuffle: bool, repeat: bool, compact: bool) -> Option<Action> {
    let mut chosen = None;
    let key = command_key();
    let mut item = |ui: &mut egui::Ui, text: &str, shortcut: &str, action: Action| {
        if ui.add(egui::Button::new(text).shortcut_text(shortcut)).clicked() {
            chosen = Some(action);
            ui.close_menu();
        }
    };
    let mut menus = |ui: &mut egui::Ui| {
        ui.menu_button("File", |ui| {
            ui.set_min_width(220.0);
            item(ui, "Open Music Card...", &format!("{key}+O"), Action::OpenCard);
            item(ui, "Refresh Card", &format!("{key}+R"), Action::Refresh);
            item(ui, "New Playlist", &format!("{key}+N"), Action::NewPlaylist);
            ui.separator();
            item(ui, "Settings...", &format!("{key}+,"), Action::Appearance);
            ui.separator();
            item(ui, "Quit", &format!("{key}+Q"), Action::Quit);
        });
        ui.menu_button("Playback", |ui| {
            ui.set_min_width(220.0);
            item(ui, "Play / Pause", "Space", Action::PlayPause);
            item(ui, "Stop", "", Action::Stop);
            item(ui, "Next", &format!("{key}+Right"), Action::Next);
            item(ui, "Previous", &format!("{key}+Left"), Action::Previous);
            ui.separator();
            item(ui, "Forward 5 Seconds", "Right", Action::Forward);
            item(ui, "Back 5 Seconds", "Left", Action::Back);
            ui.separator();
            item(ui, if shuffle { "Shuffle: On" } else { "Shuffle: Off" }, &format!("{key}+S"), Action::Shuffle);
            item(ui, if repeat { "Repeat: On" } else { "Repeat: Off" }, "", Action::Repeat);
            ui.separator();
            item(ui, "Volume Up", &format!("{key}+Up"), Action::VolumeUp);
            item(ui, "Volume Down", &format!("{key}+Down"), Action::VolumeDown);
        });
        ui.menu_button("View", |ui| {
            ui.set_min_width(220.0);
            item(ui, "Home", &format!("{key}+1"), Action::Go(Page::Home));
            item(ui, "Made For You", &format!("{key}+2"), Action::Go(Page::ForYou));
            item(ui, "Visualizer", &format!("{key}+3"), Action::Go(Page::Visualizer));
            item(ui, "Liked Songs", &format!("{key}+4"), Action::Go(Page::Liked));
            item(ui, "Recently Played", &format!("{key}+5"), Action::Go(Page::Recent));
            item(ui, "Albums", &format!("{key}+6"), Action::Go(Page::Albums));
            item(ui, "Artists", &format!("{key}+7"), Action::Go(Page::Artists));
            item(ui, "Music Videos", &format!("{key}+8"), Action::Go(Page::Videos));
            item(ui, "Podcasts", &format!("{key}+9"), Action::Go(Page::Podcasts));
            item(ui, "DJ Mode", &format!("{key}+Shift+D"), Action::Go(Page::Dj));
            ui.separator();
            item(ui, "Mini Player", &format!("{key}+Shift+M"), Action::Mini);
            item(ui, "Full Screen", "F11", Action::Fullscreen);
        });
        ui.menu_button("Window", |ui| {
            ui.set_min_width(200.0);
            item(ui, "Minimize", "", Action::Minimize);
            item(ui, "Zoom", "", Action::Zoom);
        });
        ui.menu_button("Help", |ui| {
            ui.set_min_width(200.0);
            item(ui, "About Cardify", "", Action::About);
        });
    };
    let tall = ui.available_height().max(32.0);
    ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), tall), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui::quiet_buttons(ui);
        ui.spacing_mut().button_padding = Vec2::new(9.0, 5.0);
        if compact { ui.menu_button("Menu", |ui| menus(ui)); } else { menus(ui); }
    });
    chosen
}

pub fn shortcuts(ctx: &egui::Context, typing: bool) -> Option<Action> {
    let c = egui::Modifiers::COMMAND;
    let keys = [
        (c, egui::Key::O, Action::OpenCard), (c, egui::Key::N, Action::NewPlaylist), (c, egui::Key::Comma, Action::Appearance),
        (c, egui::Key::Q, Action::Quit), (c, egui::Key::ArrowRight, Action::Next), (c, egui::Key::ArrowLeft, Action::Previous),
        (c, egui::Key::S, Action::Shuffle), (c, egui::Key::ArrowUp, Action::VolumeUp), (c, egui::Key::ArrowDown, Action::VolumeDown),
        (c, egui::Key::Num1, Action::Go(Page::Home)), (c, egui::Key::Num2, Action::Go(Page::ForYou)), (c, egui::Key::Num3, Action::Go(Page::Visualizer)),
        (c, egui::Key::Num4, Action::Go(Page::Liked)), (c, egui::Key::Num5, Action::Go(Page::Recent)), (c, egui::Key::Num6, Action::Go(Page::Albums)),
        (c, egui::Key::Num7, Action::Go(Page::Artists)), (c, egui::Key::Num8, Action::Go(Page::Videos)),
        (c, egui::Key::Num9, Action::Go(Page::Podcasts)),
        (egui::Modifiers::NONE, egui::Key::F11, Action::Fullscreen),
        (egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::D, Action::Go(Page::Dj)),
        (egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::M, Action::Mini),
    ];
    let arrow = |k: egui::Key| matches!(k, egui::Key::ArrowLeft | egui::Key::ArrowRight | egui::Key::ArrowUp | egui::Key::ArrowDown);
    keys.into_iter().filter(|(_, k, _)| !(typing && arrow(*k)))
        .find(|(m, k, _)| ctx.input_mut(|i| i.consume_key(*m, *k))).map(|(_, _, a)| a)
}

pub fn caption_buttons(ui: &mut egui::Ui) {
    let maximized = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
    let button = |ui: &mut egui::Ui, draw: &dyn Fn(&egui::Painter, egui::Rect, Color32), danger: bool| {
        let (rect, hit) = ui.allocate_exact_size(Vec2::new(40.0, 30.0), Sense::click());
        if hit.hovered() {
            let fill = if danger { Color32::from_rgb(220, 50, 60) } else { ui.visuals().widgets.hovered.weak_bg_fill };
            ui.painter().rect_filled(rect, 8.0, fill);
        }
        let ink = if hit.hovered() && danger { Color32::WHITE } else { ui.visuals().text_color() };
        draw(ui.painter(), rect.shrink2(Vec2::new(14.0, 9.0)), ink);
        hit
    };
    let stroke = |c: Color32| egui::Stroke::new(1.3_f32, c);
    if button(ui, &|p, r, c| { p.line_segment([r.left_top(), r.right_bottom()], stroke(c)); p.line_segment([r.right_top(), r.left_bottom()], stroke(c)); }, true)
        .on_hover_text("Close").clicked() {
        ui.ctx().send_viewport_cmd(ViewportCommand::Close);
    }
    if button(ui, &|p, r, c| {
        if maximized {
            p.rect_stroke(r.shrink(1.5).translate(Vec2::new(-1.5, 1.5)), 1.5, stroke(c));
            p.line_segment([r.left_top() + Vec2::new(1.5, 0.0), r.right_top()], stroke(c));
            p.line_segment([r.right_top(), r.right_bottom() - Vec2::new(0.0, 1.5)], stroke(c));
        } else {
            p.rect_stroke(r, 1.5, stroke(c));
        }
    }, false).on_hover_text(if maximized { "Restore" } else { "Maximize" }).clicked() {
        ui.ctx().send_viewport_cmd(ViewportCommand::Maximized(!maximized));
    }
    if button(ui, &|p, r, c| { p.line_segment([r.left_center(), r.right_center()], stroke(c)); }, false).on_hover_text("Minimize").clicked() {
        ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true));
    }
}

pub fn drag_bar(ui: &egui::Ui, rect: egui::Rect) {
    let hit = ui.interact(rect, egui::Id::new("cardify_title_drag"), Sense::click_and_drag());
    if hit.double_clicked() {
        let maximized = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
        ui.ctx().send_viewport_cmd(ViewportCommand::Maximized(!maximized));
    } else if hit.drag_started_by(egui::PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }
}

pub fn resize_edges(ctx: &egui::Context) {
    if ctx.input(|i| i.viewport().maximized.unwrap_or(false) || i.viewport().fullscreen.unwrap_or(false)) { return; }
    let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else { return };
    let screen = ctx.screen_rect();
    let edge = 6.0;
    let (w, e, n, s) = (pos.x < screen.left() + edge, pos.x > screen.right() - edge, pos.y < screen.top() + edge, pos.y > screen.bottom() - edge);
    let direction = match (n, s, w, e) {
        (true, _, true, _) => ResizeDirection::NorthWest,
        (true, _, _, true) => ResizeDirection::NorthEast,
        (_, true, true, _) => ResizeDirection::SouthWest,
        (_, true, _, true) => ResizeDirection::SouthEast,
        (true, ..) => ResizeDirection::North,
        (_, true, ..) => ResizeDirection::South,
        (_, _, true, _) => ResizeDirection::West,
        (_, _, _, true) => ResizeDirection::East,
        _ => return,
    };
    ctx.set_cursor_icon(match direction {
        ResizeDirection::North | ResizeDirection::South => CursorIcon::ResizeVertical,
        ResizeDirection::East | ResizeDirection::West => CursorIcon::ResizeHorizontal,
        ResizeDirection::NorthWest | ResizeDirection::SouthEast => CursorIcon::ResizeNwSe,
        ResizeDirection::NorthEast | ResizeDirection::SouthWest => CursorIcon::ResizeNeSw,
    });
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
    }
}

pub fn about(ctx: &egui::Context, open: &mut bool) {
    crate::ui::dialog(ctx, "About Cardify", open, 360.0, |ui| {
        ui.vertical_centered(|ui| {
            let mark = ui::brand_mark(ctx);
            ui.add(egui::Image::new(egui::load::SizedTexture::new(mark.id(), Vec2::new(92.0, 80.0))));
            ui.label(egui::RichText::new("Cardify").font(ui::strong(22.0)).color(ui.visuals().strong_text_color()));
            ui.label(format!("Version {}", env!("CARGO_PKG_VERSION")));
            ui.add_space(6.0);
            ui.label("A music player for a memory card full of songs.");
            ui.add_space(6.0);
            ui.label(egui::RichText::new("Music videos are played by FFmpeg, licensed LGPL-2.1-or-later and shipped beside the app with its licence and source. Interface type: Inter, SIL Open Font License 1.1.").size(12.0).color(ui.visuals().weak_text_color()));
        });
    });
}

#[cfg(target_os = "macos")]
mod native {
    use super::{Action, Page};
    use muda::accelerator::{Accelerator, Code, Modifiers};
    use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
    use std::sync::Mutex;

    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());

    const ITEMS: [(&str, Action); 24] = [
        ("open", Action::OpenCard), ("refresh", Action::Refresh), ("new-playlist", Action::NewPlaylist), ("appearance", Action::Appearance),
        ("play", Action::PlayPause), ("stop", Action::Stop), ("next", Action::Next), ("previous", Action::Previous),
        ("forward", Action::Forward), ("back", Action::Back), ("shuffle", Action::Shuffle), ("repeat", Action::Repeat),
        ("home", Action::Go(Page::Home)), ("for-you", Action::Go(Page::ForYou)), ("visualizer", Action::Go(Page::Visualizer)),
        ("liked", Action::Go(Page::Liked)), ("recent", Action::Go(Page::Recent)), ("albums", Action::Go(Page::Albums)),
        ("artists", Action::Go(Page::Artists)), ("videos", Action::Go(Page::Videos)), ("podcasts", Action::Go(Page::Podcasts)),
        ("dj", Action::Go(Page::Dj)), ("volume-up", Action::VolumeUp), ("mini", Action::Mini),
    ];

    fn entry(id: &str, text: &str, key: Option<(Modifiers, Code)>) -> MenuItem {
        MenuItem::with_id(id, text, true, key.map(|(m, c)| Accelerator::new(Some(m), c)))
    }

    pub fn install(ctx: eframe::egui::Context) {
        let cmd = Modifiers::SUPER;
        let menu = Menu::new();
        let app = Submenu::new("Cardify", true);
        let file = Submenu::new("File", true);
        let edit = Submenu::new("Edit", true);
        let playback = Submenu::new("Playback", true);
        let view = Submenu::new("View", true);
        let window = Submenu::new("Window", true);
        let help = Submenu::new("Help", true);
        let built = (|| -> muda::Result<()> {
            app.append_items(&[
                &PredefinedMenuItem::about(Some("About Cardify"), None), &PredefinedMenuItem::separator(),
                &entry("appearance", "Settings...", Some((cmd, Code::Comma))), &PredefinedMenuItem::separator(),
                &PredefinedMenuItem::services(None), &PredefinedMenuItem::separator(), &PredefinedMenuItem::hide(None),
                &PredefinedMenuItem::hide_others(None), &PredefinedMenuItem::show_all(None), &PredefinedMenuItem::separator(),
                &PredefinedMenuItem::quit(Some("Quit Cardify")),
            ])?;
            file.append_items(&[
                &entry("open", "Open Music Card...", Some((cmd, Code::KeyO))), &entry("refresh", "Refresh Card", Some((cmd, Code::KeyR))),
                &entry("new-playlist", "New Playlist", Some((cmd, Code::KeyN))), &PredefinedMenuItem::separator(),
                &PredefinedMenuItem::close_window(None),
            ])?;
            edit.append_items(&[
                &PredefinedMenuItem::undo(None), &PredefinedMenuItem::redo(None), &PredefinedMenuItem::separator(), &PredefinedMenuItem::cut(None),
                &PredefinedMenuItem::copy(None), &PredefinedMenuItem::paste(None), &PredefinedMenuItem::select_all(None),
            ])?;
            playback.append_items(&[
                &entry("play", "Play / Pause", None), &entry("stop", "Stop", None),
                &entry("next", "Next", Some((cmd, Code::ArrowRight))), &entry("previous", "Previous", Some((cmd, Code::ArrowLeft))),
                &PredefinedMenuItem::separator(), &entry("forward", "Forward 5 Seconds", None), &entry("back", "Back 5 Seconds", None),
                &PredefinedMenuItem::separator(), &entry("shuffle", "Shuffle", Some((cmd, Code::KeyS))), &entry("repeat", "Repeat", None),
                &PredefinedMenuItem::separator(), &entry("volume-up", "Volume Up", Some((cmd, Code::ArrowUp))),
                &entry("volume-down", "Volume Down", Some((cmd, Code::ArrowDown))),
            ])?;
            view.append_items(&[
                &entry("home", "Home", Some((cmd, Code::Digit1))), &entry("for-you", "Made For You", Some((cmd, Code::Digit2))),
                &entry("visualizer", "Visualizer", Some((cmd, Code::Digit3))), &entry("liked", "Liked Songs", Some((cmd, Code::Digit4))),
                &entry("recent", "Recently Played", Some((cmd, Code::Digit5))), &entry("albums", "Albums", Some((cmd, Code::Digit6))),
                &entry("artists", "Artists", Some((cmd, Code::Digit7))), &entry("videos", "Music Videos", Some((cmd, Code::Digit8))),
                &entry("podcasts", "Podcasts", Some((cmd, Code::Digit9))),
                &entry("dj", "DJ Mode", Some((cmd | Modifiers::SHIFT, Code::KeyD))),
                &PredefinedMenuItem::separator(), &entry("mini", "Mini Player", Some((cmd | Modifiers::SHIFT, Code::KeyM))), &PredefinedMenuItem::fullscreen(None),
            ])?;
            window.append_items(&[&PredefinedMenuItem::minimize(None), &PredefinedMenuItem::maximize(None)])?;
            help.append_items(&[&entry("about-cardify", "About Cardify", None)])?;
            menu.append_items(&[&app, &file, &edit, &playback, &view, &window, &help])?;
            Ok(())
        })();
        if built.is_err() { return; }
        menu.init_for_nsapp();
        window.set_as_windows_menu_for_nsapp();
        help.set_as_help_menu_for_nsapp();
        MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
            if let Ok(mut events) = EVENTS.lock() { events.push(event.id().0.clone()); }
            ctx.request_repaint();
        }));
        Box::leak(Box::new((menu, app, file, edit, playback, view, window, help)));
    }

    pub fn take() -> Vec<Action> {
        let ids: Vec<String> = EVENTS.lock().map(|mut e| e.drain(..).collect()).unwrap_or_default();
        ids.iter().filter_map(|id| match id.as_str() {
            "volume-down" => Some(Action::VolumeDown),
            "about-cardify" => Some(Action::About),
            other => ITEMS.iter().find(|(name, _)| *name == other).map(|(_, a)| *a),
        }).collect()
    }
}

#[cfg(target_os = "macos")]
pub use native::{install as install_native_menu, take as native_actions};

#[cfg(not(target_os = "macos"))]
pub fn install_native_menu(_: egui::Context) {}

#[cfg(not(target_os = "macos"))]
pub fn native_actions() -> Vec<Action> { Vec::new() }

pub fn uses_own_frame(desktop_frame: bool) -> bool {
    !cfg!(target_os = "macos") && !cfg!(target_os = "android") && !(cfg!(target_os = "linux") && desktop_frame)
}
