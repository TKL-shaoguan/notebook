//! 应用主体：状态、布局、事件分发。

use std::ops::Range;
use std::path::PathBuf;

use egui::{
    Align2, CornerRadius, FontId, Id, Key, Modifiers, Sense, Stroke, Ui, ViewportCommand, pos2,
    vec2,
};

use crate::action::Action;
use crate::dialogs::{self, FileDialog, FileResult, FontDialogState, FontResult, SaveChoice};
use crate::document::Document;
use crate::editor::{self, EditorRequest};
use crate::findbar::{self, FindAction, FindState};
use crate::fonts::SystemFonts;
use crate::icons;
use crate::menubar::{self, MenuContext, MenuKind};
use crate::session::{SavedTab, Session, Settings};
use crate::statusbar::{self, StatusSlot};
use crate::theme::{Palette, Theme, metrics};
use crate::titlebar::{self, TabView};
use crate::widgets;

/// 一个编辑器选项卡。
pub struct Tab {
    pub doc: Document,
    pub uid: u64,
    pub fresh: bool,
    pub cursor: usize,
    pub matches: Vec<Range<usize>>,
    pub find_index: usize,
    pub reveal: Option<usize>,
    pub selection: Option<(usize, usize)>,
}

impl Tab {
    fn new(uid: u64, doc: Document) -> Self {
        Self {
            doc,
            uid,
            fresh: true,
            cursor: 0,
            matches: Vec::new(),
            find_index: 0,
            reveal: None,
            selection: None,
        }
    }

    fn id(&self) -> Id {
        Id::unique(("editor", self.uid))
    }
}

/// 关闭动作的后续步骤。
#[derive(Debug, Clone, Copy)]
enum PendingClose {
    Tab(usize),
    Window,
}

/// 当前显示的模态框。
enum Dialog {
    None,
    Message {
        title: String,
        text: String,
    },
    SaveChanges {
        tab: usize,
        then: PendingClose,
    },
    Open(FileDialog),
    SaveAs {
        dialog: FileDialog,
        tab: usize,
        then: Option<PendingClose>,
    },
    Overwrite {
        path: PathBuf,
        tab: usize,
        then: Option<PendingClose>,
    },
    Font(FontDialogState),
    Goto(String),
}

/// 截图自检使用的界面场景。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Scene {
    None,
    Menu,
    Find,
    Replace,
    Settings,
    Font,
    Open,
    SaveAs,
    Goto,
    Message,
    Sample,
    Dark,
    Tabs,
    Type,
    Undo,
    Quit,
    ClickBlank,
}

impl Scene {
    fn from_env() -> Self {
        match std::env::var("NOTEPAD_SCENE").as_deref() {
            Ok("menu") => Self::Menu,
            Ok("find") => Self::Find,
            Ok("replace") => Self::Replace,
            Ok("settings") => Self::Settings,
            Ok("font") => Self::Font,
            Ok("open") => Self::Open,
            Ok("saveas") => Self::SaveAs,
            Ok("goto") => Self::Goto,
            Ok("message") => Self::Message,
            Ok("sample") => Self::Sample,
            Ok("dark") => Self::Dark,
            Ok("tabs") => Self::Tabs,
            Ok("type") => Self::Type,
            Ok("undo") => Self::Undo,
            Ok("quit") => Self::Quit,
            Ok("clickblank") => Self::ClickBlank,
            _ => Self::None,
        }
    }
}

/// 截图调试。
struct Shot {
    path: PathBuf,
    frames: u64,
    fired: bool,
}

/// 应用状态。
pub struct Notepad {
    docs: Vec<Tab>,
    active: usize,
    settings_open: bool,
    settings: Settings,
    system_fonts: SystemFonts,
    palette: Palette,
    applied_dark: Option<bool>,
    menu: Option<MenuKind>,
    find: FindState,
    dialog: Dialog,
    status_popup: Option<(StatusSlot, egui::Rect)>,
    pending_events: Vec<egui::Event>,
    next_uid: u64,
    frame: u64,
    shot: Option<Shot>,
    session_dirty: bool,
    last_session_save: f64,
    clipboard: Option<arboard::Clipboard>,
    standalone: bool,
    closing: bool,
    window_size: egui::Vec2,
    pending_cursor: Option<(Id, (usize, usize))>,
    script: Vec<(u64, egui::Event)>,
    close_at: Option<u64>,
}

impl Notepad {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        session: Option<Session>,
        standalone: bool,
        initial: Option<PathBuf>,
    ) -> Self {
        let system_fonts = SystemFonts::detect();
        let mut settings = session
            .as_ref()
            .map(|s| s.settings.clone())
            .unwrap_or_default();
        let (family, style) =
            system_fonts.resolve_editor(&settings.font_family, &settings.font_style);
        settings.font_family = family.clone();
        settings.font_style = style.clone();
        system_fonts.install(&cc.egui_ctx, &family, &style);

        let mut docs = Vec::new();
        let mut uid = 0u64;
        if let Some(session) = &session {
            for saved in &session.tabs {
                let doc = restore_tab(saved);
                docs.push(Tab::new(uid, doc));
                uid += 1;
            }
        }
        if docs.is_empty() {
            docs.push(Tab::new(uid, Document::default()));
            uid += 1;
        }
        if let Some(path) = initial
            && let Ok(doc) = Document::from_path(&path)
        {
            docs.clear();
            docs.push(Tab::new(uid, doc));
            uid += 1;
        }
        let settings_open = session.as_ref().is_some_and(|s| s.settings_open);
        let active = if settings_open {
            docs.len()
        } else {
            session
                .as_ref()
                .map_or(0, |s| s.active.min(docs.len().saturating_sub(1)))
        };

        let dark = settings
            .theme
            .is_dark(cc.egui_ctx.system_theme() == Some(egui::Theme::Dark));

        let shot = std::env::var("NOTEPAD_SHOT").ok().map(|path| Shot {
            path: PathBuf::from(path),
            frames: std::env::var("NOTEPAD_SHOT_FRAMES")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(12),
            fired: false,
        });

        let palette = Palette::for_theme(settings.theme, dark);
        let scene = Scene::from_env();
        if let Some(doc) = std::env::var("NOTEPAD_OPEN")
            .ok()
            .and_then(|path| Document::from_path(path).ok())
        {
            docs.clear();
            docs.push(Tab::new(0, doc));
            uid = 1;
        }
        Self {
            docs,
            active,
            settings_open,
            settings,
            system_fonts,
            palette,
            applied_dark: None,
            menu: None,
            find: FindState::default(),
            dialog: Dialog::None,
            status_popup: None,
            pending_events: Vec::new(),
            next_uid: uid,
            frame: 0,
            shot,
            session_dirty: false,
            last_session_save: 0.0,
            clipboard: None,
            standalone,
            closing: false,
            window_size: vec2(1100.0, 720.0),
            pending_cursor: None,
            script: Vec::new(),
            close_at: None,
        }
        .with_debug(scene)
    }

    /// 根据环境变量准备界面快照场景（用于截图自检）。
    fn with_debug(mut self, scene: Scene) -> Self {
        match scene {
            Scene::None => {}
            Scene::Menu => self.menu = Some(MenuKind::File),
            Scene::Find | Scene::Replace => {
                self.find.open = true;
                self.find.replace = scene == Scene::Replace;
                self.find.query = "the".to_owned();
                self.refresh_matches();
            }
            Scene::Settings => {
                self.settings_open = true;
                self.active = self.docs.len();
            }
            Scene::Font => {
                self.dialog = Dialog::Font(FontDialogState::new(
                    &self.settings.font_family,
                    &self.settings.font_style,
                    self.settings.font_size,
                    &self.system_fonts,
                ));
            }
            Scene::Open => self.dialog = Dialog::Open(FileDialog::open()),
            Scene::SaveAs => {
                let dialog = FileDialog::save_as("无标题.txt", None);
                self.dialog = Dialog::SaveAs {
                    dialog,
                    tab: 0,
                    then: None,
                };
            }
            Scene::Goto => self.dialog = Dialog::Goto("3".to_owned()),
            Scene::Message => {
                self.dialog = Dialog::Message {
                    title: "记事本".to_owned(),
                    text: "无法打开此文件：没有那个文件或目录。".to_owned(),
                };
            }
            Scene::Sample => {
                if let Some(tab) = self.docs.first_mut() {
                    tab.doc.text = "The quick brown fox jumps over the lazy dog.
记事本示例文本，用于检查中文与英文混排。
第三行：The quick brown fox.
"
                    .to_owned();
                }
            }
            Scene::Dark => {
                self.settings.theme = Theme::Dark;
                self.applied_dark = None;
            }
            Scene::Tabs => {
                for (index, name) in [
                    "2026 年度工作计划.txt",
                    "会议纪要-产品评审.txt",
                    "notes.md",
                    "配置备份.ini",
                    "todo.txt",
                ]
                .iter()
                .enumerate()
                {
                    let doc = Document {
                        path: Some(PathBuf::from(name)),
                        text: format!(
                            "这是第 {} 个测试文档。
{}",
                            index + 2,
                            name
                        ),
                        modified: index == 1,
                        ..Document::default()
                    };
                    let uid = self.next_uid;
                    self.next_uid += 1;
                    self.docs.push(Tab::new(uid, doc));
                }
                self.active = 2;
            }
            Scene::Type => {
                self.script
                    .push((6, egui::Event::Text("Hello 记事本 123".to_owned())));
            }
            Scene::Undo => {
                self.script.push((6, egui::Event::Text("abc".to_owned())));
                self.script.push((
                    10,
                    egui::Event::Key {
                        key: Key::Z,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: Modifiers::COMMAND,
                    },
                ));
            }
            Scene::ClickBlank => {
                let pos = egui::pos2(300.0, 400.0);
                self.script.push((5, egui::Event::PointerMoved(pos)));
                self.script.push((
                    6,
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed: true,
                        modifiers: Modifiers::NONE,
                    },
                ));
                self.script.push((
                    7,
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed: false,
                        modifiers: Modifiers::NONE,
                    },
                ));
                self.script.push((12, egui::Event::Text("X".to_owned())));
            }
            Scene::Quit => {
                self.script
                    .push((6, egui::Event::Text("未保存的内容".to_owned())));
                self.close_at = Some(14);
            }
        }
        self
    }

    fn tab_count(&self) -> usize {
        self.docs.len() + usize::from(self.settings_open)
    }

    fn settings_active(&self) -> bool {
        self.settings_open && self.active == self.docs.len()
    }

    fn active_tab(&self) -> Option<&Tab> {
        self.docs.get(self.active)
    }

    fn active_tab_mut(&mut self) -> Option<&mut Tab> {
        if self.settings_active() {
            return None;
        }
        self.docs.get_mut(self.active)
    }

    fn editor_font_size(&self) -> f32 {
        (self.settings.font_size * self.settings.zoom).max(6.0)
    }

    fn new_tab(&mut self) {
        let uid = self.next_uid;
        self.next_uid += 1;
        self.docs.push(Tab::new(uid, Document::default()));
        self.active = self.docs.len() - 1;
        self.settings_open = false;
        self.session_dirty = true;
    }

    fn open_path(&mut self, path: PathBuf) {
        if let Ok(doc) = Document::from_path(&path) {
            let uid = self.next_uid;
            self.next_uid += 1;
            self.docs.push(Tab::new(uid, doc));
            self.active = self.docs.len() - 1;
            self.session_dirty = true;
        } else {
            self.dialog = Dialog::Message {
                title: "记事本".to_owned(),
                text: format!("找不到文件 {}，请检查文件名是否正确。", path.display()),
            };
        }
    }

    fn close_tab_now(&mut self, index: usize) {
        if index >= self.docs.len() {
            return;
        }
        self.docs.remove(index);
        if self.docs.is_empty() {
            self.docs.push(Tab::new(self.next_uid, Document::default()));
            self.next_uid += 1;
            self.active = 0;
        } else if self.active >= self.docs.len() {
            self.active = self.docs.len() - 1;
        } else if self.active > index {
            self.active -= 1;
        }
        self.session_dirty = true;
    }

    fn request_close_tab(&mut self, index: usize) {
        let Some(tab) = self.docs.get(index) else {
            return;
        };
        if tab.doc.modified {
            self.dialog = Dialog::SaveChanges {
                tab: index,
                then: PendingClose::Tab(index),
            };
        } else {
            self.close_tab_now(index);
        }
    }

    fn request_close_window(&mut self) {
        if let Some(index) = self.docs.iter().position(|t| t.doc.modified) {
            self.dialog = Dialog::SaveChanges {
                tab: index,
                then: PendingClose::Window,
            };
        } else {
            self.closing = true;
        }
    }

    fn finish_close(&mut self, then: PendingClose) {
        match then {
            PendingClose::Tab(index) => self.close_tab_now(index),
            PendingClose::Window => {
                if let Some(index) = self.docs.iter().position(|t| t.doc.modified) {
                    self.dialog = Dialog::SaveChanges {
                        tab: index,
                        then: PendingClose::Window,
                    };
                } else {
                    self.closing = true;
                }
            }
        }
    }

    fn save_tab(&mut self, index: usize, then: Option<PendingClose>) {
        let Some(tab) = self.docs.get_mut(index) else {
            return;
        };
        if tab.doc.path.is_none() {
            let dialog = FileDialog::save_as(&tab.doc.title(), None);
            self.dialog = Dialog::SaveAs {
                dialog,
                tab: index,
                then,
            };
            return;
        }
        match tab.doc.save(None) {
            Ok(()) => {
                self.session_dirty = true;
                if let Some(then) = then {
                    self.finish_close(then);
                }
            }
            Err(err) => {
                self.dialog = Dialog::Message {
                    title: "记事本".to_owned(),
                    text: format!("无法保存文件：{err}"),
                };
                self.closing = false;
            }
        }
    }

    fn resolve_save_choice(&mut self, tab: usize, then: PendingClose, choice: SaveChoice) {
        match choice {
            SaveChoice::Save => {
                self.dialog = Dialog::None;
                self.save_tab(tab, Some(then));
            }
            SaveChoice::DontSave => {
                if let Some(tab) = self.docs.get_mut(tab) {
                    tab.doc.modified = false;
                }
                self.dialog = Dialog::None;
                self.finish_close(then);
            }
            SaveChoice::Cancel => {
                self.dialog = Dialog::None;
                self.closing = false;
            }
        }
    }

    /// 重新计算当前选项卡的查找结果。
    fn refresh_matches(&mut self) {
        let query = self.find.query.clone();
        let match_case = self.find.match_case;
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        tab.matches = crate::search::find_all(&tab.doc.text, &query, match_case);
        if tab.find_index >= tab.matches.len() {
            tab.find_index = 0;
        }
    }

    /// 选中第 index 个匹配。
    fn select_match(&mut self, index: usize) {
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        if tab.matches.is_empty() {
            return;
        }
        let index = index % tab.matches.len();
        tab.find_index = index;
        let range = tab.matches[index].clone();
        tab.selection = Some((range.start, range.end));
        tab.cursor = range.end;
        tab.reveal = Some(range.start);
        let id = tab.id();
        self.pending_cursor = Some((id, (range.start, range.end)));
    }

    fn find_step(&mut self, forward: bool) {
        if self.find.query.is_empty() {
            self.find.open = true;
            self.find.focus = true;
            return;
        }
        if self.active_tab().is_none_or(|t| t.matches.is_empty()) {
            self.refresh_matches();
        }
        let Some(tab) = self.active_tab() else { return };
        if tab.matches.is_empty() {
            return;
        }
        let current = tab.find_index;
        let next = if forward {
            (current + 1) % tab.matches.len()
        } else {
            (current + tab.matches.len() - 1) % tab.matches.len()
        };
        self.select_match(next);
    }

    fn replace_current(&mut self) {
        let replacement = self.find.replacement.clone();
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        let Some(range) = tab.matches.get(tab.find_index).cloned() else {
            return;
        };
        let start = editor::byte_index(&tab.doc.text, range.start);
        let end = editor::byte_index(&tab.doc.text, range.end);
        tab.doc.text.replace_range(start..end, &replacement);
        tab.doc.modified = true;
        self.session_dirty = true;
        self.refresh_matches();
        if let Some(tab) = self.active_tab()
            && !tab.matches.is_empty()
        {
            let index = tab.find_index.min(tab.matches.len() - 1);
            self.select_match(index);
        }
    }

    fn replace_all(&mut self) {
        let replacement = self.find.replacement.clone();
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        if tab.matches.is_empty() {
            return;
        }
        let ranges = tab.matches.clone();
        for range in ranges.iter().rev() {
            let start = editor::byte_index(&tab.doc.text, range.start);
            let end = editor::byte_index(&tab.doc.text, range.end);
            tab.doc.text.replace_range(start..end, &replacement);
        }
        tab.doc.modified = true;
        self.session_dirty = true;
        self.refresh_matches();
    }

    fn insert_text(&mut self, ctx: &egui::Context, text: &str) {
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        let byte = editor::byte_index(&tab.doc.text, tab.cursor);
        tab.doc.text.insert_str(byte, text);
        tab.doc.modified = true;
        let new_cursor = tab.cursor + text.chars().count();
        tab.cursor = new_cursor;
        let id = tab.id();
        editor::set_cursor(ctx, id, Some((new_cursor, new_cursor)));
        self.session_dirty = true;
    }

    /// 往下一帧注入按键或粘贴事件，同时把焦点还给编辑器。
    fn inject(&mut self, ctx: &egui::Context, events: Vec<egui::Event>) {
        let Some(tab) = self.active_tab() else { return };
        let id = tab.id();
        ctx.memory_mut(|m| m.request_focus(id));
        self.pending_events.extend(events);
    }

    fn key_event(key: Key, modifiers: Modifiers) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }
    }

    fn paste_event(&mut self, ctx: &egui::Context) {
        if self.clipboard.is_none() {
            self.clipboard = arboard::Clipboard::new().ok();
        }
        let text = self
            .clipboard
            .as_mut()
            .and_then(|clipboard| clipboard.get_text().ok());
        if let Some(text) = text {
            self.inject(ctx, vec![egui::Event::Paste(text)]);
        }
    }

    fn copy_selection(&mut self, ctx: &egui::Context) {
        let Some(tab) = self.active_tab() else { return };
        let Some((start, end)) = tab.selection else {
            return;
        };
        let start = editor::byte_index(&tab.doc.text, start);
        let end = editor::byte_index(&tab.doc.text, end);
        if start < end {
            ctx.copy_text(tab.doc.text[start..end].to_owned());
        }
    }

    fn delete_selection(&mut self, ctx: &egui::Context) {
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        if let Some((start, end)) = tab.selection {
            let start_b = editor::byte_index(&tab.doc.text, start);
            let end_b = editor::byte_index(&tab.doc.text, end);
            tab.doc.text.replace_range(start_b..end_b, "");
            tab.doc.modified = true;
            tab.cursor = start;
            tab.selection = None;
            let id = tab.id();
            editor::set_cursor(ctx, id, Some((start, start)));
            self.session_dirty = true;
        }
    }

    fn time_date(&mut self, ctx: &egui::Context) {
        let stamp = std::process::Command::new("date")
            .arg("+%H:%M %Y/%m/%d")
            .output()
            .ok()
            .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "00:00 2026/01/01".to_owned());
        self.insert_text(ctx, &stamp);
    }

    fn zoom_by(&mut self, delta: f32) {
        let next = (self.settings.zoom + delta).clamp(0.1, 5.0);
        self.settings.zoom = (next * 10.0).round() / 10.0;
        self.session_dirty = true;
    }

    fn set_status(&mut self, text: String) {
        self.dialog = Dialog::Message {
            title: "记事本".to_owned(),
            text,
        };
    }

    fn perform(&mut self, action: Action, ctx: &egui::Context) {
        match action {
            Action::NewTab => self.new_tab(),
            Action::NextTab | Action::PrevTab => {
                let count = self.tab_count();
                if count > 1 {
                    let forward = action == Action::NextTab;
                    self.active = if forward {
                        (self.active + 1) % count
                    } else {
                        (self.active + count - 1) % count
                    };
                    if self.find.open {
                        self.refresh_matches();
                    }
                }
            }
            Action::NewWindow => {
                if let Ok(exe) = std::env::current_exe() {
                    let _ = std::process::Command::new(exe)
                        .env("NOTEPAD_NEW_WINDOW", "1")
                        .spawn();
                }
            }
            Action::Open => {
                self.dialog = Dialog::Open(FileDialog::open());
            }
            Action::Save => {
                if self.settings_active() {
                    return;
                }
                self.save_tab(self.active, None);
            }
            Action::SaveAs => {
                let Some(tab) = self.active_tab() else { return };
                let dialog = FileDialog::save_as(
                    &tab.doc.title(),
                    tab.doc.path.as_deref().and_then(|p| p.parent()),
                );
                self.dialog = Dialog::SaveAs {
                    dialog,
                    tab: self.active,
                    then: None,
                };
            }
            Action::PageSetup => self.set_status("页面设置需要在系统打印对话框中调整。".to_owned()),
            Action::Print => self.print_active(),
            Action::CloseTab => {
                if self.settings_active() {
                    self.settings_open = false;
                    self.active = self.active.min(self.docs.len() - 1);
                } else if self.docs.len() == 1 && !self.settings_open {
                    self.request_close_window();
                } else {
                    self.request_close_tab(self.active);
                }
            }
            Action::CloseWindow | Action::Exit => self.request_close_window(),
            Action::Undo => self.inject(ctx, vec![Self::key_event(Key::Z, Modifiers::COMMAND)]),
            Action::Redo => self.inject(ctx, vec![Self::key_event(Key::Y, Modifiers::COMMAND)]),
            Action::Cut => {
                self.copy_selection(ctx);
                self.delete_selection(ctx);
            }
            Action::Copy => self.copy_selection(ctx),
            Action::Paste => self.paste_event(ctx),
            Action::Delete => self.delete_selection(ctx),
            Action::Find => {
                self.find.open = true;
                self.find.replace = false;
                self.find.focus = true;
                self.refresh_matches();
            }
            Action::Replace => {
                self.find.open = true;
                self.find.replace = true;
                self.find.focus = true;
                self.refresh_matches();
            }
            Action::FindNext => self.find_step(true),
            Action::FindPrev => self.find_step(false),
            Action::Goto => self.dialog = Dialog::Goto(String::new()),
            Action::SelectAll => {
                let Some(tab) = self.active_tab() else { return };
                let end = tab.doc.text.chars().count();
                let id = tab.id();
                editor::set_cursor(ctx, id, Some((0, end)));
                if let Some(tab) = self.active_tab_mut() {
                    tab.selection = Some((0, end));
                }
            }
            Action::TimeDate => self.time_date(ctx),
            Action::ZoomIn => self.zoom_by(0.1),
            Action::ZoomOut => self.zoom_by(-0.1),
            Action::ZoomReset => {
                self.settings.zoom = 1.0;
                self.session_dirty = true;
            }
            Action::ToggleWordWrap => {
                self.settings.word_wrap = !self.settings.word_wrap;
                self.session_dirty = true;
            }
            Action::ToggleStatusBar => {
                self.settings.status_bar = !self.settings.status_bar;
                self.session_dirty = true;
            }
            Action::Font => {
                self.dialog = Dialog::Font(FontDialogState::new(
                    &self.settings.font_family,
                    &self.settings.font_style,
                    self.settings.font_size,
                    &self.system_fonts,
                ));
            }
            Action::Settings => {
                self.settings_open = true;
                self.active = self.docs.len();
            }
        }
    }

    fn print_active(&mut self) {
        let Some(tab) = self.active_tab() else { return };
        let content = tab.doc.line_ending.apply(&tab.doc.text);
        let path = std::env::temp_dir().join("notepad-print.txt");
        if std::fs::write(&path, content).is_err() {
            self.set_status("无法准备打印内容。".to_owned());
            return;
        }
        match std::process::Command::new("lpr").arg(&path).spawn() {
            Ok(_) => {}
            Err(_) => self.set_status("当前系统没有可用的打印机。".to_owned()),
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let mut action = None;
        let mut escape = false;
        let has_dialog = !matches!(self.dialog, Dialog::None);
        ctx.input_mut(|input| {
            let command = Modifiers::COMMAND;
            let command_shift = Modifiers::COMMAND | Modifiers::SHIFT;
            let none = Modifiers::NONE;
            if input.consume_key(command_shift, Key::N) {
                action = Some(Action::NewWindow);
            } else if input.consume_key(command, Key::N) {
                action = Some(Action::NewTab);
            } else if input.consume_key(command_shift, Key::S) {
                action = Some(Action::SaveAs);
            } else if input.consume_key(command, Key::S) {
                action = Some(Action::Save);
            } else if input.consume_key(command, Key::O) {
                action = Some(Action::Open);
            } else if input.consume_key(command, Key::W) {
                action = Some(Action::CloseTab);
            } else if input.consume_key(command_shift, Key::Tab) {
                action = Some(Action::PrevTab);
            } else if input.consume_key(command, Key::Tab) {
                action = Some(Action::NextTab);
            } else if input.consume_key(command, Key::F) {
                action = Some(Action::Find);
            } else if input.consume_key(command, Key::H) {
                action = Some(Action::Replace);
            } else if input.consume_key(command, Key::G) {
                action = Some(Action::Goto);
            } else if input.consume_key(command, Key::P) {
                action = Some(Action::Print);
            } else if input.consume_key(Modifiers::SHIFT, Key::F3) {
                action = Some(Action::FindPrev);
            } else if input.consume_key(none, Key::F3) {
                action = Some(Action::FindNext);
            } else if input.consume_key(none, Key::F5) {
                action = Some(Action::TimeDate);
            } else if input.consume_key(command, Key::Plus)
                || input.consume_key(command, Key::Equals)
            {
                action = Some(Action::ZoomIn);
            } else if input.consume_key(command, Key::Minus) {
                action = Some(Action::ZoomOut);
            } else if input.consume_key(command, Key::Num0) {
                action = Some(Action::ZoomReset);
            } else if input.consume_key(none, Key::Escape) {
                escape = true;
            }
        });
        if escape {
            self.escape();
            return;
        }
        if has_dialog {
            return;
        }
        if let Some(action) = action {
            self.perform(action, ctx);
        }
        // Ctrl+滚轮缩放
        let zoom = ctx.input(|i| i.zoom_delta());
        if (zoom - 1.0).abs() > 0.001 {
            self.zoom_by((zoom - 1.0) * 0.5);
        }
        // 拖入文件
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .collect()
        });
        for path in dropped {
            self.open_path(path);
        }
    }

    /// Esc 依次关闭对话框、菜单、查找栏。
    fn escape(&mut self) {
        match &self.dialog {
            Dialog::None => {}
            Dialog::SaveChanges { tab, then } => {
                let (tab, then) = (*tab, *then);
                self.resolve_save_choice(tab, then, SaveChoice::Cancel);
            }
            _ => self.dialog = Dialog::None,
        }
        if self.dialog_is_open() {
            return;
        }
        if self.menu.is_some() {
            self.menu = None;
        } else if self.status_popup.is_some() {
            self.status_popup = None;
        } else if self.find.open {
            self.find.open = false;
        }
    }

    fn dialog_is_open(&self) -> bool {
        !matches!(self.dialog, Dialog::None)
    }

    fn apply_theme(&mut self, ctx: &egui::Context) {
        let system_dark = ctx.system_theme() == Some(egui::Theme::Dark);
        let dark = self.settings.theme.is_dark(system_dark);
        self.palette = Palette::for_theme(self.settings.theme, system_dark);
        if self.applied_dark == Some(dark) {
            return;
        }
        self.applied_dark = Some(dark);
        let palette = self.palette;
        let mut visuals = if dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        visuals.panel_fill = palette.window;
        visuals.window_fill = palette.menu_bg;
        visuals.extreme_bg_color = palette.content;
        visuals.faint_bg_color = palette.window;
        visuals.override_text_color = Some(palette.text);
        visuals.window_stroke = Stroke::new(1.0, palette.stroke);
        visuals.selection.bg_fill = palette.selection;
        visuals.selection.stroke = Stroke::new(1.0, palette.accent);
        visuals.text_cursor.stroke = Stroke::new(1.6, palette.text);
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, palette.stroke);
        visuals.widgets.inactive.bg_fill = palette.content;
        visuals.widgets.inactive.weak_bg_fill = palette.content;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, palette.stroke);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, palette.text);
        visuals.widgets.hovered.bg_fill = palette.menu_hover;
        visuals.widgets.hovered.weak_bg_fill = palette.menu_hover;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, palette.stroke);
        visuals.widgets.active.bg_fill = palette.hover;
        visuals.widgets.active.weak_bg_fill = palette.hover;
        visuals.override_text_color = Some(palette.text);
        ctx.set_visuals(visuals);
        ctx.all_styles_mut(|style| {
            style.spacing.item_spacing = vec2(8.0, 6.0);
            style.spacing.button_padding = vec2(8.0, 4.0);
            style.spacing.scroll = egui::style::ScrollStyle::floating();
        });
    }

    /// 绘制整个窗口。
    fn draw(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        let full = ui.max_rect();
        let palette = self.palette;
        ui.painter().rect_filled(
            full,
            CornerRadius::same(metrics::WINDOW_RADIUS),
            palette.content,
        );

        // 标题栏
        let title_rect =
            egui::Rect::from_min_size(full.min, vec2(full.width(), metrics::TITLEBAR_H));
        let mut views: Vec<TabView> = self
            .docs
            .iter()
            .map(|tab| TabView {
                title: tab.doc.title(),
                modified: tab.doc.modified,
                is_settings: false,
            })
            .collect();
        if self.settings_open {
            views.push(TabView {
                title: "设置".to_owned(),
                modified: false,
                is_settings: true,
            });
        }
        let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let title_out = titlebar::show(ui, title_rect, &palette, &views, self.active, maximized);
        if let Some(index) = title_out.activate {
            self.active = index;
            if self.find.open {
                self.refresh_matches();
            }
        }
        if let Some(index) = title_out.close_tab {
            if self.settings_open && index == self.docs.len() {
                self.settings_open = false;
                self.active = self.active.min(self.docs.len() - 1);
            } else {
                self.request_close_tab(index);
            }
        }
        if title_out.new_tab {
            self.new_tab();
        }

        // 菜单栏
        let menu_rect = egui::Rect::from_min_size(
            pos2(full.left(), title_rect.bottom()),
            vec2(full.width(), metrics::MENUBAR_H),
        );
        let bar = menubar::show_bar(ui, menu_rect, &palette, self.menu);
        if let Some(kind) = bar.clicked {
            self.menu = if self.menu == Some(kind) {
                None
            } else {
                Some(kind)
            };
        }
        if bar.settings {
            self.perform(Action::Settings, ctx);
        }
        if let Some(hovered) = bar.hovered
            && self.menu.is_some()
            && self.menu != Some(hovered)
        {
            self.menu = Some(hovered);
        }
        // 内容区
        let status_h = if self.settings.status_bar && !self.settings_active() {
            metrics::STATUSBAR_H
        } else {
            0.0
        };
        let content_rect = egui::Rect::from_min_max(
            pos2(full.left(), menu_rect.bottom()),
            pos2(full.right(), full.bottom() - status_h),
        );
        let content_radius = CornerRadius {
            nw: 0,
            ne: 0,
            sw: metrics::WINDOW_RADIUS,
            se: metrics::WINDOW_RADIUS,
        };
        ui.painter()
            .rect_filled(content_rect, content_radius, palette.content);

        let mut line_col = (1, 1);
        if self.settings_active() {
            self.draw_settings(ui, content_rect, ctx);
        } else if self.active < self.docs.len() {
            let index = self.active;
            let font_size = self.editor_font_size();
            let wrap = self.settings.word_wrap;
            let highlights = self.docs[index].matches.clone();
            let current = self.docs[index]
                .matches
                .get(self.docs[index].find_index)
                .cloned();
            let reveal = self.docs[index].reveal.take();
            let mut container = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(content_rect)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            let tab = &mut self.docs[index];
            let editor_id = tab.id();
            if tab.fresh {
                tab.fresh = false;
                editor::init_cursor(ctx, editor_id);
            }
            let out = editor::show(
                &mut container,
                EditorRequest {
                    id: editor_id,
                    text: &mut tab.doc.text,
                    font_size,
                    wrap,
                    palette: &palette,
                    highlights: &highlights,
                    current,
                    reveal,
                },
            );
            if out.changed {
                tab.doc.modified = true;
                self.session_dirty = true;
            }
            tab.cursor = out.cursor_char;
            tab.selection = out.selection;
            line_col = editor::line_col(&tab.doc.text, out.cursor_char);
        }

        // 查找栏
        if !self.settings_active()
            && let Some(action) = findbar::show(ctx, content_rect, &mut self.find, &palette)
        {
            match action {
                FindAction::Next => {
                    self.refresh_matches();
                    self.find_step(true);
                }
                FindAction::Prev => {
                    self.refresh_matches();
                    self.find_step(false);
                }
                FindAction::Close => self.find.open = false,
                FindAction::ReplaceOne => self.replace_current(),
                FindAction::ReplaceAll => self.replace_all(),
            }
        }

        // 状态栏
        if self.settings.status_bar && !self.settings_active() {
            let status_rect = egui::Rect::from_min_size(
                pos2(full.left(), content_rect.bottom()),
                vec2(full.width(), metrics::STATUSBAR_H),
            );
            let (line_ending, encoding) = self
                .active_tab()
                .map_or(("Windows (CRLF)", "UTF-8"), |tab| {
                    (tab.doc.line_ending.label(), tab.doc.encoding.label())
                });
            let zoom_percent = (self.settings.zoom * 100.0).round() as u32;
            let out = statusbar::show(
                ui,
                status_rect,
                &palette,
                &statusbar::StatusInfo {
                    line_col,
                    zoom_percent,
                    line_ending,
                    encoding,
                    enabled: self.active_tab().is_some(),
                },
            );
            if let Some((slot, anchor)) = out.clicked {
                self.status_popup = Some((slot, anchor));
            }
        }

        // 状态栏弹出菜单
        if let Some((slot, anchor)) = self.status_popup {
            let (items, checked) = match slot {
                StatusSlot::Zoom => (vec!["放大", "缩小", "恢复默认缩放"], None),
                StatusSlot::LineEnding => (
                    crate::document::LineEnding::ALL
                        .iter()
                        .map(|e| e.label())
                        .collect(),
                    self.active_tab().and_then(|tab| {
                        crate::document::LineEnding::ALL
                            .iter()
                            .position(|e| *e == tab.doc.line_ending)
                    }),
                ),
                StatusSlot::Encoding => (
                    crate::document::Encoding::ALL
                        .iter()
                        .map(|e| e.label())
                        .collect(),
                    self.active_tab().and_then(|tab| {
                        crate::document::Encoding::ALL
                            .iter()
                            .position(|e| *e == tab.doc.encoding)
                    }),
                ),
            };
            if let Some(index) =
                statusbar::popup(ctx, anchor, &items, checked, &palette, "status_menu")
            {
                match slot {
                    StatusSlot::Zoom => {
                        let action = match index {
                            0 => Action::ZoomIn,
                            1 => Action::ZoomOut,
                            _ => Action::ZoomReset,
                        };
                        self.perform(action, ctx);
                    }
                    StatusSlot::LineEnding => {
                        if let Some(tab) = self.active_tab_mut() {
                            tab.doc.line_ending = crate::document::LineEnding::ALL[index];
                            tab.doc.modified = true;
                        }
                        self.session_dirty = true;
                    }
                    StatusSlot::Encoding => {
                        if let Some(tab) = self.active_tab_mut() {
                            tab.doc.encoding = crate::document::Encoding::ALL[index];
                            tab.doc.modified = true;
                        }
                        self.session_dirty = true;
                    }
                }
                self.status_popup = None;
            } else if ctx.input(|i| i.pointer.any_click()) {
                let hovered = ctx
                    .input(|i| i.pointer.interact_pos())
                    .is_some_and(|pos| anchor.contains(pos));
                if !hovered {
                    self.status_popup = None;
                }
            }
        }

        // 下拉菜单
        if let Some(kind) = self.menu {
            let anchor = menubar::button_rect(ctx, menu_rect, kind);
            let entries = menubar::entries(
                kind,
                MenuContext {
                    can_undo: true,
                    can_redo: true,
                    can_save: self.active_tab().is_some(),
                    has_tabs: self.tab_count() > 0,
                    word_wrap: self.settings.word_wrap,
                    status_bar: self.settings.status_bar,
                },
            );
            let popup = menubar::popup_rect(ctx, kind, anchor, &palette);
            if let Some(action) = menubar::show_popup(ctx, kind, anchor, &entries, &palette) {
                self.menu = None;
                self.perform(action, ctx);
            } else if ctx.input(|i| i.pointer.any_click()) {
                let inside = ctx
                    .input(|i| i.pointer.interact_pos())
                    .is_some_and(|pos| popup.expand(6.0).contains(pos) || anchor.contains(pos));
                if !inside {
                    self.menu = None;
                }
            }
        }

        // 模态框
        self.draw_dialog(ctx);

        // 窗口缩放边框
        self.draw_resize_grips(ui, full, ctx);
    }

    fn draw_settings(&mut self, ui: &mut Ui, rect: egui::Rect, ctx: &egui::Context) {
        let palette = self.palette;
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect.shrink2(vec2(32.0, 24.0)))
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        let ui = &mut child;
        let header =
            egui::Rect::from_min_size(ui.max_rect().min, vec2(ui.max_rect().width(), 40.0));
        let back_rect = egui::Rect::from_center_size(
            pos2(header.left() + 16.0, header.center().y),
            vec2(32.0, 32.0),
        );
        let back = widgets::hover_area(
            ui,
            back_rect,
            Id::unique("settings_back"),
            Sense::click(),
            None,
            Some(palette.hover),
            Some(palette.active),
            4,
        );
        icons::back(ui.painter(), back_rect, palette.text, 1.4);
        if back.clicked() {
            self.settings_open = false;
            self.active = self.active.min(self.docs.len() - 1);
        }
        ui.painter().text(
            pos2(header.left() + 40.0, header.center().y),
            Align2::LEFT_CENTER,
            "设置",
            FontId::proportional(20.0),
            palette.text,
        );

        let mut y = header.bottom() + 18.0;
        let left = ui.max_rect().left() + 40.0;
        let width = ui.max_rect().width() - 80.0;

        // 外观
        ui.painter().text(
            pos2(left, y),
            Align2::LEFT_TOP,
            "外观",
            FontId::proportional(17.0),
            palette.text,
        );
        y += 30.0;
        ui.painter().text(
            pos2(left, y),
            Align2::LEFT_TOP,
            "应用主题",
            FontId::proportional(13.0),
            palette.text_weak,
        );
        y += 22.0;
        for theme in [Theme::System, Theme::Light, Theme::Dark] {
            let row = egui::Rect::from_min_size(pos2(left, y), vec2(width, 30.0));
            y += 32.0;
            let response = widgets::hover_area(
                ui,
                row,
                Id::unique(("theme", theme.label())),
                Sense::click(),
                None,
                Some(palette.hover),
                Some(palette.active),
                4,
            );
            let circle = egui::Rect::from_center_size(
                pos2(row.left() + 12.0, row.center().y),
                vec2(16.0, 16.0),
            );
            ui.painter()
                .circle_stroke(circle.center(), 7.5, Stroke::new(1.3, palette.text_weak));
            if self.settings.theme == theme {
                ui.painter()
                    .circle_filled(circle.center(), 4.0, palette.accent);
            }
            ui.painter().text(
                pos2(row.left() + 30.0, row.center().y),
                Align2::LEFT_CENTER,
                theme.label(),
                FontId::proportional(14.0),
                palette.text,
            );
            if response.clicked() {
                self.settings.theme = theme;
                self.applied_dark = None;
                self.session_dirty = true;
            }
        }

        y += 16.0;
        ui.painter().text(
            pos2(left, y),
            Align2::LEFT_TOP,
            "字体",
            FontId::proportional(17.0),
            palette.text,
        );
        y += 30.0;
        let row = egui::Rect::from_min_size(pos2(left, y), vec2(width, 34.0));
        ui.painter().text(
            pos2(row.left(), row.center().y),
            Align2::LEFT_CENTER,
            format!(
                "{} {} · {}",
                self.settings.font_family, self.settings.font_style, self.settings.font_size
            ),
            FontId::proportional(13.5),
            palette.text_weak,
        );
        let button =
            egui::Rect::from_min_size(pos2(row.right() - 100.0, row.top()), vec2(100.0, 32.0));
        let font_btn = widgets::dialog_button(
            ui,
            button,
            Id::unique("settings_font"),
            "选择字体",
            FontId::proportional(13.0),
            &palette,
            false,
        );
        if font_btn.clicked() {
            self.perform(Action::Font, ctx);
        }
        y += 50.0;

        ui.painter().text(
            pos2(left, y),
            Align2::LEFT_TOP,
            "编辑器",
            FontId::proportional(17.0),
            palette.text,
        );
        y += 30.0;
        for (label, key, value) in [
            ("自动换行", "wrap", self.settings.word_wrap),
            ("显示状态栏", "status", self.settings.status_bar),
        ] {
            let row = egui::Rect::from_min_size(pos2(left, y), vec2(width, 34.0));
            y += 38.0;
            ui.painter().text(
                pos2(row.left(), row.center().y),
                Align2::LEFT_CENTER,
                label,
                FontId::proportional(14.0),
                palette.text,
            );
            let toggle_rect = egui::Rect::from_center_size(
                pos2(row.right() - 20.0, row.center().y),
                vec2(48.0, 24.0),
            );
            let response = widgets::toggle(ui, toggle_rect, Id::unique(key), value, &palette);
            if response.clicked() {
                if key == "wrap" {
                    self.settings.word_wrap = !self.settings.word_wrap;
                } else {
                    self.settings.status_bar = !self.settings.status_bar;
                }
                self.session_dirty = true;
            }
        }
    }

    fn draw_resize_grips(&mut self, ui: &mut Ui, full: egui::Rect, ctx: &egui::Context) {
        use egui::ResizeDirection as Dir;
        let b = metrics::RESIZE_BORDER;
        let zones = [
            (
                Dir::North,
                egui::Rect::from_min_max(full.min, pos2(full.right() - 8.0, full.top() + b)),
            ),
            (
                Dir::South,
                egui::Rect::from_min_max(pos2(full.left() + 8.0, full.bottom() - b), full.max),
            ),
            (
                Dir::West,
                egui::Rect::from_min_max(
                    pos2(full.left(), full.top() + 8.0),
                    pos2(full.left() + b, full.bottom() - 8.0),
                ),
            ),
            (
                Dir::East,
                egui::Rect::from_min_max(
                    pos2(full.right() - b, full.top() + 8.0),
                    pos2(full.right(), full.bottom() - 8.0),
                ),
            ),
            (
                Dir::NorthWest,
                egui::Rect::from_min_size(full.min, vec2(b * 2.0, b * 2.0)),
            ),
            (
                Dir::NorthEast,
                egui::Rect::from_min_size(
                    pos2(full.right() - b * 2.0, full.top()),
                    vec2(b * 2.0, b * 2.0),
                ),
            ),
            (
                Dir::SouthWest,
                egui::Rect::from_min_size(
                    pos2(full.left(), full.bottom() - b * 2.0),
                    vec2(b * 2.0, b * 2.0),
                ),
            ),
            (
                Dir::SouthEast,
                egui::Rect::from_min_size(
                    pos2(full.right() - b * 2.0, full.bottom() - b * 2.0),
                    vec2(b * 2.0, b * 2.0),
                ),
            ),
        ];
        for (dir, rect) in zones {
            let response = ui.interact(rect, Id::unique(("resize", dir as u8)), Sense::drag());
            if response.hovered() || response.dragged() {
                let icon = match dir {
                    Dir::North | Dir::South => egui::CursorIcon::ResizeVertical,
                    Dir::East | Dir::West => egui::CursorIcon::ResizeHorizontal,
                    Dir::NorthEast | Dir::SouthWest => egui::CursorIcon::ResizeNeSw,
                    Dir::NorthWest | Dir::SouthEast => egui::CursorIcon::ResizeNwSe,
                };
                ctx.set_cursor_icon(icon);
            }
            if response.drag_started() {
                ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
            }
        }
    }

    fn draw_dialog(&mut self, ctx: &egui::Context) {
        let palette = self.palette;
        let mut dialog = std::mem::replace(&mut self.dialog, Dialog::None);
        let mut consumed = false;

        match &mut dialog {
            Dialog::None => {
                consumed = true;
            }
            Dialog::Message { title, text } => {
                if dialogs::message(ctx, title, text, &palette) {
                    consumed = true;
                }
            }
            Dialog::SaveChanges { tab, then } => {
                let (tab_index, then) = (*tab, *then);
                let name = self
                    .docs
                    .get(tab_index)
                    .map_or_else(|| "无标题".to_owned(), |t| t.doc.title());
                if let Some(choice) = dialogs::save_changes(ctx, &name, &palette) {
                    self.resolve_save_choice(tab_index, then, choice);
                    consumed = true;
                }
            }
            Dialog::Open(file) => match dialogs::file_dialog(ctx, file, &palette) {
                FileResult::None => {}
                FileResult::Cancel => {
                    self.dialog = Dialog::None;
                    consumed = true;
                }
                FileResult::Accept(path) => {
                    self.dialog = Dialog::None;
                    consumed = true;
                    self.open_path(path);
                }
            },
            Dialog::SaveAs {
                dialog: file,
                tab,
                then,
            } => {
                let tab_index = *tab;
                let then = *then;
                match dialogs::file_dialog(ctx, file, &palette) {
                    FileResult::None => {}
                    FileResult::Cancel => {
                        self.dialog = Dialog::None;
                        self.closing = false;
                        consumed = true;
                    }
                    FileResult::Accept(path) => {
                        consumed = true;
                        if path.exists() {
                            self.dialog = Dialog::Overwrite {
                                path,
                                tab: tab_index,
                                then,
                            };
                        } else {
                            self.dialog = Dialog::None;
                            self.save_to(tab_index, &path, then);
                        }
                    }
                }
            }
            Dialog::Overwrite { path, tab, then } => {
                let path = path.clone();
                let tab_index = *tab;
                let then = *then;
                let text = format!("{} 已存在。是否要替换它？", path.display());
                match dialogs::confirm(ctx, "确认另存为", &text, &palette) {
                    None => {}
                    Some(true) => {
                        self.dialog = Dialog::None;
                        consumed = true;
                        self.save_to(tab_index, &path, then);
                    }
                    Some(false) => {
                        self.dialog = Dialog::None;
                        consumed = true;
                    }
                }
            }
            Dialog::Font(state) => {
                match dialogs::font_dialog(ctx, state, &self.system_fonts, &palette) {
                    FontResult::None => {}
                    FontResult::Cancel => {
                        self.dialog = Dialog::None;
                        consumed = true;
                    }
                    FontResult::Accept {
                        family,
                        style,
                        size,
                    } => {
                        self.dialog = Dialog::None;
                        consumed = true;
                        self.settings.font_family = family.clone();
                        self.settings.font_style = style.clone();
                        self.settings.font_size = size;
                        let (family, style) = self.system_fonts.resolve_editor(&family, &style);
                        self.system_fonts.install(ctx, &family, &style);
                        self.session_dirty = true;
                    }
                }
            }
            Dialog::Goto(value) => match dialogs::goto_dialog(ctx, value, &palette) {
                None => {}
                Some(usize::MAX) => {
                    self.dialog = Dialog::None;
                    consumed = true;
                }
                Some(line) => {
                    self.dialog = Dialog::None;
                    consumed = true;
                    self.goto_line(line);
                }
            },
        }

        if !consumed {
            self.dialog = dialog;
        }
    }

    fn save_to(&mut self, tab_index: usize, path: &std::path::Path, then: Option<PendingClose>) {
        let Some(tab) = self.docs.get_mut(tab_index) else {
            return;
        };
        match tab.doc.save(Some(path)) {
            Ok(()) => {
                self.session_dirty = true;
                if let Some(then) = then {
                    self.finish_close(then);
                }
            }
            Err(err) => {
                self.dialog = Dialog::Message {
                    title: "记事本".to_owned(),
                    text: format!("无法保存文件：{err}"),
                };
            }
        }
    }

    fn goto_line(&mut self, line: usize) {
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        let mut target = 0usize;
        if line > 1 {
            let mut current_line = 1usize;
            target = tab.doc.text.chars().count();
            for (index, ch) in tab.doc.text.chars().enumerate() {
                if ch == '\n' {
                    current_line += 1;
                    if current_line == line {
                        target = index + 1;
                        break;
                    }
                }
            }
        }
        tab.reveal = Some(target);
        tab.cursor = target;
        let id = tab.id();
        self.pending_cursor = Some((id, (target, target)));
    }

    fn screenshot_tick(&mut self, ctx: &egui::Context) {
        let Some(shot) = &mut self.shot else { return };
        if shot.fired || self.frame < shot.frames {
            ctx.request_repaint();
            return;
        }
        shot.fired = true;
        let path = shot.path.clone();
        let ctx2 = ctx.clone();
        ctx.send_viewport_cmd(ViewportCommand::Screenshot(egui::ScreenshotCallback::new(
            move |image| {
                let width = image.size[0] as u32;
                let height = image.size[1] as u32;
                let mut buffer = Vec::with_capacity((width * height * 4) as usize);
                for pixel in &image.pixels {
                    buffer.extend_from_slice(&[pixel.r(), pixel.g(), pixel.b(), pixel.a()]);
                }
                if let Some(img) = image::RgbaImage::from_raw(width, height, buffer) {
                    let _ = img.save(&path);
                }
                ctx2.request_repaint();
                std::process::exit(0);
            },
        )));
    }

    fn save_session(&mut self) {
        if self.standalone {
            return;
        }
        let tabs: Vec<SavedTab> = self
            .docs
            .iter()
            .map(|tab| SavedTab {
                path: tab
                    .doc
                    .path
                    .as_ref()
                    .map(|p| p.to_string_lossy().into_owned()),
                text: if tab.doc.path.is_some() && !tab.doc.modified {
                    String::new()
                } else {
                    tab.doc.text.clone()
                },
                encoding: tab.doc.encoding,
                line_ending: tab.doc.line_ending,
                modified: tab.doc.modified,
            })
            .collect();
        let size = self.window_size;
        let session = Session {
            tabs,
            active: self.active,
            settings: self.settings.clone(),
            width: size.x,
            height: size.y,
            settings_open: self.settings_open,
        };
        session.save();
        self.session_dirty = false;
    }
}

fn restore_tab(saved: &SavedTab) -> Document {
    if let Some(path) = &saved.path
        && let Ok(doc) = Document::from_path(path)
    {
        return doc;
    }
    Document {
        path: saved.path.as_ref().map(PathBuf::from),
        text: saved.text.clone(),
        encoding: saved.encoding,
        line_ending: saved.line_ending,
        modified: saved.modified,
    }
}

impl eframe::App for Notepad {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        if !self.pending_events.is_empty() {
            raw_input.events.append(&mut self.pending_events);
        }
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.frame += 1;
        let ctx = ui.ctx().clone();
        self.apply_theme(&ctx);
        self.window_size = ctx.content_rect().size();
        if self.close_at == Some(self.frame) {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        if !self.script.is_empty() {
            let due: Vec<egui::Event> = self
                .script
                .iter()
                .filter(|(frame, _)| *frame == self.frame)
                .map(|(_, event)| event.clone())
                .collect();
            self.pending_events.extend(due);
        }
        self.handle_shortcuts(&ctx);
        if let Some((id, range)) = self.pending_cursor.take() {
            editor::set_cursor(&ctx, id, Some(range));
        }

        if ctx.input(|i| i.viewport().close_requested()) && !self.closing {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.request_close_window();
        }

        if self.frame == 1
            && let Some(tab) = self.active_tab()
        {
            let id = tab.id();
            ctx.memory_mut(|m| m.request_focus(id));
        }

        self.draw(ui, &ctx);

        if self.closing {
            self.save_session();
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }

        self.screenshot_tick(&ctx);

        let now = ctx.input(|i| i.time);
        if self.session_dirty && now - self.last_session_save > 1.5 {
            self.save_session();
            self.last_session_save = now;
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_session();
    }
}
