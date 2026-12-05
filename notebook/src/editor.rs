//! 文本编辑区：自绘背景、查找高亮、自动换行与缩放。

use std::ops::Range;
use std::sync::Arc;

use egui::text::{CCursor, CCursorRange, LayoutJob, TextFormat};
use egui::widgets::text_edit::TextEditState;
use egui::{Align, FontId, Galley, Id, Margin, ScrollArea, TextEdit, Ui, vec2};

use crate::fonts;
use crate::theme::Palette;

/// 编辑器一帧的输入参数。
pub struct EditorRequest<'a> {
    pub id: Id,
    pub text: &'a mut String,
    pub font_size: f32,
    pub wrap: bool,
    pub palette: &'a Palette,
    /// 全部匹配位置（字符下标）。
    pub highlights: &'a [Range<usize>],
    /// 当前匹配位置。
    pub current: Option<Range<usize>>,
    /// 需要滚动到可见位置的字符下标。
    pub reveal: Option<usize>,
}

/// 编辑器一帧的输出。
pub struct EditorOutput {
    pub changed: bool,
    pub cursor_char: usize,
    pub selection: Option<(usize, usize)>,
}

/// 固定边距，和 Windows 11 记事本接近。
const PAD_X: i8 = 14;
const PAD_Y: i8 = 10;

/// 绘制多行文本编辑器。
pub fn show(ui: &mut Ui, req: EditorRequest<'_>) -> EditorOutput {
    let EditorRequest {
        id,
        text,
        font_size,
        wrap,
        palette,
        highlights,
        current,
        reveal,
    } = req;
    let font_id = FontId::new(font_size, fonts::editor_family());
    let char_len = text.chars().count();

    let job_builder = |text: &str| {
        let mut job = LayoutJob::default();
        let normal = TextFormat {
            font_id: font_id.clone(),
            color: palette.text,
            line_height: Some(font_size * 1.45),
            ..Default::default()
        };
        if highlights.is_empty() {
            job.append(text, 0.0, normal);
            return job;
        }
        // 把字符下标换算成字节下标，并把匹配区间写成带背景色的分段。
        let mut byte_of_char: Vec<usize> = text.char_indices().map(|(b, _)| b).collect();
        byte_of_char.push(text.len());
        let mut ranges: Vec<(usize, usize, bool)> = highlights
            .iter()
            .map(|m| {
                let start = byte_of_char.get(m.start).copied().unwrap_or(text.len());
                let end = byte_of_char.get(m.end).copied().unwrap_or(text.len());
                let is_current = current.as_ref().is_some_and(|c| c == m);
                (start, end, is_current)
            })
            .collect();
        ranges.sort_by_key(|(start, _, _)| *start);
        let mut cursor = 0usize;
        for (start, end, is_current) in ranges {
            if start > cursor {
                job.append(&text[cursor..start], 0.0, normal.clone());
            }
            let background = if is_current {
                palette.find_current
            } else {
                palette.find_all
            };
            let mut fmt = normal.clone();
            fmt.background = background;
            job.append(&text[start..end], 0.0, fmt);
            cursor = end;
        }
        if cursor < text.len() {
            job.append(&text[cursor..], 0.0, normal.clone());
        }
        job
    };

    let wrap_width = if wrap {
        (ui.available_width() - f32::from(PAD_X) * 2.0).max(32.0)
    } else {
        f32::INFINITY
    };
    let mut layouter = |ui: &Ui, buffer: &dyn egui::TextBuffer, _width: f32| -> Arc<Galley> {
        let job = job_builder(buffer.as_str());
        let mut job = job;
        job.wrap.max_width = wrap_width;
        ui.ctx().fonts_mut(|f| f.layout_job(job))
    };

    // 不换行时需要知道最长行宽度，才能让 TextEdit 撑开水平滚动区域。
    let measured_width = if wrap {
        0.0
    } else {
        ui.ctx().fonts_mut(|f| {
            f.layout_no_wrap(text.clone(), font_id.clone(), palette.text)
                .size()
                .x
        })
    };

    // 让编辑器铺满整个可见区域，这样点击文字下方的空白也能定位光标。
    let viewport_height = ui.available_height();
    let mut scroll = if wrap {
        ScrollArea::vertical()
    } else {
        ScrollArea::both()
    };
    scroll = scroll.id_salt((id, "scroll")).auto_shrink([false, false]);

    let expected_width = if wrap {
        ui.available_width()
    } else {
        (measured_width + f32::from(PAD_X) * 2.0 + 24.0).max(ui.available_width())
    };

    let mut cursor_char = 0usize;
    let mut selection = None;
    let mut changed = false;

    let scroll_output = scroll.show(ui, |ui| {
        ui.set_min_width(expected_width - 24.0);
        let text_edit = TextEdit::multiline(text)
            .id(id)
            .font(font_id.clone())
            .text_color(palette.text)
            .frame(egui::Frame::new().inner_margin(Margin {
                left: PAD_X,
                right: PAD_X,
                top: PAD_Y,
                bottom: PAD_Y,
            }))
            .desired_width(expected_width - 24.0)
            .desired_rows(1)
            .min_size(vec2(
                expected_width - 24.0,
                (viewport_height - 6.0).max(40.0),
            ))
            .lock_focus(true)
            .layouter(&mut layouter);
        let out = text_edit.show(ui);
        changed = out.response.changed();
        if let Some(range) = out.cursor_range {
            cursor_char = range.primary.index.0;
            if range.primary.index != range.secondary.index {
                let (a, b) = (
                    range.primary.index.0.min(range.secondary.index.0),
                    range.primary.index.0.max(range.secondary.index.0),
                );
                selection = Some((a, b));
            }
        }

        if let Some(index) = reveal {
            let cursor = CCursor::new(index.min(char_len));
            let rect = out
                .galley
                .pos_from_cursor(cursor)
                .translate(out.galley_pos.to_vec2());
            ui.scroll_to_rect(rect.expand2(egui::vec2(0.0, 60.0)), Some(Align::Center));
        }
    });

    let _ = scroll_output;
    EditorOutput {
        changed,
        cursor_char,
        selection,
    }
}

/// 把字符下标转换为 (行, 列)，均从 1 开始。
pub fn line_col(text: &str, char_index: usize) -> (usize, usize) {
    let mut line = 1usize;
    let mut column = 1usize;
    for (count, ch) in text.chars().enumerate() {
        if count >= char_index {
            break;
        }
        if ch == '\n' {
            line += 1;
            column = 1;
        } else {
            column += 1;
        }
    }
    (line, column)
}

/// 字符下标转字节下标。
pub fn byte_index(text: &str, char_index: usize) -> usize {
    text.char_indices()
        .nth(char_index)
        .map_or(text.len(), |(byte, _)| byte)
}

/// 新建选项卡时把光标放到开头，与 Windows 记事本一致。
pub fn init_cursor(ctx: &egui::Context, id: Id) {
    let mut state = TextEditState::default();
    state.cursor.set_char_range(Some(CCursorRange {
        primary: CCursor::new(0),
        secondary: CCursor::new(0),
        h_pos: None,
    }));
    state.store(ctx, id);
}

/// 设置光标位置（用于查找跳转、撤销等）。
pub fn set_cursor(ctx: &egui::Context, id: Id, range: Option<(usize, usize)>) {
    if let Some(mut state) = TextEditState::load(ctx, id) {
        match range {
            Some((start, end)) => {
                state.cursor.set_char_range(Some(CCursorRange {
                    primary: CCursor::new(end),
                    secondary: CCursor::new(start),
                    h_pos: None,
                }));
            }
            None => state.cursor.set_char_range(None),
        }
        state.store(ctx, id);
    }
}
