//! Windows 11 记事本的配色与度量常量。

use egui::Color32;

/// 主题选择，对应设置页里的三个选项。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

impl Theme {
    pub fn is_dark(self, system_dark: bool) -> bool {
        match self {
            Self::System => system_dark,
            Self::Light => false,
            Self::Dark => true,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "使用系统设置",
            Self::Light => "浅色",
            Self::Dark => "深色",
        }
    }
}

/// 一整套界面颜色。
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    /// 标题栏、菜单栏、状态栏底色。
    pub window: Color32,
    /// 文本区底色。
    pub content: Color32,
    pub text: Color32,
    pub text_weak: Color32,
    pub text_disabled: Color32,
    pub stroke: Color32,
    pub hover: Color32,
    pub active: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub selection: Color32,
    pub menu_bg: Color32,
    pub menu_hover: Color32,
    pub tab_active: Color32,
    pub tab_hover: Color32,
    pub close_hover: Color32,
    pub find_all: Color32,
    pub find_current: Color32,
}

impl Palette {
    pub fn light() -> Self {
        Self {
            window: Color32::from_rgb(0xF3, 0xF3, 0xF3),
            content: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            text: Color32::from_rgb(0x1A, 0x1A, 0x1A),
            text_weak: Color32::from_rgb(0x5C, 0x5C, 0x5C),
            text_disabled: Color32::from_rgb(0x9E, 0x9E, 0x9E),
            stroke: Color32::from_rgb(0xE3, 0xE3, 0xE3),
            hover: Color32::from_black_alpha(10),
            active: Color32::from_black_alpha(20),
            accent: Color32::from_rgb(0x00, 0x5F, 0xB8),
            on_accent: Color32::WHITE,
            selection: Color32::from_rgba_unmultiplied(0x00, 0x78, 0xD4, 0x36),
            menu_bg: Color32::from_rgb(0xF9, 0xF9, 0xF9),
            menu_hover: Color32::from_rgb(0xE8, 0xE8, 0xE8),
            tab_active: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            tab_hover: Color32::from_rgb(0xE9, 0xE9, 0xE9),
            close_hover: Color32::from_rgb(0xC4, 0x2B, 0x1C),
            find_all: Color32::from_rgb(0xFF, 0xE8, 0x9A),
            find_current: Color32::from_rgb(0xFF, 0xC1, 0x4D),
        }
    }

    pub fn dark() -> Self {
        Self {
            window: Color32::from_rgb(0x20, 0x20, 0x20),
            content: Color32::from_rgb(0x27, 0x27, 0x27),
            text: Color32::from_rgb(0xF2, 0xF2, 0xF2),
            text_weak: Color32::from_rgb(0xA0, 0xA0, 0xA0),
            text_disabled: Color32::from_rgb(0x6B, 0x6B, 0x6B),
            stroke: Color32::from_rgb(0x3A, 0x3A, 0x3A),
            hover: Color32::from_white_alpha(12),
            active: Color32::from_white_alpha(22),
            accent: Color32::from_rgb(0x60, 0xCD, 0xFF),
            on_accent: Color32::BLACK,
            selection: Color32::from_rgba_unmultiplied(0x00, 0x78, 0xD4, 0x80),
            menu_bg: Color32::from_rgb(0x2B, 0x2B, 0x2B),
            menu_hover: Color32::from_rgb(0x3A, 0x3A, 0x3A),
            tab_active: Color32::from_rgb(0x27, 0x27, 0x27),
            tab_hover: Color32::from_rgb(0x2F, 0x2F, 0x2F),
            close_hover: Color32::from_rgb(0xC4, 0x2B, 0x1C),
            find_all: Color32::from_rgb(0x4A, 0x3E, 0x13),
            find_current: Color32::from_rgb(0x6E, 0x53, 0x11),
        }
    }

    pub fn for_theme(theme: Theme, system_dark: bool) -> Self {
        if theme.is_dark(system_dark) {
            Self::dark()
        } else {
            Self::light()
        }
    }
}

/// 尺寸常量，单位是 egui 的逻辑像素。
pub mod metrics {
    pub const WINDOW_RADIUS: u8 = 10;
    pub const TITLEBAR_H: f32 = 48.0;
    pub const TAB_H: f32 = 34.0;
    pub const TAB_MIN_W: f32 = 118.0;
    pub const TAB_MAX_W: f32 = 240.0;
    pub const TAB_GAP: f32 = 2.0;
    pub const CAPTION_W: f32 = 46.0;
    pub const MENUBAR_H: f32 = 34.0;
    pub const STATUSBAR_H: f32 = 26.0;
    pub const MENU_ITEM_H: f32 = 32.0;
    pub const MENU_RADIUS: u8 = 8;
    pub const DIALOG_RADIUS: u8 = 8;
    pub const RESIZE_BORDER: f32 = 6.0;

    pub const FONT_TAB: f32 = 13.0;
    pub const FONT_STATUS: f32 = 12.0;
    pub const FONT_MENU: f32 = 14.0;
}
