//! 查找/替换浮出栏，模仿 Windows 11 记事本的布局。

use egui::{
    Align2, Color32, CornerRadius, FontId, Frame, Id, Order, Rect, Sense, Stroke, TextEdit, Ui,
    Vec2, pos2, vec2,
};

use crate::icons;
use crate::theme::{Palette, metrics};
use crate::widgets;

/// 查找栏状态。
#[derive(Debug, Default)]
pub struct FindState {
    pub open: bool,
    pub replace: bool,
    pub query: String,
    pub replacement: String,
    pub match_case: bool,
    /// 打开时自动聚焦到输入框。
    pub focus: bool,
}

/// 查找栏产生的动作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FindAction {
    Next,
    Prev,
    Close,
    ReplaceOne,
    ReplaceAll,
}

/// 在编辑区右上角绘制查找栏。
pub fn show(
    ctx: &egui::Context,
    area: Rect,
    state: &mut FindState,
    palette: &Palette,
) -> Option<FindAction> {
    if !state.open {
        return None;
    }
    let width = 420.0_f32.min(area.width() - 24.0);
    let height = if state.replace { 92.0 } else { 48.0 };
    let pos = pos2(area.right() - width - 12.0, area.top() + 12.0);
    let mut action = None;

    egui::Area::new(Id::unique("findbar"))
        .order(Order::Foreground)
        .fixed_pos(pos)
        .constrain_to(ctx.content_rect())
        .show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
            ui.painter().rect_filled(
                rect.expand(6.0),
                CornerRadius::same(10),
                Color32::from_black_alpha(16),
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

            let font = FontId::proportional(13.0);
            let row_h = 30.0;
            let top = rect.top() + 9.0;
            let close_w = 28.0;
            let arrows_w = 56.0;
            let case_w = 104.0;
            let input_left = rect.left() + 10.0;
            let input_right = rect.right() - 10.0 - close_w - arrows_w - case_w;
            let input_rect = Rect::from_min_size(
                pos2(input_left, top),
                vec2((input_right - input_left).max(60.0), row_h),
            );

            let response = text_field(
                ui,
                input_rect,
                Id::unique("find_query"),
                &mut state.query,
                if state.replace {
                    "查找内容"
                } else {
                    "查找"
                },
                palette,
                &font,
            );
            if state.focus {
                response.request_focus();
                state.focus = false;
            }
            if response.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                action = Some(FindAction::Next);
            }

            // 区分大小写
            let case_rect =
                Rect::from_min_size(pos2(input_rect.right() + 8.0, top), vec2(case_w, row_h));
            let case_resp = widgets::hover_area(
                ui,
                case_rect,
                Id::unique("find_case"),
                Sense::click(),
                None,
                Some(palette.hover),
                Some(palette.active),
                4,
            );
            let box_rect = Rect::from_center_size(
                pos2(case_rect.left() + 12.0, case_rect.center().y),
                Vec2::splat(14.0),
            );
            if state.match_case {
                ui.painter()
                    .rect_filled(box_rect, CornerRadius::same(3), palette.accent);
                let c = box_rect.center();
                let stroke = Stroke::new(1.6, palette.on_accent);
                ui.painter()
                    .line_segment([pos2(c.x - 4.0, c.y), pos2(c.x - 1.2, c.y + 2.8)], stroke);
                ui.painter().line_segment(
                    [pos2(c.x - 1.2, c.y + 2.8), pos2(c.x + 4.0, c.y - 3.0)],
                    stroke,
                );
            } else {
                ui.painter()
                    .rect_filled(box_rect, CornerRadius::same(3), palette.content);
                widgets::outline(ui.painter(), box_rect, 3, palette.text_weak, 1.0);
            }
            ui.painter().text(
                pos2(box_rect.right() + 8.0, case_rect.center().y),
                Align2::LEFT_CENTER,
                "区分大小写",
                font.clone(),
                palette.text,
            );
            if case_resp.clicked() {
                state.match_case = !state.match_case;
            }

            // 上一个 / 下一个
            let btn_prev = Rect::from_center_size(
                pos2(case_rect.right() + 20.0, case_rect.center().y),
                Vec2::splat(26.0),
            );
            let prev = widgets::hover_area(
                ui,
                btn_prev,
                Id::unique("find_prev"),
                Sense::click(),
                None,
                Some(palette.hover),
                Some(palette.active),
                4,
            );
            icons::arrow_up(ui.painter(), btn_prev, palette.text, 1.3);
            if prev.clicked() {
                action = Some(FindAction::Prev);
            }
            let btn_next = Rect::from_center_size(
                pos2(btn_prev.right() + 16.0, case_rect.center().y),
                Vec2::splat(26.0),
            );
            let next = widgets::hover_area(
                ui,
                btn_next,
                Id::unique("find_next"),
                Sense::click(),
                None,
                Some(palette.hover),
                Some(palette.active),
                4,
            );
            icons::arrow_down(ui.painter(), btn_next, palette.text, 1.3);
            if next.clicked() {
                action = Some(FindAction::Next);
            }

            // 关闭
            let close_rect = Rect::from_center_size(
                pos2(rect.right() - 18.0, rect.top() + 24.0),
                Vec2::splat(26.0),
            );
            let close = widgets::hover_area(
                ui,
                close_rect,
                Id::unique("find_close"),
                Sense::click(),
                None,
                Some(palette.hover),
                Some(palette.active),
                4,
            );
            icons::close(ui.painter(), close_rect, palette.text, 1.2);
            if close.clicked() {
                action = Some(FindAction::Close);
            }

            if state.replace {
                let row_top = top + row_h + 10.0;
                let replace_rect = Rect::from_min_size(
                    pos2(input_left, row_top),
                    vec2((rect.width() - 20.0 - 74.0 * 2.0 - 8.0).max(120.0), row_h),
                );
                text_field(
                    ui,
                    replace_rect,
                    Id::unique("find_replace"),
                    &mut state.replacement,
                    "替换为",
                    palette,
                    &font,
                );
                let one_rect = Rect::from_min_size(
                    pos2(replace_rect.right() + 8.0, row_top),
                    vec2(74.0, row_h),
                );
                let one = widgets::dialog_button(
                    ui,
                    one_rect,
                    Id::unique("replace_one"),
                    "替换",
                    font.clone(),
                    palette,
                    false,
                );
                if one.clicked() {
                    action = Some(FindAction::ReplaceOne);
                }
                let all_rect =
                    Rect::from_min_size(pos2(one_rect.right() + 8.0, row_top), vec2(74.0, row_h));
                let all = widgets::dialog_button(
                    ui,
                    all_rect,
                    Id::unique("replace_all"),
                    "全部替换",
                    font.clone(),
                    palette,
                    false,
                );
                if all.clicked() {
                    action = Some(FindAction::ReplaceAll);
                }
            }
        });
    action
}

/// 一个带边框的单行输入框。
fn text_field(
    ui: &mut Ui,
    rect: Rect,
    id: Id,
    value: &mut String,
    hint: &str,
    palette: &Palette,
    font: &FontId,
) -> egui::Response {
    let is_focused = ui.memory(|m| m.has_focus(id));
    let frame = Frame::new()
        .fill(palette.content)
        .stroke(Stroke::new(
            1.0,
            if is_focused {
                palette.accent
            } else {
                palette.stroke
            },
        ))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(egui::Margin {
            left: 8,
            right: 8,
            top: 4,
            bottom: 4,
        });
    ui.put(
        rect,
        TextEdit::singleline(value)
            .id(id)
            .frame(frame)
            .font(font.clone())
            .text_color(palette.text)
            .hint_text(hint.to_owned())
            .desired_width(rect.width() - 16.0),
    )
}
