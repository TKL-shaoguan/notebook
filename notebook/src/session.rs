//! 设置项与上次会话的持久化。

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::document::{Encoding, LineEnding};
use crate::theme::Theme;

/// 全局设置，Windows 记事本把这些放在设置页里。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: Theme,
    pub font_family: String,
    pub font_style: String,
    pub font_size: f32,
    pub word_wrap: bool,
    pub status_bar: bool,
    pub zoom: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Theme::System,
            font_family: "Consolas".to_owned(),
            font_style: "Regular".to_owned(),
            font_size: 15.0,
            word_wrap: true,
            status_bar: true,
            zoom: 1.0,
        }
    }
}

/// 一个被记住的选项卡。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedTab {
    pub path: Option<String>,
    pub text: String,
    pub encoding: Encoding,
    pub line_ending: LineEnding,
    pub modified: bool,
}

/// 上次退出时的窗口状态与选项卡。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Session {
    pub tabs: Vec<SavedTab>,
    pub active: usize,
    pub settings: Settings,
    pub width: f32,
    pub height: f32,
    pub settings_open: bool,
}

fn config_file() -> Option<PathBuf> {
    dirs::config_dir().map(|dir| dir.join("notepad").join("session.json"))
}

impl Session {
    pub fn load() -> Option<Self> {
        let path = config_file()?;
        let data = std::fs::read_to_string(path).ok()?;
        serde_json::from_str(&data).ok()
    }

    pub fn save(&self) {
        let Some(path) = config_file() else { return };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, json);
        }
    }
}
