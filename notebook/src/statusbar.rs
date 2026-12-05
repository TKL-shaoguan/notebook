//! 底部状态栏：行列号、缩放、换行符与编码。

use egui::{
    Align2, Color32, CornerRadius, FontId, Id, Order, Rect, Sense, Stroke, Ui, Vec2, pos2, vec2,
};

use crate::theme::{Palette, metrics};
use crate::widgets;

/// 状态栏上可以点击的几块区域。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusSlot {
    Zoom,
    LineEnding,
    Encoding,
}

/// 状态栏的绘制结果。
#[derive(Debug, Default)]
pub struct StatusOutput {
    pub clicked: Option<(StatusSlot, Rect)>,
}

/// 状态栏要显示的信息。
pub struct StatusInfo<'a> {
    pub line_col: (usize, usize),
    pub zoom_percent: u32,
    pub line_ending: &'a str,
    pub encoding: &'a str,
    pub enabled: bool,
}

/// 绘制状态栏。
pub fn show(ui: &mut Ui, rect: Rect, palette: &Palette, info: &StatusInfo<'_>) -> StatusOutput {
    let StatusInfo {
        line_col,
        zoom_percent,
        line_ending,
        encoding,
        enabled,
    } = *info;
    let mut out = StatusOutput::default();
    let radius = CornerRadius {
        nw: 0,
        ne: 0,
        sw: metrics::WINDOW_RADIUS,
        se: metrics::WINDOW_RADIUS,
    };
    ui.painter().rect_filled(rect, radius, palette.window);
    ui.painter().line_segment(
        [
            pos2(rect.left(), rect.top() + 0.5),
            pos2(rect.right(), rect.top() + 0.5),
        ],
        Stroke::new(1.0, palette.stroke),
    );
    let font = FontId::proportional(metrics::FONT_STATUS);
    let color = if enabled {
        palette.text_weak
    } else {
        palette.text_disabled
    };
    let mut x = rect.left() + 14.0;
    let y = rect.center().y;

    let mut draw = |ui: &mut Ui, text: &str, slot: Option<StatusSlot>, out: &mut StatusOutput| {
        let width = ui
            .painter()
            .layout_no_wrap(text.to_owned(), font.clone(), color)
            .size()
            .x;
        let r = Rect::from_min_size(
            pos2(x, rect.top() + 2.0),
            vec2(width + 12.0, rect.height() - 4.0),
        );
        ui.painter().text(
            pos2(x + 6.0, y),
            Align2::LEFT_CENTER,
            text,
            font.clone(),
            color,
        );
        if let Some(slot) = slot
            && enabled
        {
            let response = widgets::hover_area(
                ui,
                r,
                Id::unique(("status", text)),
                Sense::click(),
                None,
                Some(palette.hover),
                Some(palette.active),
                3,
            );
            if response.clicked() {
                out.clicked = Some((slot, r));
            }
        }
        x += width + 18.0;
    };

    draw(
        ui,
        &format!("第 {} 行，第 {} 列", line_col.0, line_col.1),
        None,
        &mut out,
    );
    draw(
        ui,
        &format!("{zoom_percent}%"),
        Some(StatusSlot::Zoom),
        &mut out,
    );
    draw(ui, line_ending, Some(StatusSlot::LineEnding), &mut out);
    draw(ui, encoding, Some(StatusSlot::Encoding), &mut out);
    out
}

/// 状态栏弹出的小菜单。
pub fn popup(
    ctx: &egui::Context,
    anchor: Rect,
    items: &[&str],
    checked: Option<usize>,
    palette: &Palette,
    id_salt: &'static str,
) -> Option<usize> {
    let font = FontId::proportional(13.0);
    let width = items
        .iter()
        .map(|item| {
            ctx.fonts_mut(|f| {
                f.layout_no_wrap((*item).to_owned(), font.clone(), palette.text)
                    .size()
                    .x
            })
        })
        .fold(160.0_f32, f32::max)
        + 32.0;
    let height = items.len() as f32 * metrics::MENU_ITEM_H + 8.0;
    let mut pos = pos2(anchor.left(), anchor.top() - height - 6.0);
    if pos.y < ctx.content_rect().top() + 40.0 {
        pos.y = anchor.bottom() + 6.0;
    }
    let mut chosen = None;
    egui::Area::new(Id::unique(id_salt))
        .order(Order::Foreground)
        .fixed_pos(pos)
        .constrain_to(ctx.content_rect())
        .show(ctx, |ui| {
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
            for (index, item) in items.iter().enumerate() {
                let item_rect = Rect::from_min_size(
                    pos2(rect.left() + 4.0, y),
                    vec2(width - 8.0, metrics::MENU_ITEM_H),
                );
                y += metrics::MENU_ITEM_H;
                let response = widgets::hover_area(
                    ui,
                    item_rect,
                    Id::unique((id_salt, index)),
                    Sense::click(),
                    None,
                    Some(palette.menu_hover),
                    Some(palette.active),
                    4,
                );
                if checked == Some(index) {
                    let marker = Rect::from_center_size(
                        pos2(item_rect.left() + 14.0, item_rect.center().y),
                        Vec2::splat(12.0),
                    );
                    ui.painter()
                        .circle_filled(marker.center(), 3.0, palette.accent);
                }
                ui.painter().text(
                    pos2(item_rect.left() + 26.0, item_rect.center().y),
                    Align2::LEFT_CENTER,
                    *item,
                    font.clone(),
                    palette.text,
                );
                if response.clicked() {
                    chosen = Some(index);
                }
            }
        });
    chosen
}
