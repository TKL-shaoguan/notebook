//! 菜单栏与下拉菜单，外观按 Windows 11 的 Fluent 菜单绘制。

use egui::{
    Align2, Color32, CornerRadius, FontId, Id, Order, Rect, Sense, Stroke, Ui, Vec2, pos2, vec2,
};

use crate::action::Action;
use crate::icons;
use crate::theme::{Palette, metrics};
use crate::widgets;

/// 三个顶级菜单。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuKind {
    File,
    Edit,
    View,
}

impl MenuKind {
    pub const ALL: [Self; 3] = [Self::File, Self::Edit, Self::View];

    pub fn label(self) -> &'static str {
        match self {
            Self::File => "文件",
            Self::Edit => "编辑",
            Self::View => "查看",
        }
    }
}

/// 菜单项。
pub enum Entry {
    Item {
        label: &'static str,
        shortcut: Option<&'static str>,
        action: Action,
        enabled: bool,
        checked: Option<bool>,
    },
    Separator,
    Submenu {
        label: &'static str,
        items: Vec<Entry>,
    },
}

impl Entry {
    fn item(
        label: &'static str,
        shortcut: Option<&'static str>,
        action: Action,
        enabled: bool,
    ) -> Self {
        Self::Item {
            label,
            shortcut,
            action,
            enabled,
            checked: None,
        }
    }

    fn checked(label: &'static str, action: Action, checked: bool) -> Self {
        Self::Item {
            label,
            shortcut: None,
            action,
            enabled: true,
            checked: Some(checked),
        }
    }
}

/// 生成菜单内容所需的界面状态。
#[derive(Debug, Clone, Copy)]
pub struct MenuContext {
    pub can_undo: bool,
    pub can_redo: bool,
    pub can_save: bool,
    pub has_tabs: bool,
    pub word_wrap: bool,
    pub status_bar: bool,
}

/// 根据菜单种类生成条目。
pub fn entries(kind: MenuKind, ctx: MenuContext) -> Vec<Entry> {
    match kind {
        MenuKind::File => vec![
            Entry::item("新建选项卡", Some("Ctrl+N"), Action::NewTab, true),
            Entry::item("新建窗口", Some("Ctrl+Shift+N"), Action::NewWindow, true),
            Entry::Separator,
            Entry::item("打开...", Some("Ctrl+O"), Action::Open, true),
            Entry::item("保存", Some("Ctrl+S"), Action::Save, ctx.can_save),
            Entry::item(
                "另存为...",
                Some("Ctrl+Shift+S"),
                Action::SaveAs,
                ctx.has_tabs,
            ),
            Entry::Separator,
            Entry::item("页面设置...", None, Action::PageSetup, true),
            Entry::item("打印...", Some("Ctrl+P"), Action::Print, true),
            Entry::Separator,
            Entry::item("关闭选项卡", Some("Ctrl+W"), Action::CloseTab, ctx.has_tabs),
            Entry::item("关闭窗口", Some("Ctrl+Shift+W"), Action::CloseWindow, true),
            Entry::Separator,
            Entry::item("退出", None, Action::Exit, true),
        ],
        MenuKind::Edit => vec![
            Entry::item("撤销", Some("Ctrl+Z"), Action::Undo, ctx.can_undo),
            Entry::item("重做", Some("Ctrl+Y"), Action::Redo, ctx.can_redo),
            Entry::Separator,
            Entry::item("剪切", Some("Ctrl+X"), Action::Cut, true),
            Entry::item("复制", Some("Ctrl+C"), Action::Copy, true),
            Entry::item("粘贴", Some("Ctrl+V"), Action::Paste, true),
            Entry::item("删除", Some("Del"), Action::Delete, true),
            Entry::Separator,
            Entry::item("查找", Some("Ctrl+F"), Action::Find, true),
            Entry::item("查找下一个", Some("F3"), Action::FindNext, true),
            Entry::item("查找上一个", Some("Shift+F3"), Action::FindPrev, true),
            Entry::item("替换", Some("Ctrl+H"), Action::Replace, true),
            Entry::item("转到", Some("Ctrl+G"), Action::Goto, true),
            Entry::Separator,
            Entry::item("全选", Some("Ctrl+A"), Action::SelectAll, true),
            Entry::item("时间/日期", Some("F5"), Action::TimeDate, true),
        ],
        MenuKind::View => vec![
            Entry::Submenu {
                label: "缩放",
                items: vec![
                    Entry::item("放大", Some("Ctrl++"), Action::ZoomIn, true),
                    Entry::item("缩小", Some("Ctrl+-"), Action::ZoomOut, true),
                    Entry::item("恢复默认缩放", Some("Ctrl+0"), Action::ZoomReset, true),
                ],
            },
            Entry::checked("自动换行", Action::ToggleWordWrap, ctx.word_wrap),
            Entry::checked("状态栏", Action::ToggleStatusBar, ctx.status_bar),
            Entry::Separator,
            Entry::item("字体...", None, Action::Font, true),
        ],
    }
}

/// 菜单栏的绘制结果。
#[derive(Debug, Default)]
pub struct BarOutput {
    pub clicked: Option<MenuKind>,
    pub hovered: Option<MenuKind>,
    pub settings: bool,
}

/// 绘制菜单栏，返回被点击的菜单按钮。
pub fn show_bar(ui: &mut Ui, rect: Rect, palette: &Palette, open: Option<MenuKind>) -> BarOutput {
    let mut out = BarOutput::default();
    ui.painter()
        .rect_filled(rect, CornerRadius::ZERO, palette.window);
    ui.painter().line_segment(
        [
            pos2(rect.left(), rect.bottom() - 0.5),
            pos2(rect.right(), rect.bottom() - 0.5),
        ],
        Stroke::new(1.0, palette.stroke),
    );
    let font = FontId::proportional(metrics::FONT_MENU);
    let mut x = rect.left() + 4.0;
    for kind in MenuKind::ALL {
        let width = ui
            .painter()
            .layout_no_wrap(kind.label().to_owned(), font.clone(), palette.text)
            .size()
            .x
            + 22.0;
        let r = Rect::from_min_size(pos2(x, rect.top() + 3.0), vec2(width, rect.height() - 6.0));
        x += width + 2.0;
        let is_open = open == Some(kind);
        let response = widgets::hover_area(
            ui,
            r,
            Id::unique(("menubar", kind.label())),
            Sense::click(),
            is_open.then_some(palette.menu_hover),
            Some(palette.hover),
            Some(palette.active),
            4,
        );
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            kind.label(),
            font.clone(),
            palette.text,
        );
        if response.clicked() {
            out.clicked = Some(kind);
        }
        if response.hovered() {
            out.hovered = Some(kind);
        }
    }

    // 右侧的设置按钮。
    let gear_rect = Rect::from_center_size(
        pos2(rect.right() - 22.0, rect.center().y),
        Vec2::splat(28.0),
    );
    let response = widgets::hover_area(
        ui,
        gear_rect,
        Id::unique("menubar_settings"),
        Sense::click(),
        None,
        Some(palette.hover),
        Some(palette.active),
        4,
    );
    icons::gear(ui.painter(), gear_rect, palette.text, 1.2);
    if response.clicked() {
        out.settings = true;
    }
    out
}

fn measure(ctx: &egui::Context, entries: &[Entry], font: &FontId, palette: &Palette) -> (f32, f32) {
    let mut width: f32 = 200.0;
    let mut height: f32 = 8.0;
    for entry in entries {
        match entry {
            Entry::Item {
                label,
                shortcut,
                checked,
                ..
            } => {
                let label_w = ctx.fonts_mut(|f| {
                    f.layout_no_wrap((*label).to_owned(), font.clone(), palette.text)
                        .size()
                        .x
                });
                let shortcut_w = shortcut.map_or(0.0, |s| {
                    ctx.fonts_mut(|f| {
                        f.layout_no_wrap(s.to_owned(), FontId::proportional(11.5), palette.text)
                            .size()
                            .x
                    })
                });
                let indent = if checked.is_some() { 24.0 } else { 0.0 };
                width = width.max(label_w + shortcut_w + 56.0 + indent);
                height += metrics::MENU_ITEM_H;
            }
            Entry::Separator => height += 9.0,
            Entry::Submenu { label, .. } => {
                let label_w = ctx.fonts_mut(|f| {
                    f.layout_no_wrap((*label).to_owned(), font.clone(), palette.text)
                        .size()
                        .x
                });
                width = width.max(label_w + 56.0);
                height += metrics::MENU_ITEM_H;
            }
        }
    }
    (width, height + 4.0)
}

/// 绘制一个下拉菜单。返回被点击的动作。
pub fn show_popup(
    ctx: &egui::Context,
    kind: MenuKind,
    anchor: Rect,
    entries: &[Entry],
    palette: &Palette,
) -> Option<Action> {
    let font = FontId::proportional(metrics::FONT_MENU);
    let (width, height) = measure(ctx, entries, &font, palette);
    let pos = pos2(anchor.left() - 4.0, anchor.bottom() + 4.0);
    let mut chosen = None;
    let mut open_sub: Option<usize> = None;
    let mut submenu_request: Option<(usize, Rect, &Vec<Entry>)> = None;

    let area = egui::Area::new(Id::unique(("menu_popup", kind.label())))
        .order(Order::Foreground)
        .fixed_pos(pos)
        .interactable(true)
        .constrain_to(ctx.content_rect());

    let inner = area.show(ctx, |ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        // 阴影与主体
        ui.painter().rect_filled(
            rect.expand(6.0),
            CornerRadius::same(12),
            Color32::from_black_alpha(18),
        );
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(metrics::MENU_RADIUS),
            palette.menu_bg,
        );
        widgets::outline(
            ui.painter(),
            rect,
            metrics::MENU_RADIUS,
            palette.stroke,
            1.0,
        );

        let mut y = rect.top() + 4.0;
        let mut item_index = 0usize;
        for (index, entry) in entries.iter().enumerate() {
            match entry {
                Entry::Separator => {
                    let line_y = y + 4.5;
                    ui.painter().line_segment(
                        [
                            pos2(rect.left() + 8.0, line_y),
                            pos2(rect.right() - 8.0, line_y),
                        ],
                        Stroke::new(1.0, palette.stroke),
                    );
                    y += 9.0;
                }
                Entry::Item {
                    label,
                    shortcut,
                    action,
                    enabled,
                    checked,
                } => {
                    let item_rect = Rect::from_min_size(
                        pos2(rect.left() + 4.0, y),
                        vec2(width - 8.0, metrics::MENU_ITEM_H),
                    );
                    y += metrics::MENU_ITEM_H;
                    let id = Id::unique(("menu_item", kind.label(), item_index));
                    item_index += 1;
                    let response = widgets::hover_area(
                        ui,
                        item_rect,
                        id,
                        Sense::click(),
                        None,
                        enabled.then_some(palette.menu_hover),
                        enabled.then_some(palette.active),
                        4,
                    );
                    let color = if *enabled {
                        palette.text
                    } else {
                        palette.text_disabled
                    };
                    if *checked == Some(true) {
                        let marker = Rect::from_center_size(
                            pos2(item_rect.left() + 16.0, item_rect.center().y),
                            Vec2::splat(14.0),
                        );
                        let stroke = Stroke::new(1.4, palette.accent);
                        ui.painter().line_segment(
                            [
                                pos2(marker.left() + 2.0, marker.center().y),
                                pos2(marker.center().x, marker.bottom() - 3.0),
                            ],
                            stroke,
                        );
                        ui.painter().line_segment(
                            [
                                pos2(marker.center().x, marker.bottom() - 3.0),
                                pos2(marker.right() - 1.0, marker.top() + 3.0),
                            ],
                            stroke,
                        );
                    }
                    let indent = if checked.is_some() { 24.0 } else { 0.0 };
                    let galley =
                        ui.painter()
                            .layout_no_wrap((*label).to_owned(), font.clone(), color);
                    ui.painter().galley(
                        pos2(
                            item_rect.left() + 12.0 + indent,
                            item_rect.center().y - galley.size().y / 2.0,
                        ),
                        galley,
                        color,
                    );
                    if let Some(shortcut) = shortcut {
                        ui.painter().text(
                            pos2(item_rect.right() - 12.0, item_rect.center().y),
                            Align2::RIGHT_CENTER,
                            *shortcut,
                            FontId::proportional(11.5),
                            if *enabled {
                                palette.text_weak
                            } else {
                                palette.text_disabled
                            },
                        );
                    }
                    if response.clicked() && *enabled {
                        chosen = Some(*action);
                    }
                }
                Entry::Submenu { label, items } => {
                    let item_rect = Rect::from_min_size(
                        pos2(rect.left() + 4.0, y),
                        vec2(width - 8.0, metrics::MENU_ITEM_H),
                    );
                    y += metrics::MENU_ITEM_H;
                    let id = Id::unique(("menu_sub", kind.label(), item_index));
                    item_index += 1;
                    let response = widgets::hover_area(
                        ui,
                        item_rect,
                        id,
                        Sense::click(),
                        None,
                        Some(palette.menu_hover),
                        Some(palette.active),
                        4,
                    );
                    ui.painter().text(
                        pos2(item_rect.left() + 12.0, item_rect.center().y),
                        Align2::LEFT_CENTER,
                        *label,
                        font.clone(),
                        palette.text,
                    );
                    let arrow = Rect::from_center_size(
                        pos2(item_rect.right() - 14.0, item_rect.center().y),
                        Vec2::splat(12.0),
                    );
                    icons::chevron_right(ui.painter(), arrow, palette.text_weak, 1.2);
                    if response.hovered() {
                        open_sub = Some(index);
                        submenu_request = Some((index, item_rect, items));
                    }
                }
            }
        }
    });

    let _ = inner;
    if let Some((index, item_rect, items)) = submenu_request
        && open_sub == Some(index)
        && let Some(action) = show_submenu(ctx, kind, item_rect, items, palette)
    {
        chosen = Some(action);
    }
    chosen
}

fn show_submenu(
    ctx: &egui::Context,
    kind: MenuKind,
    anchor: Rect,
    entries: &[Entry],
    palette: &Palette,
) -> Option<Action> {
    let font = FontId::proportional(metrics::FONT_MENU);
    let (width, height) = measure(ctx, entries, &font, palette);
    let mut chosen = None;
    let area = egui::Area::new(Id::unique(("submenu", kind.label())))
        .order(Order::Foreground)
        .fixed_pos(pos2(anchor.right() - 4.0, anchor.top() - 6.0))
        .interactable(true)
        .constrain_to(ctx.content_rect());
    area.show(ctx, |ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        ui.painter().rect_filled(
            rect.expand(6.0),
            CornerRadius::same(12),
            Color32::from_black_alpha(18),
        );
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(metrics::MENU_RADIUS),
            palette.menu_bg,
        );
        widgets::outline(
            ui.painter(),
            rect,
            metrics::MENU_RADIUS,
            palette.stroke,
            1.0,
        );
        let mut y = rect.top() + 4.0;
        for (index, entry) in entries.iter().enumerate() {
            let Entry::Item {
                label,
                shortcut,
                action,
                enabled,
                checked,
            } = entry
            else {
                y += 9.0;
                continue;
            };
            let item_rect = Rect::from_min_size(
                pos2(rect.left() + 4.0, y),
                vec2(width - 8.0, metrics::MENU_ITEM_H),
            );
            y += metrics::MENU_ITEM_H;
            let id = Id::unique(("submenu_item", kind.label(), index));
            let response = widgets::hover_area(
                ui,
                item_rect,
                id,
                Sense::click(),
                None,
                enabled.then_some(palette.menu_hover),
                enabled.then_some(palette.active),
                4,
            );
            let indent = if checked.is_some() { 24.0 } else { 0.0 };
            let color = if *enabled {
                palette.text
            } else {
                palette.text_disabled
            };
            ui.painter().text(
                pos2(item_rect.left() + 12.0 + indent, item_rect.center().y),
                Align2::LEFT_CENTER,
                *label,
                font.clone(),
                color,
            );
            if let Some(shortcut) = shortcut {
                ui.painter().text(
                    pos2(item_rect.right() - 12.0, item_rect.center().y),
                    Align2::RIGHT_CENTER,
                    *shortcut,
                    FontId::proportional(11.5),
                    palette.text_weak,
                );
            }
            if response.clicked() && *enabled {
                chosen = Some(*action);
            }
        }
    });
    chosen
}

/// 菜单按钮的矩形，用于把下拉菜单对齐到按钮下方。
pub fn button_rect(ctx: &egui::Context, bar_rect: Rect, kind: MenuKind) -> Rect {
    let font = FontId::proportional(metrics::FONT_MENU);
    let mut x = bar_rect.left() + 4.0;
    for k in MenuKind::ALL {
        let width = ctx.fonts_mut(|f| {
            f.layout_no_wrap(k.label().to_owned(), font.clone(), Color32::BLACK)
                .size()
                .x
        }) + 22.0;
        if k == kind {
            return Rect::from_min_size(
                pos2(x, bar_rect.top() + 3.0),
                vec2(width, bar_rect.height() - 6.0),
            );
        }
        x += width + 2.0;
    }
    bar_rect
}

/// 判断某个点是否落在菜单面板内（用于点击外部关闭）。
pub fn popup_rect(ctx: &egui::Context, kind: MenuKind, anchor: Rect, palette: &Palette) -> Rect {
    let font = FontId::proportional(metrics::FONT_MENU);
    let entries = entries(
        kind,
        MenuContext {
            can_undo: true,
            can_redo: true,
            can_save: true,
            has_tabs: true,
            word_wrap: false,
            status_bar: true,
        },
    );
    let (width, height) = measure(ctx, &entries, &font, palette);
    Rect::from_min_size(
        pos2(anchor.left() - 4.0, anchor.bottom() + 4.0),
        vec2(width, height),
    )
}
