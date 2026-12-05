//! 通过 fontconfig 查找系统字体，并安装给 egui。

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use egui::{FontData, FontDefinitions, FontFamily};

/// 一个系统字族在各字形下的文件。
#[derive(Debug, Default, Clone)]
pub struct FontFace {
    pub file: PathBuf,
    pub index: u32,
}

/// 系统字体清单：字族名 -> 字形名 -> 字体文件。
#[derive(Debug, Default, Clone)]
pub struct SystemFonts {
    families: BTreeMap<String, BTreeMap<String, FontFace>>,
}

/// 编辑器字体的首选顺序，尽量贴近 Windows 上的观感。
pub const EDITOR_CANDIDATES: [&str; 8] = [
    "Consolas",
    "Cascadia Mono",
    "Cascadia Code",
    "Noto Sans Mono",
    "DejaVu Sans Mono",
    "Liberation Mono",
    "JetBrains Mono",
    "Fira Code",
];

/// 界面字体候选，Segoe UI 在 Linux 上通常不存在，逐级回退。
const UI_CANDIDATES: [&str; 7] = [
    "Segoe UI Variable Text",
    "Segoe UI",
    "Selawik",
    "Noto Sans",
    "Open Sans",
    "Cantarell",
    "DejaVu Sans",
];

const CJK_CANDIDATES: [&str; 6] = [
    "Noto Sans CJK SC",
    "Source Han Sans SC",
    "Noto Sans SC",
    "WenQuanYi Micro Hei",
    "Microsoft YaHei",
    "Noto Sans CJK JP",
];

impl SystemFonts {
    /// 调用 fc-list 读取系统字体；失败时返回空清单，界面退化为 egui 自带字体。
    pub fn detect() -> Self {
        let output = std::process::Command::new("fc-list")
            .args(["-f", "%{family}\t%{style}\t%{index}\t%{file}\n"])
            .output();
        let Ok(output) = output else {
            return Self::default();
        };
        if !output.status.success() {
            return Self::default();
        }
        let text = String::from_utf8_lossy(&output.stdout);
        let mut families: BTreeMap<String, BTreeMap<String, FontFace>> = BTreeMap::new();
        for line in text.lines() {
            let mut parts = line.split('\t');
            let Some(family_field) = parts.next() else {
                continue;
            };
            let Some(style_field) = parts.next() else {
                continue;
            };
            let style = style_field.split(',').next().unwrap_or(style_field).trim();
            let index = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
            let Some(file) = parts.next() else { continue };
            let Some(family) = family_field.split(',').next().map(str::trim) else {
                continue;
            };
            if family.is_empty() || file.is_empty() {
                continue;
            }
            families
                .entry(family.to_owned())
                .or_default()
                .entry(style.to_owned())
                .or_insert_with(|| FontFace {
                    file: PathBuf::from(file),
                    index,
                });
        }
        Self { families }
    }

    pub fn family_names(&self) -> Vec<String> {
        self.families.keys().cloned().collect()
    }

    pub fn styles_of(&self, family: &str) -> Vec<String> {
        self.families
            .get(family)
            .map(|styles| styles.keys().cloned().collect())
            .unwrap_or_default()
    }

    pub fn has_family(&self, family: &str) -> bool {
        self.families.contains_key(family)
    }

    fn face(&self, family: &str, style: &str) -> Option<FontFace> {
        let styles = self.families.get(family)?;
        styles
            .get(style)
            .or_else(|| styles.get("Regular"))
            .or_else(|| styles.values().next())
            .cloned()
    }

    /// 依次尝试候选字族，返回第一个存在的字族名。
    fn first_available(&self, candidates: &[&str]) -> Option<String> {
        candidates
            .iter()
            .find(|name| self.families.contains_key(**name))
            .map(|name| (*name).to_owned())
    }

    /// 解析编辑器应当使用的字族与字形，若不存在则回退到等宽字体。
    pub fn resolve_editor(&self, family: &str, style: &str) -> (String, String) {
        if self.has_family(family) {
            let style = if self
                .families
                .get(family)
                .is_some_and(|s| s.contains_key(style))
            {
                style.to_owned()
            } else {
                "Regular".to_owned()
            };
            return (family.to_owned(), style);
        }
        for candidate in EDITOR_CANDIDATES {
            if self.has_family(candidate) {
                return (candidate.to_owned(), "Regular".to_owned());
            }
        }
        (family.to_owned(), "Regular".to_owned())
    }

    fn load(&self, family: &str, style: &str) -> Option<FontData> {
        let face = self.face(family, style)?;
        let bytes = std::fs::read(&face.file).ok()?;
        Some(FontData::from_blob(Arc::new(bytes), face.index))
    }

    /// 把界面字体与编辑器字体安装到 egui。
    pub fn install(&self, ctx: &egui::Context, editor_family: &str, editor_style: &str) {
        let mut defs = FontDefinitions::default();

        let add = |defs: &mut FontDefinitions, key: &str, family: &str, style: &str| {
            if let Some(data) = self.load(family, style) {
                defs.font_data.insert(key.to_owned(), Arc::new(data));
                true
            } else {
                false
            }
        };

        let ui_family = self
            .first_available(&UI_CANDIDATES)
            .unwrap_or_else(|| "Noto Sans".to_owned());
        let cjk_family = self.first_available(&CJK_CANDIDATES);
        let has_ui = add(&mut defs, "ui-main", &ui_family, "Regular");
        let has_cjk = cjk_family
            .as_deref()
            .is_some_and(|family| add(&mut defs, "ui-cjk", family, "Regular"));

        let (editor_family, editor_style) = self.resolve_editor(editor_family, editor_style);
        let has_editor = add(&mut defs, "editor-main", &editor_family, &editor_style);

        let mut proportional = Vec::new();
        if has_ui {
            proportional.push("ui-main".to_owned());
        }
        if has_editor {
            proportional.push("editor-main".to_owned());
        }
        proportional.extend(
            defs.families
                .get(&FontFamily::Proportional)
                .cloned()
                .unwrap_or_default(),
        );
        if has_cjk {
            proportional.push("ui-cjk".to_owned());
        }
        defs.families.insert(FontFamily::Proportional, proportional);

        let mut editor = Vec::new();
        if has_editor {
            editor.push("editor-main".to_owned());
        }
        editor.extend(
            defs.families
                .get(&FontFamily::Monospace)
                .cloned()
                .unwrap_or_default(),
        );
        if has_cjk {
            editor.push("ui-cjk".to_owned());
        }
        defs.families
            .insert(FontFamily::Name("editor".into()), editor.clone());
        defs.families.insert(FontFamily::Monospace, editor);

        ctx.set_fonts(defs);
    }
}

/// 编辑器字体族的名字。
pub fn editor_family() -> FontFamily {
    FontFamily::Name("editor".into())
}
