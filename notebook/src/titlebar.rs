//! 自绘标题栏：选项卡、新建按钮和窗口按钮。

use egui::{Color32, CornerRadius, FontId, Id, Rect, Sense, Ui, Vec2, ViewportCommand, pos2, vec2};

use crate::icons;
use crate::theme::{Palette, metrics};
use crate::widgets;

/// 选项卡需要显示的信息。
pub struct TabView {
    pub title: String,
    pub modified: bool,
    pub is_settings: bool,
}

/// 标题栏这一帧产生的操作。
#[derive(Debug, Default)]
pub struct TitlebarOutput {
    pub activate: Option<usize>,
    pub close_tab: Option<usize>,
    pub new_tab: bool,
}

/// 绘制标题栏并处理交互。
pub fn show(
    ui: &mut Ui,
    rect: Rect,
    palette: &Palette,
    tabs: &[TabView],
    active: usize,
    maximized: bool,
) -> TitlebarOutput {
    let mut out = TitlebarOutput::default();
    let painter = ui.painter();
    let bg = CornerRadius {
        nw: metrics::WINDOW_RADIUS,
        ne: metrics::WINDOW_RADIUS,
        sw: 0,
        se: 0,
    };
    painter.rect_filled(rect, bg, palette.window);

    let caption_left = rect.right() - metrics::CAPTION_W * 3.0;
    let tab_font = FontId::proportional(metrics::FONT_TAB);
    let plus_w = 32.0;
    let left = rect.left() + 6.0;
    let right_limit = caption_left - 6.0 - plus_w;
    let available = (right_limit - left).max(0.0);

    // 计算每个选项卡宽度，放不下时按比例收缩。
    let mut widths: Vec<f32> = tabs
        .iter()
        .map(|tab| {
            let text_w = ui
                .painter()
                .layout_no_wrap(tab.title.clone(), tab_font.clone(), palette.text)
                .size()
                .x;
            (text_w + 46.0).clamp(metrics::TAB_MIN_W, metrics::TAB_MAX_W)
        })
        .collect();
    let total: f32 = widths.iter().sum::<f32>() + metrics::TAB_GAP * (widths.len() as f32);
    if total > available && !widths.is_empty() {
        let min_total: f32 = 64.0 * widths.len() as f32;
        if total > min_total {
            let scale = ((available - metrics::TAB_GAP * widths.len() as f32) / total.max(1.0))
                .clamp(0.0, 1.0);
            for w in &mut widths {
                *w = (*w * scale).max(64.0);
            }
        }
    }

    let tab_rect = Rect::from_min_size(
        pos2(rect.left(), rect.bottom() - metrics::TAB_H),
        vec2(rect.width(), metrics::TAB_H),
    );
    let mut x = left;
    let mut last_end = left;
    for (index, tab) in tabs.iter().enumerate() {
        let width = widths.get(index).copied().unwrap_or(metrics::TAB_MIN_W);
        if x > right_limit {
            break;
        }
        let r = Rect::from_min_size(
            pos2(x, tab_rect.top()),
            vec2(width.min(right_limit - x), metrics::TAB_H),
        );
        x += width + metrics::TAB_GAP;
        last_end = r.right();

        let is_active = index == active;
        let id = Id::unique(("tab", index));
        let response = ui.interact(r, id, Sense::click());
        let mut close_clicked = false;

        let radius = CornerRadius {
            nw: 8,
            ne: 8,
            sw: 0,
            se: 0,
        };
        if is_active {
            ui.painter().rect_filled(r, radius, palette.tab_active);
        } else if response.hovered() {
            ui.painter().rect_filled(
                r.shrink2(vec2(0.0, 3.0)),
                CornerRadius::same(6),
                palette.tab_hover,
            );
        }

        let text_color = if tab.is_settings {
            palette.text_weak
        } else {
            palette.text
        };
        let icon_space = if tab.is_settings { 22.0 } else { 0.0 };
        if tab.is_settings {
            let icon_rect =
                Rect::from_center_size(pos2(r.left() + 14.0, r.center().y), Vec2::splat(14.0));
            icons::gear(ui.painter(), icon_rect, text_color, 1.2);
        }

        let close_rect =
            Rect::from_center_size(pos2(r.right() - 14.0, r.center().y), Vec2::splat(16.0));
        let title_max = close_rect.left() - r.left() - 22.0 - icon_space;
        let galley = widgets::elide(
            ui,
            &tab.title,
            tab_font.clone(),
            text_color,
            title_max.max(8.0),
        );
        let text_pos = pos2(
            r.left() + 12.0 + icon_space,
            r.center().y - galley.size().y / 2.0,
        );
        ui.painter().galley(text_pos, galley, text_color);

        let show_close = is_active || response.hovered() || !tab.modified;
        if tab.modified && !response.hovered() {
            icons::dot(
                ui.painter(),
                pos2(close_rect.center().x, close_rect.center().y),
                3.2,
                palette.text_weak,
            );
        } else if show_close {
            let close_response =
                ui.interact(close_rect, Id::unique(("tab_close", index)), Sense::click());
            if close_response.hovered() {
                ui.painter()
                    .rect_filled(close_rect, CornerRadius::same(4), palette.hover);
            }
            icons::close(ui.painter(), close_rect, palette.text_weak, 1.2);
            close_clicked = close_response.clicked();
        }
        if close_clicked {
            out.close_tab = Some(index);
        } else if response.clicked() {
            out.activate = Some(index);
        }
    }

    // 新建选项卡按钮。
    let plus_rect = Rect::from_center_size(
        pos2(last_end + 6.0 + plus_w / 2.0 - 10.0, tab_rect.center().y),
        Vec2::splat(28.0),
    );
    let plus_response = widgets::hover_area(
        ui,
        plus_rect,
        Id::unique("new_tab"),
        Sense::click(),
        None,
        Some(palette.hover),
        Some(palette.active),
        4,
    );
    icons::plus(ui.painter(), plus_rect, palette.text, 1.3);
    if plus_response.clicked() {
        out.new_tab = true;
    }

    // 拖动窗口：选项卡右侧的空白区域。
    let drag_rect = Rect::from_min_max(
        pos2((last_end + 40.0).min(right_limit), rect.top()),
        pos2(caption_left, rect.bottom()),
    );
    if drag_rect.width() > 8.0 {
        let response = ui.interact(
            drag_rect,
            Id::unique("titlebar_drag"),
            Sense::click_and_drag(),
        );
        if response.drag_started() {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if response.double_clicked() {
            ui.ctx()
                .send_viewport_cmd(ViewportCommand::Maximized(!maximized));
        }
    }

    // 左侧空白同样可以拖动。
    let left_drag = Rect::from_min_max(rect.min, pos2(left, rect.bottom()));
    if left_drag.width() > 4.0 {
        let response = ui.interact(
            left_drag,
            Id::unique("titlebar_drag_left"),
            Sense::click_and_drag(),
        );
        if response.drag_started() {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if response.double_clicked() {
            ui.ctx()
                .send_viewport_cmd(ViewportCommand::Maximized(!maximized));
        }
    }

    // 窗口按钮。
    let buttons = [
        ("caption_min", 0usize),
        ("caption_max", 1),
        ("caption_close", 2),
    ];
    for (name, slot) in buttons {
        let r = Rect::from_min_size(
            pos2(caption_left + metrics::CAPTION_W * slot as f32, rect.top()),
            vec2(metrics::CAPTION_W, rect.height()),
        );
        let is_close = slot == 2;
        let response = ui.interact(r, Id::unique(name), Sense::click());
        let hover_fill = if is_close {
            palette.close_hover
        } else {
            palette.hover
        };
        if response.is_pointer_button_down_on() || response.hovered() {
            ui.painter().rect_filled(r, CornerRadius::ZERO, hover_fill);
        }
        let color = if is_close && (response.hovered() || response.is_pointer_button_down_on()) {
            Color32::WHITE
        } else {
            palette.text
        };
        let icon_rect = Rect::from_center_size(r.center(), Vec2::splat(18.0));
        match slot {
            0 => icons::minimize(ui.painter(), icon_rect, color, 1.0),
            1 => {
                if maximized {
                    icons::restore(ui.painter(), icon_rect, color, 1.2);
                } else {
                    icons::maximize(ui.painter(), icon_rect, color, 1.2);
                }
            }
            _ => icons::close(ui.painter(), icon_rect, color, 1.0),
        }
        if response.clicked() {
            match slot {
                0 => ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true)),
                1 => ui
                    .ctx()
                    .send_viewport_cmd(ViewportCommand::Maximized(!maximized)),
                _ => ui.ctx().send_viewport_cmd(ViewportCommand::Close),
            }
        }
    }

    out
}
