//! 模态对话框：提示框、保存确认、打开/另存为、字体、转到行。

use std::path::{Path, PathBuf};

use egui::{
    Align2, Color32, CornerRadius, FontId, Frame, Id, Order, Rect, Sense, Stroke, TextEdit, Ui,
    Vec2, pos2, vec2,
};

use crate::fonts::SystemFonts;
use crate::icons;
use crate::theme::{Palette, metrics};
use crate::widgets;

/// 保存确认的三种结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveChoice {
    Save,
    DontSave,
    Cancel,
}

/// 画一层遮罩，吃掉下层交互。
pub fn overlay(ctx: &egui::Context) {
    egui::Area::new(Id::unique("modal_overlay"))
        .order(Order::Middle)
        .fixed_pos(ctx.content_rect().min)
        .show(ctx, |ui| {
            let (rect, _) =
                ui.allocate_exact_size(ctx.content_rect().size(), Sense::click_and_drag());
            ui.painter()
                .rect_filled(rect, CornerRadius::ZERO, Color32::from_black_alpha(64));
            ui.allocate_rect(rect, Sense::click_and_drag());
        });
}

/// 把对话框尺寸限制在窗口内，避免小窗口下溢出。
fn fit(ctx: &egui::Context, size: Vec2) -> Vec2 {
    let available = ctx.content_rect().size() - vec2(28.0, 28.0);
    vec2(size.x.min(available.x), size.y.min(available.y))
}

fn panel(ctx: &egui::Context, id: &'static str, size: Vec2, palette: &Palette) -> Rect {
    let rect = Rect::from_center_size(ctx.content_rect().center(), size);
    egui::Area::new(Id::unique(id))
        .order(Order::Foreground)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            let (r, _) = ui.allocate_exact_size(size, Sense::hover());
            ui.painter().rect_filled(
                r.expand(10.0),
                CornerRadius::same(16),
                Color32::from_black_alpha(24),
            );
            ui.painter().rect_filled(
                r,
                CornerRadius::same(metrics::DIALOG_RADIUS),
                palette.content,
            );
            widgets::outline(ui.painter(), r, metrics::DIALOG_RADIUS, palette.stroke, 1.0);
        });
    rect
}

fn title_bar(ui: &mut Ui, rect: Rect, title: &str, palette: &Palette) -> bool {
    let font = FontId::proportional(16.0);
    ui.painter().text(
        pos2(rect.left() + 18.0, rect.center().y),
        Align2::LEFT_CENTER,
        title,
        font,
        palette.text,
    );
    let close_rect = Rect::from_center_size(
        pos2(rect.right() - 22.0, rect.center().y),
        Vec2::splat(30.0),
    );
    let close = widgets::hover_area(
        ui,
        close_rect,
        Id::unique(("dlg_close", title)),
        Sense::click(),
        None,
        Some(palette.hover),
        Some(palette.active),
        4,
    );
    icons::close(ui.painter(), close_rect, palette.text, 1.2);
    close.clicked()
}

/// 简单的提示框，返回是否点击了确定或关闭。
pub fn message(ctx: &egui::Context, title: &str, text: &str, palette: &Palette) -> bool {
    overlay(ctx);
    let size = fit(ctx, vec2(420.0, 190.0));
    let rect = panel(ctx, "dlg_message", size, palette);
    let mut dismissed = false;
    egui::Area::new(Id::unique("dlg_message_content"))
        .order(Order::Foreground)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            let (r, _) = ui.allocate_exact_size(size, Sense::hover());
            if title_bar(
                ui,
                Rect::from_min_size(r.min, vec2(r.width(), 46.0)),
                title,
                palette,
            ) {
                dismissed = true;
            }
            let body = r.shrink2(vec2(18.0, 0.0));
            ui.painter().text(
                pos2(body.left(), r.top() + 74.0),
                Align2::LEFT_TOP,
                text,
                FontId::proportional(14.0),
                palette.text,
            );
            let ok_rect = Rect::from_min_size(
                pos2(r.right() - 18.0 - 84.0, r.bottom() - 18.0 - 32.0),
                vec2(84.0, 32.0),
            );
            let ok = widgets::dialog_button(
                ui,
                ok_rect,
                Id::unique("msg_ok"),
                "确定",
                FontId::proportional(14.0),
                palette,
                true,
            );
            if ok.clicked() {
                dismissed = true;
            }
        });
    dismissed
}

/// 关闭未保存文档时的三选一对话框。
pub fn save_changes(ctx: &egui::Context, name: &str, palette: &Palette) -> Option<SaveChoice> {
    overlay(ctx);
    let size = fit(ctx, vec2(460.0, 200.0));
    let rect = panel(ctx, "dlg_save_changes", size, palette);
    let mut choice = None;
    egui::Area::new(Id::unique("dlg_save_content"))
        .order(Order::Foreground)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            let (r, _) = ui.allocate_exact_size(size, Sense::hover());
            if title_bar(
                ui,
                Rect::from_min_size(r.min, vec2(r.width(), 46.0)),
                "记事本",
                palette,
            ) {
                choice = Some(SaveChoice::Cancel);
            }
            ui.painter().text(
                pos2(r.left() + 18.0, r.top() + 72.0),
                Align2::LEFT_TOP,
                format!("是否要将更改保存到 {name}？"),
                FontId::proportional(14.0),
                palette.text,
            );
            let font = FontId::proportional(14.0);
            let mut x = r.right() - 18.0;
            let mut button = |ui: &mut Ui, label: &str, id: &'static str, primary: bool| {
                let w = 92.0;
                let rect =
                    Rect::from_min_size(pos2(x - w, r.bottom() - 18.0 - 32.0), vec2(w, 32.0));
                x -= w + 8.0;
                widgets::dialog_button(
                    ui,
                    rect,
                    Id::unique(id),
                    label,
                    font.clone(),
                    palette,
                    primary,
                )
            };
            let cancel = button(ui, "取消", "save_cancel", false);
            let dont = button(ui, "不保存", "save_dont", false);
            let save = button(ui, "保存", "save_yes", true);
            if cancel.clicked() {
                choice = Some(SaveChoice::Cancel);
            }
            if dont.clicked() {
                choice = Some(SaveChoice::DontSave);
            }
            if save.clicked() {
                choice = Some(SaveChoice::Save);
            }
        });
    choice
}

/// 两个按钮的确认框，返回 Some(true) 表示确认。
pub fn confirm(ctx: &egui::Context, title: &str, text: &str, palette: &Palette) -> Option<bool> {
    overlay(ctx);
    let size = fit(ctx, vec2(440.0, 200.0));
    let rect = panel(ctx, "dlg_confirm", size, palette);
    let mut result = None;
    let font = FontId::proportional(14.0);
    egui::Area::new(Id::unique("dlg_confirm_content"))
        .order(Order::Foreground)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            let (r, _) = ui.allocate_exact_size(size, Sense::hover());
            if title_bar(
                ui,
                Rect::from_min_size(r.min, vec2(r.width(), 46.0)),
                title,
                palette,
            ) {
                result = Some(false);
            }
            ui.painter().text(
                pos2(r.left() + 18.0, r.top() + 72.0),
                Align2::LEFT_TOP,
                text,
                font.clone(),
                palette.text,
            );
            let no_rect = Rect::from_min_size(
                pos2(r.right() - 18.0 - 84.0, r.bottom() - 18.0 - 32.0),
                vec2(84.0, 32.0),
            );
            let yes_rect = Rect::from_min_size(
                pos2(no_rect.left() - 8.0 - 84.0, no_rect.top()),
                vec2(84.0, 32.0),
            );
            let no = widgets::dialog_button(
                ui,
                no_rect,
                Id::unique("confirm_no"),
                "否",
                font.clone(),
                palette,
                false,
            );
            let yes = widgets::dialog_button(
                ui,
                yes_rect,
                Id::unique("confirm_yes"),
                "是",
                font.clone(),
                palette,
                true,
            );
            if no.clicked() {
                result = Some(false);
            }
            if yes.clicked() {
                result = Some(true);
            }
        });
    result
}

/// 打开/另存为对话框的状态。
#[derive(Debug)]
pub struct FileDialog {
    pub save: bool,
    pub dir: PathBuf,
    pub file_name: String,
    pub selected: Option<PathBuf>,
    pub show_all: bool,
    entries: Vec<EntryInfo>,
    pub needs_refresh: bool,
    pub error: Option<String>,
    pub focus_name: bool,
}

#[derive(Debug, Clone)]
struct EntryInfo {
    name: String,
    path: PathBuf,
    is_dir: bool,
    size: u64,
}

/// 文件对话框的返回值。
#[derive(Debug, Clone)]
pub enum FileResult {
    None,
    Cancel,
    Accept(PathBuf),
}

impl FileDialog {
    pub fn open() -> Self {
        let dir = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/"));
        let mut dialog = Self {
            save: false,
            dir,
            file_name: String::new(),
            selected: None,
            show_all: false,
            entries: Vec::new(),
            needs_refresh: true,
            error: None,
            focus_name: false,
        };
        dialog.refresh();
        dialog
    }

    pub fn save_as(name: &str, dir: Option<&Path>) -> Self {
        let mut dialog = Self {
            save: true,
            dir: dir.map_or_else(
                || dirs::home_dir().unwrap_or_else(|| PathBuf::from("/")),
                Path::to_path_buf,
            ),
            file_name: name.to_owned(),
            selected: None,
            show_all: true,
            entries: Vec::new(),
            needs_refresh: true,
            error: None,
            focus_name: true,
        };
        dialog.refresh();
        dialog
    }

    fn refresh(&mut self) {
        self.needs_refresh = false;
        let mut entries = Vec::new();
        match std::fs::read_dir(&self.dir) {
            Ok(read) => {
                for entry in read.flatten() {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    if name.starts_with('.') {
                        continue;
                    }
                    let Ok(meta) = entry.metadata() else { continue };
                    let is_dir = meta.is_dir();
                    if !is_dir && !self.show_all && !is_text_file(&name) {
                        continue;
                    }
                    entries.push(EntryInfo {
                        name,
                        path: entry.path(),
                        is_dir,
                        size: meta.len(),
                    });
                }
                entries.sort_by(|a, b| {
                    b.is_dir
                        .cmp(&a.is_dir)
                        .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
                });
                self.error = None;
            }
            Err(err) => {
                self.error = Some(format!("无法打开此文件夹：{err}"));
            }
        }
        self.entries = entries;
    }

    fn navigate(&mut self, dir: PathBuf) {
        self.dir = dir;
        self.selected = None;
        self.needs_refresh = true;
    }
}

fn is_text_file(name: &str) -> bool {
    let lower = name.to_lowercase();
    [
        ".txt", ".log", ".ini", ".md", ".json", ".csv", ".xml", ".yml", ".yaml", ".toml", ".rs",
        ".c", ".h", ".py", ".js", ".html", ".css", ".sh",
    ]
    .iter()
    .any(|ext| lower.ends_with(ext))
        || !lower.contains('.')
}

fn format_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    let value = bytes as f64;
    if value < KB {
        format!("{bytes} 字节")
    } else if value < KB * KB {
        format!("{:.1} KB", value / KB)
    } else {
        format!("{:.1} MB", value / (KB * KB))
    }
}

/// 绘制打开/另存为对话框。
pub fn file_dialog(ctx: &egui::Context, state: &mut FileDialog, palette: &Palette) -> FileResult {
    if state.needs_refresh {
        state.refresh();
    }
    overlay(ctx);
    let size = fit(ctx, vec2(700.0, 540.0));
    let rect = panel(ctx, "dlg_file", size, palette);
    let mut result = FileResult::None;
    let title = if state.save { "另存为" } else { "打开" };
    let font = FontId::proportional(14.0);

    egui::Area::new(Id::unique("dlg_file_content"))
        .order(Order::Foreground)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            let (r, _) = ui.allocate_exact_size(size, Sense::hover());
            if title_bar(
                ui,
                Rect::from_min_size(r.min, vec2(r.width(), 46.0)),
                title,
                palette,
            ) {
                result = FileResult::Cancel;
            }

            let body_top = r.top() + 54.0;
            let body_bottom = r.bottom() - 112.0;

            // 左侧快捷入口
            let nav_rect = Rect::from_min_max(
                pos2(r.left() + 14.0, body_top),
                pos2(r.left() + 168.0, body_bottom),
            );
            let shortcuts = [
                ("主页", dirs::home_dir()),
                ("桌面", dirs::home_dir().map(|d| d.join("Desktop"))),
                ("文档", dirs::home_dir().map(|d| d.join("Documents"))),
                ("下载", dirs::home_dir().map(|d| d.join("Downloads"))),
                ("根目录", Some(PathBuf::from("/"))),
            ];
            let mut y = nav_rect.top();
            for (label, path) in shortcuts {
                let Some(path) = path else { continue };
                let item =
                    Rect::from_min_size(pos2(nav_rect.left(), y), vec2(nav_rect.width(), 32.0));
                y += 34.0;
                let active = path == state.dir;
                let response = widgets::hover_area(
                    ui,
                    item,
                    Id::unique(("nav", label)),
                    Sense::click(),
                    active.then_some(palette.menu_hover),
                    Some(palette.hover),
                    Some(palette.active),
                    4,
                );
                let icon_rect = Rect::from_center_size(
                    pos2(item.left() + 16.0, item.center().y),
                    Vec2::splat(16.0),
                );
                icons::folder(ui.painter(), icon_rect, palette.text_weak, 1.2);
                ui.painter().text(
                    pos2(item.left() + 32.0, item.center().y),
                    Align2::LEFT_CENTER,
                    label,
                    font.clone(),
                    palette.text,
                );
                if response.clicked() {
                    state.navigate(path);
                }
            }

            // 右侧：路径栏 + 文件列表
            let list_rect = Rect::from_min_max(
                pos2(nav_rect.right() + 14.0, body_top),
                pos2(r.right() - 14.0, body_bottom),
            );
            let path_rect = Rect::from_min_size(list_rect.min, vec2(list_rect.width(), 30.0));
            ui.painter()
                .rect_filled(path_rect, CornerRadius::same(4), palette.window);
            widgets::outline(ui.painter(), path_rect, 4, palette.stroke, 1.0);
            let dir_text = state.dir.to_string_lossy();
            let galley = widgets::elide(
                ui,
                &dir_text,
                font.clone(),
                palette.text_weak,
                path_rect.width() - 16.0,
            );
            ui.painter().galley(
                pos2(
                    path_rect.left() + 8.0,
                    path_rect.center().y - galley.size().y / 2.0,
                ),
                galley,
                palette.text_weak,
            );
            let up_rect = Rect::from_center_size(
                pos2(path_rect.right() - 16.0, path_rect.center().y),
                Vec2::splat(22.0),
            );
            let up = widgets::hover_area(
                ui,
                up_rect,
                Id::unique("file_up"),
                Sense::click(),
                None,
                Some(palette.hover),
                Some(palette.active),
                4,
            );
            icons::arrow_up(ui.painter(), up_rect, palette.text_weak, 1.2);
            if up.clicked()
                && let Some(parent) = state.dir.parent()
            {
                state.navigate(parent.to_path_buf());
            }

            let rows_rect = Rect::from_min_max(
                pos2(list_rect.left(), path_rect.bottom() + 8.0),
                list_rect.max,
            );
            ui.painter()
                .rect_filled(rows_rect, CornerRadius::same(4), palette.content);
            widgets::outline(ui.painter(), rows_rect, 4, palette.stroke, 1.0);

            let mut navigate_to = None;
            let mut accept = None;
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(rows_rect.shrink(4.0))
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            egui::ScrollArea::vertical()
                .id_salt("file_list")
                .auto_shrink([false, false])
                .show(&mut child, |ui| {
                    if let Some(error) = &state.error {
                        ui.label(egui::RichText::new(error).color(palette.text_weak));
                    }
                    for (index, entry) in state.entries.iter().enumerate() {
                        let row = Rect::from_min_size(
                            pos2(ui.max_rect().left(), ui.cursor().top()),
                            vec2(ui.available_width(), 26.0),
                        );
                        ui.advance_cursor_after_rect(row);
                        let selected = state.selected.as_deref() == Some(entry.path.as_path());
                        let response = widgets::hover_area(
                            ui,
                            row,
                            Id::unique(("file_row", index)),
                            Sense::click(),
                            selected.then_some(palette.selection),
                            Some(palette.hover),
                            Some(palette.active),
                            4,
                        );
                        let icon_rect = Rect::from_center_size(
                            pos2(row.left() + 14.0, row.center().y),
                            Vec2::splat(15.0),
                        );
                        if entry.is_dir {
                            icons::folder(ui.painter(), icon_rect, palette.text_weak, 1.2);
                        } else {
                            icons::file(ui.painter(), icon_rect, palette.text_weak, 1.2);
                        }
                        let name_galley = widgets::elide(
                            ui,
                            &entry.name,
                            font.clone(),
                            palette.text,
                            row.width() - 140.0,
                        );
                        ui.painter().galley(
                            pos2(
                                row.left() + 26.0,
                                row.center().y - name_galley.size().y / 2.0,
                            ),
                            name_galley,
                            palette.text,
                        );
                        if !entry.is_dir {
                            ui.painter().text(
                                pos2(row.right() - 12.0, row.center().y),
                                Align2::RIGHT_CENTER,
                                format_size(entry.size),
                                FontId::proportional(12.0),
                                palette.text_weak,
                            );
                        }
                        if response.clicked() {
                            if entry.is_dir {
                                navigate_to = Some(entry.path.clone());
                            } else {
                                state.selected = Some(entry.path.clone());
                                state.file_name = entry.name.clone();
                            }
                        }
                        if response.double_clicked() && !entry.is_dir {
                            accept = Some(entry.path.clone());
                        }
                    }
                });

            if let Some(dir) = navigate_to {
                state.navigate(dir);
            }
            if let Some(path) = accept {
                result = FileResult::Accept(path);
            }

            // 底部：文件名 + 按钮
            let bottom_top = r.bottom() - 108.0;
            ui.painter().text(
                pos2(r.left() + 18.0, bottom_top + 4.0),
                Align2::LEFT_TOP,
                "文件名:",
                FontId::proportional(13.0),
                palette.text_weak,
            );
            let name_rect =
                Rect::from_min_size(pos2(r.left() + 18.0, bottom_top + 22.0), vec2(360.0, 30.0));
            let frame = Frame::new()
                .fill(palette.content)
                .stroke(Stroke::new(1.0, palette.stroke))
                .corner_radius(CornerRadius::same(4))
                .inner_margin(egui::Margin {
                    left: 8,
                    right: 8,
                    top: 5,
                    bottom: 5,
                });
            let name_response = ui.put(
                name_rect,
                TextEdit::singleline(&mut state.file_name)
                    .id(Id::unique("file_name"))
                    .frame(frame)
                    .font(FontId::proportional(14.0))
                    .text_color(palette.text)
                    .hint_text("文件名")
                    .desired_width(name_rect.width() - 16.0),
            );
            if state.focus_name {
                name_response.request_focus();
                state.focus_name = false;
            }

            let filter_text = if state.show_all {
                "所有文件 (*.*)"
            } else {
                "文本文档 (*.txt)"
            };
            let filter_rect = Rect::from_min_size(
                pos2(name_rect.right() + 12.0, name_rect.top()),
                vec2(r.right() - 18.0 - name_rect.right() - 12.0, 32.0),
            );
            let filter = widgets::dialog_button(
                ui,
                filter_rect,
                Id::unique("file_filter"),
                filter_text,
                FontId::proportional(13.0),
                palette,
                false,
            );
            if filter.clicked() {
                state.show_all = !state.show_all;
                state.needs_refresh = true;
            }

            let accept_label = if state.save { "保存" } else { "打开" };
            let accept_rect = Rect::from_min_size(
                pos2(r.right() - 18.0 - 92.0, r.bottom() - 12.0 - 30.0),
                vec2(92.0, 30.0),
            );
            let cancel_rect = Rect::from_min_size(
                pos2(accept_rect.left() - 8.0 - 92.0, accept_rect.top()),
                vec2(92.0, 30.0),
            );
            let cancel = widgets::dialog_button(
                ui,
                cancel_rect,
                Id::unique("file_cancel"),
                "取消",
                font.clone(),
                palette,
                false,
            );
            let accept_button = widgets::dialog_button(
                ui,
                accept_rect,
                Id::unique("file_accept"),
                accept_label,
                font.clone(),
                palette,
                true,
            );
            if cancel.clicked() {
                result = FileResult::Cancel;
            }
            let submitted = accept_button.clicked()
                || (name_response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
            if submitted {
                let name = state.file_name.trim();
                if !name.is_empty() {
                    let candidate = if Path::new(name).is_absolute() {
                        PathBuf::from(name)
                    } else {
                        state.dir.join(name)
                    };
                    result = FileResult::Accept(candidate);
                }
            }
        });
    result
}

/// 字体对话框状态。
#[derive(Debug)]
pub struct FontDialogState {
    pub family: String,
    pub style: String,
    pub size: f32,
    pub families: Vec<String>,
    pub styles: Vec<String>,
}

impl FontDialogState {
    pub fn new(family: &str, style: &str, size: f32, fonts: &SystemFonts) -> Self {
        let families = fonts.family_names();
        let styles = fonts.styles_of(family);
        Self {
            family: family.to_owned(),
            style: style.to_owned(),
            size,
            families,
            styles,
        }
    }
}

/// 字体对话框的返回值。
pub enum FontResult {
    None,
    Cancel,
    Accept {
        family: String,
        style: String,
        size: f32,
    },
}

fn list_box(
    ui: &mut Ui,
    rect: Rect,
    id_salt: &'static str,
    items: &[String],
    selected: Option<&str>,
    palette: &Palette,
) -> Option<String> {
    ui.painter()
        .rect_filled(rect, CornerRadius::same(4), palette.content);
    widgets::outline(ui.painter(), rect, 4, palette.stroke, 1.0);
    let mut chosen = None;
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect.shrink(3.0))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    egui::ScrollArea::vertical()
        .id_salt(id_salt)
        .auto_shrink([false, false])
        .show(&mut child, |ui| {
            for (index, item) in items.iter().enumerate() {
                let row = Rect::from_min_size(
                    pos2(ui.max_rect().left(), ui.cursor().top()),
                    vec2(ui.available_width(), 24.0),
                );
                ui.advance_cursor_after_rect(row);
                let is_selected = selected == Some(item.as_str());
                let response = widgets::hover_area(
                    ui,
                    row,
                    Id::unique((id_salt, index)),
                    Sense::click(),
                    is_selected.then_some(palette.selection),
                    Some(palette.hover),
                    Some(palette.active),
                    2,
                );
                let galley = widgets::elide(
                    ui,
                    item,
                    FontId::proportional(13.0),
                    palette.text,
                    row.width() - 12.0,
                );
                ui.painter().galley(
                    pos2(row.left() + 6.0, row.center().y - galley.size().y / 2.0),
                    galley,
                    palette.text,
                );
                if response.clicked() {
                    chosen = Some(item.clone());
                }
            }
        });
    chosen
}

/// 绘制字体对话框。
pub fn font_dialog(
    ctx: &egui::Context,
    state: &mut FontDialogState,
    fonts: &SystemFonts,
    palette: &Palette,
) -> FontResult {
    overlay(ctx);
    let size = fit(ctx, vec2(720.0, 500.0));
    let rect = panel(ctx, "dlg_font", size, palette);
    let mut result = FontResult::None;
    let font = FontId::proportional(14.0);
    let sizes: Vec<f32> = vec![
        8.0, 9.0, 10.0, 11.0, 12.0, 14.0, 16.0, 18.0, 20.0, 22.0, 24.0, 26.0, 28.0, 36.0, 48.0,
        72.0,
    ];

    egui::Area::new(Id::unique("dlg_font_content"))
        .order(Order::Foreground)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            let (r, _) = ui.allocate_exact_size(size, Sense::hover());
            if title_bar(
                ui,
                Rect::from_min_size(r.min, vec2(r.width(), 46.0)),
                "字体",
                palette,
            ) {
                result = FontResult::Cancel;
            }
            let top = r.top() + 62.0;
            let label_font = FontId::proportional(12.5);
            for (label, x, w) in [
                ("字体:", 18.0_f32, 300.0_f32),
                ("字形:", 330.0, 180.0),
                ("大小:", 522.0, 90.0),
            ] {
                ui.painter().text(
                    pos2(r.left() + x, top),
                    Align2::LEFT_TOP,
                    label,
                    label_font.clone(),
                    palette.text_weak,
                );
                let _ = w;
            }
            let list_top = top + 22.0;
            let list_bottom = r.bottom() - 140.0;
            let family_rect = Rect::from_min_max(
                pos2(r.left() + 18.0, list_top),
                pos2(r.left() + 18.0 + 300.0, list_bottom),
            );
            let style_rect = Rect::from_min_max(
                pos2(r.left() + 330.0, list_top),
                pos2(r.left() + 330.0 + 180.0, list_bottom),
            );
            let size_rect = Rect::from_min_max(
                pos2(r.left() + 522.0, list_top),
                pos2(r.left() + 522.0 + 90.0, list_bottom),
            );

            if let Some(family) = list_box(
                ui,
                family_rect,
                "font_family",
                &state.families,
                Some(&state.family.clone()),
                palette,
            ) {
                state.family = family.clone();
                state.styles = fonts.styles_of(&family);
                if !state.styles.contains(&state.style) {
                    state.style = state
                        .styles
                        .first()
                        .cloned()
                        .unwrap_or_else(|| "Regular".to_owned());
                }
            }
            if let Some(style) = list_box(
                ui,
                style_rect,
                "font_style",
                &state.styles,
                Some(&state.style.clone()),
                palette,
            ) {
                state.style = style;
            }
            let size_items: Vec<String> = sizes.iter().map(|s| format!("{s:.0}")).collect();
            let current_size = format!("{:.0}", state.size);
            if let Some(size) = list_box(
                ui,
                size_rect,
                "font_size",
                &size_items,
                Some(&current_size),
                palette,
            ) && let Ok(parsed) = size.parse::<f32>()
            {
                state.size = parsed;
            }

            let preview_rect = Rect::from_min_max(
                pos2(r.left() + 18.0, list_bottom + 14.0),
                pos2(r.right() - 18.0, r.bottom() - 66.0),
            );
            ui.painter()
                .rect_filled(preview_rect, CornerRadius::same(4), palette.window);
            widgets::outline(ui.painter(), preview_rect, 4, palette.stroke, 1.0);
            ui.painter().text(
                pos2(preview_rect.left() + 12.0, preview_rect.center().y),
                Align2::LEFT_CENTER,
                "AaBbCc 示例文本 12345",
                FontId::new(state.size.min(40.0), crate::fonts::editor_family()),
                palette.text,
            );

            let ok_rect = Rect::from_min_size(
                pos2(r.right() - 18.0 - 92.0, r.bottom() - 18.0 - 32.0),
                vec2(92.0, 32.0),
            );
            let cancel_rect = Rect::from_min_size(
                pos2(ok_rect.left() - 8.0 - 92.0, ok_rect.top()),
                vec2(92.0, 32.0),
            );
            let cancel = widgets::dialog_button(
                ui,
                cancel_rect,
                Id::unique("font_cancel"),
                "取消",
                font.clone(),
                palette,
                false,
            );
            let ok = widgets::dialog_button(
                ui,
                ok_rect,
                Id::unique("font_ok"),
                "确定",
                font.clone(),
                palette,
                true,
            );
            if cancel.clicked() {
                result = FontResult::Cancel;
            }
            if ok.clicked() {
                result = FontResult::Accept {
                    family: state.family.clone(),
                    style: state.style.clone(),
                    size: state.size,
                };
            }
        });
    result
}

/// 转到指定行。
pub fn goto_dialog(ctx: &egui::Context, value: &mut String, palette: &Palette) -> Option<usize> {
    overlay(ctx);
    let size = fit(ctx, vec2(360.0, 180.0));
    let rect = panel(ctx, "dlg_goto", size, palette);
    let mut result = None;
    let font = FontId::proportional(14.0);
    egui::Area::new(Id::unique("dlg_goto_content"))
        .order(Order::Foreground)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            let (r, _) = ui.allocate_exact_size(size, Sense::hover());
            if title_bar(
                ui,
                Rect::from_min_size(r.min, vec2(r.width(), 46.0)),
                "转到行",
                palette,
            ) {
                result = Some(usize::MAX);
            }
            ui.painter().text(
                pos2(r.left() + 18.0, r.top() + 64.0),
                Align2::LEFT_TOP,
                "行号:",
                FontId::proportional(13.0),
                palette.text_weak,
            );
            let input_rect = Rect::from_min_size(
                pos2(r.left() + 18.0, r.top() + 84.0),
                vec2(r.width() - 36.0, 32.0),
            );
            let frame = Frame::new()
                .fill(palette.content)
                .stroke(Stroke::new(1.0, palette.stroke))
                .corner_radius(CornerRadius::same(4))
                .inner_margin(egui::Margin {
                    left: 8,
                    right: 8,
                    top: 5,
                    bottom: 5,
                });
            let response = ui.put(
                input_rect,
                TextEdit::singleline(value)
                    .id(Id::unique("goto_input"))
                    .frame(frame)
                    .font(font.clone())
                    .text_color(palette.text)
                    .desired_width(input_rect.width() - 16.0),
            );
            if !response.has_focus() {
                response.request_focus();
            }
            let ok_rect = Rect::from_min_size(
                pos2(r.right() - 18.0 - 84.0, r.bottom() - 18.0 - 30.0),
                vec2(84.0, 30.0),
            );
            let cancel_rect = Rect::from_min_size(
                pos2(ok_rect.left() - 8.0 - 84.0, ok_rect.top()),
                vec2(84.0, 30.0),
            );
            let cancel = widgets::dialog_button(
                ui,
                cancel_rect,
                Id::unique("goto_cancel"),
                "取消",
                font.clone(),
                palette,
                false,
            );
            let ok = widgets::dialog_button(
                ui,
                ok_rect,
                Id::unique("goto_ok"),
                "转到",
                font.clone(),
                palette,
                true,
            );
            if cancel.clicked() {
                result = Some(usize::MAX);
            }
            let submitted = ok.clicked()
                || (response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
            if submitted && let Ok(line) = value.trim().parse::<usize>() {
                result = Some(line);
            }
        });
    result
}
