//! 用矢量线条绘制 Windows 11 风格的小图标，避免依赖图标字体。

use egui::{Color32, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2, pos2, vec2};

/// 关闭（X）。
pub fn close(p: &Painter, r: Rect, color: Color32, width: f32) {
    let s = r.width().min(r.height()) * 0.5;
    let c = r.center();
    let d = s / 2.0;
    let stroke = Stroke::new(width, color);
    p.line_segment([c + vec2(-d, -d), c + vec2(d, d)], stroke);
    p.line_segment([c + vec2(d, -d), c + vec2(-d, d)], stroke);
}

/// 最小化。
pub fn minimize(p: &Painter, r: Rect, color: Color32, width: f32) {
    let c = r.center();
    let half = r.width() * 0.22;
    p.line_segment(
        [pos2(c.x - half, c.y), pos2(c.x + half, c.y)],
        Stroke::new(width, color),
    );
}

/// 最大化：一个方框。
pub fn maximize(p: &Painter, r: Rect, color: Color32, width: f32) {
    let c = r.center();
    let half = r.width() * 0.2;
    let rect = Rect::from_center_size(c, Vec2::splat(half * 2.0));
    p.rect_stroke(
        rect,
        1.0,
        Stroke::new(width * 0.9, color),
        StrokeKind::Inside,
    );
}

/// 还原：两个错开的方框。
pub fn restore(p: &Painter, r: Rect, color: Color32, width: f32) {
    let c = r.center();
    let half = r.width() * 0.18;
    let back = Rect::from_min_size(pos2(c.x - half, c.y - half), Vec2::splat(half * 2.0));
    p.rect_stroke(
        back,
        1.0,
        Stroke::new(width * 0.8, color),
        StrokeKind::Inside,
    );
    let front = Rect::from_min_size(
        pos2(c.x - half + width, c.y - half + width),
        Vec2::splat(half * 2.0),
    );
    p.rect_filled(front, 1.0, Color32::TRANSPARENT);
    p.rect_stroke(
        front,
        1.0,
        Stroke::new(width * 0.9, color),
        StrokeKind::Inside,
    );
}

/// 加号。
pub fn plus(p: &Painter, r: Rect, color: Color32, width: f32) {
    let c = r.center();
    let half = r.width() * 0.22;
    let stroke = Stroke::new(width, color);
    p.line_segment([pos2(c.x - half, c.y), pos2(c.x + half, c.y)], stroke);
    p.line_segment([pos2(c.x, c.y - half), pos2(c.x, c.y + half)], stroke);
}

/// 向下的箭头，用于下拉与新增菜单。
pub fn chevron_down(p: &Painter, r: Rect, color: Color32, width: f32) {
    let c = r.center();
    let w = r.width() * 0.16;
    let h = w * 0.55;
    let stroke = Stroke::new(width, color);
    p.line_segment([pos2(c.x - w, c.y - h), pos2(c.x, c.y + h)], stroke);
    p.line_segment([pos2(c.x, c.y + h), pos2(c.x + w, c.y - h)], stroke);
}

/// 向右的箭头，用于子菜单。
pub fn chevron_right(p: &Painter, r: Rect, color: Color32, width: f32) {
    let c = r.center();
    let h = r.height() * 0.16;
    let w = h * 0.55;
    let stroke = Stroke::new(width, color);
    p.line_segment([pos2(c.x - w, c.y - h), pos2(c.x + w, c.y)], stroke);
    p.line_segment([pos2(c.x + w, c.y), pos2(c.x - w, c.y + h)], stroke);
}

/// 向下的箭头，用于查找栏。
pub fn arrow_down(p: &Painter, r: Rect, color: Color32, width: f32) {
    chevron_down(p, r, color, width);
}

/// 向上的箭头。
pub fn arrow_up(p: &Painter, r: Rect, color: Color32, width: f32) {
    let c = r.center();
    let w = r.width() * 0.16;
    let h = w * 0.55;
    let stroke = Stroke::new(width, color);
    p.line_segment([pos2(c.x - w, c.y + h), pos2(c.x, c.y - h)], stroke);
    p.line_segment([pos2(c.x, c.y - h), pos2(c.x + w, c.y + h)], stroke);
}

/// 齿轮（设置）。
pub fn gear(p: &Painter, r: Rect, color: Color32, width: f32) {
    let c = r.center();
    let radius = r.width() * 0.19;
    p.circle_stroke(c, radius, Stroke::new(width, color));
    let inner = radius * 0.4;
    p.circle_stroke(c, inner * 0.9, Stroke::new(width * 0.8, color));
    for i in 0..8 {
        let angle = std::f32::consts::TAU * i as f32 / 8.0;
        let dir = vec2(angle.cos(), angle.sin());
        p.line_segment(
            [
                c + dir * (radius + width * 0.4),
                c + dir * (radius + width * 2.6),
            ],
            Stroke::new(width * 1.5, color),
        );
    }
}

/// 文件夹图标。
pub fn folder(p: &Painter, r: Rect, color: Color32, width: f32) {
    let w = r.width() * 0.74;
    let h = r.height() * 0.52;
    let left = r.center().x - w / 2.0;
    let right = r.center().x + w / 2.0;
    let top = r.center().y - h / 2.0 + 1.0;
    let bottom = top + h;
    let tab_h = h * 0.2;
    let tab_w = w * 0.42;
    let points = vec![
        pos2(left, top + tab_h),
        pos2(left, top),
        pos2(left + tab_w, top),
        pos2(left + tab_w + h * 0.12, top + tab_h),
        pos2(right, top + tab_h),
        pos2(right, bottom),
        pos2(left, bottom),
        pos2(left, top + tab_h),
    ];
    p.add(egui::Shape::line(points, Stroke::new(width, color)));
}

/// 文档图标。
pub fn file(p: &Painter, r: Rect, color: Color32, width: f32) {
    let rect = Rect::from_center_size(r.center(), vec2(r.width() * 0.5, r.height() * 0.66));
    p.rect_stroke(
        rect,
        1.5,
        Stroke::new(width * 0.9, color),
        StrokeKind::Inside,
    );
    let stroke = Stroke::new(width * 0.7, color);
    for i in 0..2 {
        let y = rect.top() + rect.height() * (0.42 + 0.22 * i as f32);
        p.line_segment(
            [
                pos2(rect.left() + rect.width() * 0.2, y),
                pos2(rect.right() - rect.width() * 0.2, y),
            ],
            stroke,
        );
    }
}

/// 向上返回的箭头。
pub fn back(p: &Painter, r: Rect, color: Color32, width: f32) {
    let c = r.center();
    let half = r.width() * 0.2;
    let stroke = Stroke::new(width, color);
    p.line_segment([pos2(c.x - half, c.y), pos2(c.x + half, c.y)], stroke);
    p.line_segment(
        [
            pos2(c.x - half, c.y),
            pos2(c.x - half * 0.2, c.y - half * 0.8),
        ],
        stroke,
    );
    p.line_segment(
        [
            pos2(c.x - half, c.y),
            pos2(c.x - half * 0.2, c.y + half * 0.8),
        ],
        stroke,
    );
}

/// 修改标记：一个小圆点。
pub fn dot(p: &Painter, center: Pos2, radius: f32, color: Color32) {
    p.circle_filled(center, radius, color);
}
