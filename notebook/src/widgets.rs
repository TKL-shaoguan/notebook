//! 通用自绘小部件：悬停底色、文字截断、按钮等。

use std::sync::Arc;

use egui::{
    Align2, Color32, CornerRadius, FontId, Galley, Id, Painter, Rect, Response, Sense, Stroke,
    StrokeKind, Ui,
};

use crate::theme::Palette;

/// 在给定矩形上注册交互，并在悬停/按下时绘制底色。
#[expect(
    clippy::too_many_arguments,
    reason = "低层绘制辅助函数，每个参数对应一种交互态的底色"
)]
pub fn hover_area(
    ui: &mut Ui,
    rect: Rect,
    id: Id,
    sense: Sense,
    base: Option<Color32>,
    hover: Option<Color32>,
    pressed: Option<Color32>,
    radius: u8,
) -> Response {
    let response = ui.interact(rect, id, sense);
    let fill = if response.is_pointer_button_down_on() {
        pressed.or(hover)
    } else if response.hovered() {
        hover
    } else {
        base
    };
    if let Some(color) = fill {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(radius), color);
    }
    response
}

/// 单行文字，超出宽度时以省略号截断。
pub fn elide(ui: &Ui, text: &str, font: FontId, color: Color32, max_width: f32) -> Arc<Galley> {
    let painter = ui.painter();
    let full = painter.layout_no_wrap(text.to_owned(), font.clone(), color);
    if full.size().x <= max_width {
        return full;
    }
    let ellipsis = '\u{2026}';
    let mut chars: Vec<char> = text.chars().collect();
    while !chars.is_empty() {
        chars.pop();
        let candidate: String = chars.iter().chain(std::iter::once(&ellipsis)).collect();
        let galley = painter.layout_no_wrap(candidate, font.clone(), color);
        if galley.size().x <= max_width {
            return galley;
        }
    }
    painter.layout_no_wrap(ellipsis.to_string(), font, color)
}

/// 带圆角的描边矩形。
pub fn outline(painter: &Painter, rect: Rect, radius: u8, color: Color32, width: f32) {
    painter.rect_stroke(
        rect,
        CornerRadius::same(radius),
        Stroke::new(width, color),
        StrokeKind::Inside,
    );
}

/// 开关（设置页的自动换行等）。
pub fn toggle(ui: &mut Ui, rect: Rect, id: Id, on: bool, palette: &Palette) -> Response {
    let response = ui.interact(rect, id, Sense::click());
    let track = Rect::from_center_size(rect.center(), egui::vec2(40.0, 20.0));
    let fill = if on {
        palette.accent
    } else {
        palette.text_disabled
    };
    ui.painter()
        .rect_filled(track, CornerRadius::same(10), fill);
    let knob_x = if on {
        track.right() - 10.0
    } else {
        track.left() + 10.0
    };
    ui.painter()
        .circle_filled(egui::pos2(knob_x, track.center().y), 7.0, palette.content);
    response
}

/// 普通按钮（对话框里的确定/取消）。
pub fn dialog_button(
    ui: &mut Ui,
    rect: Rect,
    id: Id,
    label: &str,
    font: FontId,
    palette: &Palette,
    primary: bool,
) -> Response {
    let response = ui.interact(rect, id, Sense::click());
    let hovered = response.hovered();
    let (fill, text_color, border) = if primary {
        (
            if hovered {
                palette.accent.gamma_multiply(1.1)
            } else {
                palette.accent
            },
            palette.on_accent,
            None,
        )
    } else {
        (
            if hovered {
                palette.menu_hover
            } else {
                palette.content
            },
            palette.text,
            Some(palette.stroke),
        )
    };
    ui.painter().rect_filled(rect, CornerRadius::same(4), fill);
    if let Some(border) = border {
        outline(ui.painter(), rect, 4, border, 1.0);
    }
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        font,
        text_color,
    );
    response
}
