//! Windows 11 记事本的 Rust 复刻版。

mod action;
mod app;
mod dialogs;
mod document;
mod editor;
mod findbar;
mod fonts;
mod icons;
mod menubar;
mod search;
mod session;
mod statusbar;
mod theme;
mod titlebar;
mod widgets;

use eframe::egui;

fn main() -> eframe::Result<()> {
    // 支持 notepad 文件 直接打开，供桌面环境的“用记事本打开”使用。
    let initial: Option<std::path::PathBuf> = std::env::args()
        .skip(1)
        .find(|arg| !arg.starts_with('-'))
        .map(std::path::PathBuf::from);
    let standalone = std::env::var_os("NOTEPAD_SHOT").is_some()
        || std::env::var_os("NOTEPAD_NEW_WINDOW").is_some()
        || initial.is_some();
    let session = if standalone {
        None
    } else {
        session::Session::load()
    };
    let size = session
        .as_ref()
        .map(|s| (s.width, s.height))
        .filter(|(w, h)| *w >= 520.0 && *h >= 380.0)
        .unwrap_or((1100.0, 720.0));

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("记事本")
            .with_inner_size([size.0, size.1])
            .with_min_inner_size([520.0, 380.0])
            .with_decorations(false)
            .with_transparent(true)
            .with_resizable(true)
            .with_app_id("notepad"),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };

    eframe::run_native(
        "记事本",
        options,
        Box::new(move |cc| {
            Ok(Box::new(app::Notepad::new(
                cc, session, standalone, initial,
            )))
        }),
    )
}
