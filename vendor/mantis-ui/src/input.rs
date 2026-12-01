use gpui::{
    AnyElement, Bounds, ClipboardItem, Context, ElementInputHandler, EntityInputHandler,
    EventEmitter, FocusHandle, Focusable, Font, InteractiveElement, IntoElement, KeyDownEvent,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Point,
    Render, ScrollHandle, SharedString, StatefulInteractiveElement, Styled, TextRun,
    UTF16Selection, Window, black, canvas, div, font, px,
};
use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::rc::Rc;

#[derive(Clone, Debug)]
pub struct Submitted(pub String);

#[derive(Clone, Debug)]
pub struct Changed(pub String);

fn read_paste(cx: &mut gpui::App) -> Option<String> {
    cx.read_from_clipboard().and_then(|item| item.text())
}

fn write_copy(cx: &mut gpui::App, text: String) {
    cx.write_to_clipboard(ClipboardItem::new_string(text));
}

fn is_printable(ks: &gpui::Keystroke) -> bool {
    !ks.modifiers.platform
        && ((!ks.modifiers.control && !ks.modifiers.alt)
            || (ks.modifiers.control && ks.modifiers.alt))
}

fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

fn utf16_offset_to_byte(s: &str, u16_target: usize) -> usize {
    let mut u16_pos = 0usize;
    for (b_idx, ch) in s.char_indices() {
        if u16_pos >= u16_target {
            return b_idx;
        }
        u16_pos += ch.len_utf16();
    }
    s.len()
}

fn utf16_range_to_byte_range(s: &str, range: Range<usize>) -> Range<usize> {
    let start = utf16_offset_to_byte(s, range.start);
    if range.start >= range.end {
        return start..start;
    }
    let end = utf16_offset_to_byte(s, range.end);
    start..end.max(start)
}

fn byte_range_to_utf16_range(s: &str, range: Range<usize>) -> Range<usize> {
    let start = utf16_len(&s[..range.start.min(s.len())]);
    let end = utf16_len(&s[..range.end.min(s.len())]);
    start..end.max(start)
}

fn prev_char_boundary(s: &str, pos: usize) -> usize {
    let pos = pos.min(s.len());
    if pos == 0 {
        return 0;
    }
    let mut p = pos - 1;
    while p > 0 && !s.is_char_boundary(p) {
        p -= 1;
    }
    p
}

fn next_char_boundary(s: &str, pos: usize) -> usize {
    let pos = pos.min(s.len());
    if pos >= s.len() {
        return s.len();
    }
    let mut p = pos + 1;
    while p < s.len() && !s.is_char_boundary(p) {
        p += 1;
    }
    p
}

fn is_word_char(ch: char) -> bool {
    !ch.is_whitespace() && !ch.is_ascii_punctuation()
}

fn prev_word_boundary(s: &str, pos: usize) -> usize {
    let mut p = pos.min(s.len());
    while p > 0 {
        let prev = prev_char_boundary(s, p);
        let ch = s[prev..p].chars().next().unwrap_or(' ');
        if !ch.is_whitespace() {
            break;
        }
        p = prev;
    }
    if p == 0 {
        return 0;
    }
    let first_prev = prev_char_boundary(s, p);
    let target_is_word = is_word_char(s[first_prev..p].chars().next().unwrap_or(' '));
    p = first_prev;
    while p > 0 {
        let prev = prev_char_boundary(s, p);
        let ch = s[prev..p].chars().next().unwrap_or(' ');
        if is_word_char(ch) != target_is_word || ch.is_whitespace() {
            break;
        }
        p = prev;
    }
    p
}

fn next_word_boundary(s: &str, pos: usize) -> usize {
    let mut p = pos.min(s.len());
    if p < s.len() {
        let first_next = next_char_boundary(s, p);
        let first_ch = s[p..first_next].chars().next().unwrap_or(' ');
        if !first_ch.is_whitespace() {
            let target_is_word = is_word_char(first_ch);
            p = first_next;
            while p < s.len() {
                let next = next_char_boundary(s, p);
                let ch = s[p..next].chars().next().unwrap_or(' ');
                if ch.is_whitespace() || is_word_char(ch) != target_is_word {
                    break;
                }
                p = next;
            }
        }
    }
    while p < s.len() {
        let next = next_char_boundary(s, p);
        let ch = s[p..next].chars().next().unwrap_or(' ');
        if !ch.is_whitespace() {
            break;
        }
        p = next;
    }
    p
}

fn advance_chars_in_slice(slice: &str, char_count: usize) -> usize {
    slice
        .char_indices()
        .nth(char_count)
        .map_or(slice.len(), |(idx, _)| idx)
}

struct EditOp {
    offset: usize,
    removed: String,
    inserted: String,
    prev_anchor: usize,
    prev_cursor: usize,
    next_anchor: usize,
    next_cursor: usize,
}

struct EditState {
    cursor: usize,
    anchor: usize,
    marked: Option<Range<usize>>,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    metrics: Rc<RefCell<(Pixels, Pixels, Font)>>,
    dragging: bool,
    single_line: bool,
    goal_col: Option<usize>,
    undo_stack: Vec<EditOp>,
    redo_stack: Vec<EditOp>,
}

impl EditState {
    fn new(single_line: bool) -> Self {
        Self {
            cursor: 0,
            anchor: 0,
            marked: None,
            bounds: Rc::new(Cell::new(Bounds::default())),
            metrics: Rc::new(RefCell::new((px(13.), px(18.), font(".SystemUIFont")))),
            dragging: false,
            single_line,
            goal_col: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    fn reset_to_end(&mut self, value: &str) {
        self.cursor = value.len();
        self.anchor = self.cursor;
        self.marked = None;
        self.goal_col = None;
        self.undo_stack.clear();
        self.redo_stack.clear();
    }

    fn reset_to_start(&mut self) {
        self.cursor = 0;
        self.anchor = 0;
        self.marked = None;
        self.goal_col = None;
        self.undo_stack.clear();
        self.redo_stack.clear();
    }

    fn record_edit(
        &mut self,
        offset: usize,
        removed: String,
        inserted: String,
        prev_anchor: usize,
        prev_cursor: usize,
    ) {
        if self.undo_stack.len() >= 200 {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(EditOp {
            offset,
            removed,
            inserted,
            prev_anchor,
            prev_cursor,
            next_anchor: self.anchor,
            next_cursor: self.cursor,
        });
        self.redo_stack.clear();
    }

    fn apply_range(
        &mut self,
        value: &mut String,
        range: Range<usize>,
        text: &str,
        record_undo: bool,
    ) {
        let prev_anchor = self.anchor;
        let prev_cursor = self.cursor;
        let start = range.start;
        let removed = if record_undo {
            value[range.clone()].to_string()
        } else {
            String::new()
        };
        value.replace_range(range, text);
        self.cursor = start + text.len();
        self.anchor = self.cursor;
        self.marked = None;
        if record_undo {
            self.record_edit(start, removed, text.to_string(), prev_anchor, prev_cursor);
        }
    }

    fn undo(&mut self, value: &mut String) -> bool {
        let Some(op) = self.undo_stack.pop() else {
            return false;
        };
        let end = (op.offset + op.inserted.len()).min(value.len());
        value.replace_range(op.offset..end, &op.removed);
        self.anchor = op.prev_anchor.min(value.len());
        self.cursor = op.prev_cursor.min(value.len());
        self.marked = None;
        self.redo_stack.push(op);
        true
    }

    fn redo(&mut self, value: &mut String) -> bool {
        let Some(op) = self.redo_stack.pop() else {
            return false;
        };
        let end = (op.offset + op.removed.len()).min(value.len());
        value.replace_range(op.offset..end, &op.inserted);
        self.anchor = op.next_anchor.min(value.len());
        self.cursor = op.next_cursor.min(value.len());
        self.marked = None;
        self.undo_stack.push(op);
        true
    }

    fn selection_range(&self, len: usize) -> Range<usize> {
        let a = self.anchor.min(len);
        let c = self.cursor.min(len);
        a.min(c)..a.max(c)
    }

    fn has_selection(&self, len: usize) -> bool {
        self.anchor.min(len) != self.cursor.min(len)
    }

    fn move_to(&mut self, pos: usize, len: usize, extend: bool) {
        self.cursor = pos.min(len);
        if !extend {
            self.anchor = self.cursor;
        }
        self.marked = None;
        self.goal_col = None;
    }

    fn select_all(&mut self, len: usize) {
        self.anchor = 0;
        self.cursor = len;
        self.marked = None;
        self.goal_col = None;
    }

    fn replace_selection(&mut self, value: &mut String, text: &str) {
        let r = self.selection_range(value.len());
        self.apply_range(value, r, text, true);
    }

    fn backspace(&mut self, value: &mut String, word: bool) -> bool {
        if self.has_selection(value.len()) {
            self.replace_selection(value, "");
            return true;
        }
        if self.cursor > 0 {
            let prev = if word {
                prev_word_boundary(value, self.cursor)
            } else {
                prev_char_boundary(value, self.cursor)
            };
            self.apply_range(value, prev..self.cursor, "", true);
            return true;
        }
        false
    }

    fn delete(&mut self, value: &mut String, word: bool) -> bool {
        if self.has_selection(value.len()) {
            self.replace_selection(value, "");
            return true;
        }
        if self.cursor < value.len() {
            let next = if word {
                next_word_boundary(value, self.cursor)
            } else {
                next_char_boundary(value, self.cursor)
            };
            self.apply_range(value, self.cursor..next, "", true);
            return true;
        }
        false
    }

    fn move_vertical(&mut self, value: &str, down: bool, extend: bool) {
        let cur = self.cursor.min(value.len());
        let line_start = value[..cur].rfind('\n').map_or(0, |i| i + 1);
        let line_end = value[cur..].find('\n').map_or(value.len(), |i| cur + i);
        let col_chars = self
            .goal_col
            .unwrap_or_else(|| value[line_start..cur].chars().count());
        let next_pos = if !down {
            if line_start == 0 {
                0
            } else {
                let prev_end = line_start - 1;
                let prev_start = value[..prev_end].rfind('\n').map_or(0, |i| i + 1);
                prev_start + advance_chars_in_slice(&value[prev_start..prev_end], col_chars)
            }
        } else if line_end >= value.len() {
            value.len()
        } else {
            let next_start = line_end + 1;
            let next_end = value[next_start..]
                .find('\n')
                .map_or(value.len(), |i| next_start + i);
            next_start + advance_chars_in_slice(&value[next_start..next_end], col_chars)
        };
        self.move_to(next_pos, value.len(), extend);
        self.goal_col = Some(col_chars);
    }

    fn byte_index_for_point(
        &self,
        value: &str,
        password: bool,
        point: Point<Pixels>,
        pad_x: f32,
        pad_y: f32,
        scroll_y: f32,
        window: &Window,
    ) -> usize {
        let b = self.bounds.get();
        let (font_size, line_h_px, text_font) = self.metrics.borrow().clone();
        let line_h = f32::from(line_h_px).max(18.0);
        let rel_x = (f32::from(point.x - b.origin.x) - pad_x).max(0.0);

        let shape_col = |line_str: &str| -> usize {
            if line_str.is_empty() {
                return 0;
            }
            let shaped_str: String = if password {
                "*".repeat(line_str.chars().count())
            } else {
                line_str.to_string()
            };
            let run = TextRun {
                len: shaped_str.len(),
                font: text_font.clone(),
                color: black(),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let shaped =
                window
                    .text_system()
                    .shape_line(shaped_str.into(), font_size, &[run], None);
            let idx = shaped.closest_index_for_x(px(rel_x));
            if password {
                advance_chars_in_slice(line_str, idx)
            } else {
                idx.min(line_str.len())
            }
        };

        if self.single_line {
            return shape_col(value);
        }
        let rel_y = (f32::from(point.y - b.origin.y) - pad_y + scroll_y).max(0.0);
        let target_line = (rel_y / line_h).floor() as usize;
        let mut line_start = 0usize;
        let mut line_idx = 0usize;
        for (i, ch) in value.char_indices() {
            if line_idx == target_line {
                let line_end = value[line_start..]
                    .find('\n')
                    .map_or(value.len(), |n| line_start + n);
                return line_start + shape_col(&value[line_start..line_end]);
            }
            if ch == '\n' {
                line_idx += 1;
                line_start = i + 1;
            }
        }
        let line_end = value[line_start..]
            .find('\n')
            .map_or(value.len(), |n| line_start + n);
        line_start + shape_col(&value[line_start..line_end])
    }

    fn bounds_for_range(
        &self,
        value: &str,
        password: bool,
        range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        pad_x: f32,
        pad_y: f32,
        scroll_y: f32,
        window: &Window,
    ) -> Bounds<Pixels> {
        let byte_pos = utf16_offset_to_byte(value, range_utf16.start).min(value.len());
        let (font_size, line_h_px, text_font) = self.metrics.borrow().clone();
        let line_h = f32::from(line_h_px).max(18.0);
        let (line_idx, line_start) = if self.single_line {
            (0usize, 0usize)
        } else {
            let line_idx = value[..byte_pos].bytes().filter(|&b| b == b'\n').count();
            let line_start = value[..byte_pos].rfind('\n').map_or(0, |i| i + 1);
            (line_idx, line_start)
        };
        let prefix = &value[line_start..byte_pos];
        let x_off = if prefix.is_empty() {
            0.0
        } else {
            let shaped_str: String = if password {
                "*".repeat(prefix.chars().count())
            } else {
                prefix.to_string()
            };
            let run = TextRun {
                len: shaped_str.len(),
                font: text_font,
                color: black(),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            f32::from(
                window
                    .text_system()
                    .shape_line(shaped_str.into(), font_size, &[run], None)
                    .width,
            )
        };
        let x = element_bounds.origin.x + px(pad_x + x_off);
        let y = element_bounds.origin.y + px(pad_y + line_idx as f32 * line_h - scroll_y);
        Bounds::new(Point::new(x, y), gpui::Size::new(px(2.0), px(line_h)))
    }

    fn selected_text_range(&self, value: &str) -> UTF16Selection {
        let len = value.len();
        let r = self.selection_range(len);
        UTF16Selection {
            range: byte_range_to_utf16_range(value, r),
            reversed: self.cursor.min(len) < self.anchor.min(len),
        }
    }

    fn marked_text_range(&self, value: &str) -> Option<Range<usize>> {
        self.marked
            .as_ref()
            .map(|r| byte_range_to_utf16_range(value, r.clone()))
    }

    fn commit_text(&mut self, value: &mut String, range: Option<Range<usize>>, text: &str) {
        let clean = if self.single_line {
            text.replace("\r\n", " ").replace(['\r', '\n'], " ")
        } else {
            text.replace("\r\n", "\n")
        };
        let was_marked = self.marked.take();
        let br = range
            .map(|r| utf16_range_to_byte_range(value, r))
            .or(was_marked.clone())
            .unwrap_or_else(|| self.selection_range(value.len()));
        let replaces_exact_mark = was_marked.as_ref().is_some_and(|m| br == *m);
        self.apply_range(value, br, &clean, !replaces_exact_mark);
        if replaces_exact_mark
            && let Some(last) = self.undo_stack.last_mut()
            && was_marked.is_some_and(|m| last.offset == m.start)
        {
            last.inserted = clean;
            last.next_anchor = self.anchor;
            last.next_cursor = self.cursor;
        }
    }

    fn mark_text(
        &mut self,
        value: &mut String,
        range: Option<Range<usize>>,
        new_text: &str,
        new_selected_range: Option<Range<usize>>,
    ) {
        let is_initial = self.marked.is_none();
        let prev_anchor = self.anchor;
        let prev_cursor = self.cursor;
        let clean = if self.single_line {
            new_text.replace("\r\n", " ").replace(['\r', '\n'], " ")
        } else {
            new_text.replace("\r\n", "\n")
        };
        let br = range
            .map(|r| utf16_range_to_byte_range(value, r))
            .or_else(|| self.marked.take())
            .unwrap_or_else(|| self.selection_range(value.len()));
        let start = br.start;
        let removed = if is_initial {
            value[br.clone()].to_string()
        } else {
            String::new()
        };
        value.replace_range(br, &clean);
        self.marked = if clean.is_empty() {
            None
        } else {
            Some(start..start + clean.len())
        };
        if let Some(sr) = new_selected_range {
            self.anchor = start + utf16_offset_to_byte(&clean, sr.start);
            self.cursor = start + utf16_offset_to_byte(&clean, sr.end);
        } else {
            self.cursor = start + clean.len();
            self.anchor = self.cursor;
        }
        if is_initial {
            self.record_edit(start, removed, clean, prev_anchor, prev_cursor);
        } else if let Some(last) = self.undo_stack.last_mut() {
            last.inserted = clean;
            last.next_anchor = self.anchor;
            last.next_cursor = self.cursor;
        }
    }
}

enum CommonKeyResult {
    NotHandled,
    Moved,
    Edited,
}

fn handle_common_key(
    buf: &mut EditState,
    value: &mut String,
    password: bool,
    ks: &gpui::Keystroke,
    cx: &mut gpui::App,
) -> CommonKeyResult {
    let mod_cmd = (ks.modifiers.control || ks.modifiers.platform) && !ks.modifiers.alt;
    if mod_cmd {
        if ks.key.eq_ignore_ascii_case("a") {
            buf.select_all(value.len());
            return CommonKeyResult::Moved;
        }
        if ks.key.eq_ignore_ascii_case("c") {
            if !password && buf.has_selection(value.len()) {
                let r = buf.selection_range(value.len());
                write_copy(cx, value[r].to_string());
            }
            return CommonKeyResult::Moved;
        }
        if ks.key.eq_ignore_ascii_case("x") {
            if !password && buf.has_selection(value.len()) {
                let r = buf.selection_range(value.len());
                write_copy(cx, value[r].to_string());
                buf.replace_selection(value, "");
                return CommonKeyResult::Edited;
            }
            return CommonKeyResult::Moved;
        }
        if ks.key.eq_ignore_ascii_case("z") {
            let changed = if ks.modifiers.shift {
                buf.redo(value)
            } else {
                buf.undo(value)
            };
            return if changed {
                CommonKeyResult::Edited
            } else {
                CommonKeyResult::Moved
            };
        }
        if ks.key.eq_ignore_ascii_case("y") {
            return if buf.redo(value) {
                CommonKeyResult::Edited
            } else {
                CommonKeyResult::Moved
            };
        }
        if ks.key.eq_ignore_ascii_case("v") {
            if let Some(pasted) = read_paste(cx) {
                let clean = if buf.single_line {
                    pasted.replace("\r\n", " ").replace(['\r', '\n'], " ")
                } else {
                    pasted.replace("\r\n", "\n")
                };
                buf.replace_selection(value, &clean);
                return CommonKeyResult::Edited;
            }
            return CommonKeyResult::Moved;
        }
    }

    let shift = ks.modifiers.shift;
    let word = (ks.modifiers.control || ks.modifiers.alt) && !ks.modifiers.platform;
    let doc = ks.modifiers.control || ks.modifiers.platform;
    match ks.key.as_str() {
        "left" => {
            let next = if !shift && !word && buf.has_selection(value.len()) {
                buf.selection_range(value.len()).start
            } else if word {
                prev_word_boundary(value, buf.cursor)
            } else {
                prev_char_boundary(value, buf.cursor)
            };
            buf.move_to(next, value.len(), shift);
            CommonKeyResult::Moved
        }
        "right" => {
            let next = if !shift && !word && buf.has_selection(value.len()) {
                buf.selection_range(value.len()).end
            } else if word {
                next_word_boundary(value, buf.cursor)
            } else {
                next_char_boundary(value, buf.cursor)
            };
            buf.move_to(next, value.len(), shift);
            CommonKeyResult::Moved
        }
        "home" => {
            let target = if buf.single_line || doc {
                0
            } else {
                let cur = buf.cursor.min(value.len());
                value[..cur].rfind('\n').map_or(0, |i| i + 1)
            };
            buf.move_to(target, value.len(), shift);
            CommonKeyResult::Moved
        }
        "end" => {
            let target = if buf.single_line || doc {
                value.len()
            } else {
                let cur = buf.cursor.min(value.len());
                value[cur..].find('\n').map_or(value.len(), |i| cur + i)
            };
            buf.move_to(target, value.len(), shift);
            CommonKeyResult::Moved
        }
        "up" if !buf.single_line => {
            buf.move_vertical(value, false, shift);
            CommonKeyResult::Moved
        }
        "down" if !buf.single_line => {
            buf.move_vertical(value, true, shift);
            CommonKeyResult::Moved
        }
        "backspace" => {
            if buf.backspace(value, word) {
                CommonKeyResult::Edited
            } else {
                CommonKeyResult::Moved
            }
        }
        "delete" => {
            if buf.delete(value, word) {
                CommonKeyResult::Edited
            } else {
                CommonKeyResult::Moved
            }
        }
        _ => CommonKeyResult::NotHandled,
    }
}

fn caret_el(t: &crate::Theme) -> AnyElement {
    div()
        .w(px(1.5))
        .h(px(15.))
        .bg(t.foreground)
        .into_any_element()
}

fn render_line_segments(
    line_text: &str,
    line_start: usize,
    focused: bool,
    sel: Range<usize>,
    cursor: usize,
    password: bool,
    t: &crate::Theme,
) -> AnyElement {
    let line_end = line_start + line_text.len();
    let sel_bg = crate::alpha(t.ring, 0.35);
    let shown = if password {
        "*".repeat(line_text.chars().count())
    } else {
        line_text.to_string()
    };

    let map_offset = |byte_off: usize| -> usize {
        if !password {
            byte_off.min(shown.len())
        } else {
            line_text[..byte_off.min(line_text.len())].chars().count()
        }
    };

    let s_start = sel.start.clamp(line_start, line_end) - line_start;
    let s_end = sel.end.clamp(line_start, line_end) - line_start;
    let has_line_sel = focused && s_start < s_end;
    let caret_here = focused && cursor >= line_start && cursor <= line_end;
    let c_off = if caret_here {
        map_offset(cursor - line_start)
    } else {
        0
    };

    let mut row = div().flex().items_center().min_h(px(18.));
    if has_line_sel {
        let ms = map_offset(s_start);
        let me = map_offset(s_end);
        let before = &shown[..ms];
        let mid = &shown[ms..me];
        let after = &shown[me..];
        if !before.is_empty() {
            row = row.child(before.to_string());
        }
        if caret_here && c_off == ms {
            row = row.child(caret_el(t));
        }
        if !mid.is_empty() {
            row = row.child(div().bg(sel_bg).child(mid.to_string()));
        }
        if caret_here && c_off == me {
            row = row.child(caret_el(t));
        }
        if !after.is_empty() {
            row = row.child(after.to_string());
        }
    } else if caret_here {
        let before = &shown[..c_off];
        let after = &shown[c_off..];
        if !before.is_empty() {
            row = row.child(before.to_string());
        }
        row = row.child(caret_el(t));
        if !after.is_empty() {
            row = row.child(after.to_string());
        }
    } else if !shown.is_empty() {
        row = row.child(shown);
    }
    row.into_any_element()
}

pub struct TextInput {
    pub placeholder: SharedString,
    pub value: String,
    pub bare: bool,
    pub password: bool,
    buf: EditState,
    focus: FocusHandle,
}

impl TextInput {
    pub fn new(
        placeholder: impl Into<SharedString>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            placeholder: placeholder.into(),
            value: String::new(),
            bare: false,
            password: false,
            buf: EditState::new(true),
            focus: cx.focus_handle(),
        }
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn text(&self) -> &str {
        &self.value
    }

    pub fn set_value(&mut self, value: impl Into<String>, cx: &mut Context<Self>) {
        self.value = value.into();
        self.buf.reset_to_end(&self.value);
        cx.notify();
    }

    pub fn set_text(&mut self, value: impl Into<String>, cx: &mut Context<Self>) {
        self.set_value(value, cx);
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.set_value(String::new(), cx);
    }

    fn on_key_down(&mut self, ev: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let ks = &ev.keystroke;
        if ks.key == "enter" {
            cx.emit(Submitted(self.value.clone()));
            return;
        }
        match handle_common_key(&mut self.buf, &mut self.value, self.password, ks, cx) {
            CommonKeyResult::Moved => {
                cx.notify();
                return;
            }
            CommonKeyResult::Edited => {
                cx.emit(Changed(self.value.clone()));
                cx.notify();
                return;
            }
            CommonKeyResult::NotHandled => {}
        }
        if is_printable(ks)
            && let Some(ch) = &ks.key_char
        {
            self.buf.replace_selection(&mut self.value, ch);
            cx.emit(Changed(self.value.clone()));
            cx.notify();
        }
    }
}

impl EntityInputHandler for TextInput {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        if self.password {
            return None;
        }
        let br = utf16_range_to_byte_range(&self.value, range.clone());
        *adjusted_range = Some(range);
        Some(self.value[br].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(self.buf.selected_text_range(&self.value))
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.buf.marked_text_range(&self.value)
    }

    fn unmark_text(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        if self.buf.marked.take().is_some() {
            cx.emit(Changed(self.value.clone()));
            cx.notify();
        }
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.buf.commit_text(&mut self.value, range, text);
        cx.emit(Changed(self.value.clone()));
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        new_text: &str,
        new_selected_range: Option<Range<usize>>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.buf
            .mark_text(&mut self.value, range, new_text, new_selected_range);
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let pad_x = if self.bare { 0.0 } else { 10.0 };
        let (_, line_h_px, _) = self.buf.metrics.borrow().clone();
        let pad_y = if self.bare {
            0.0
        } else {
            ((f32::from(element_bounds.size.height) - f32::from(line_h_px)).max(0.0) * 0.5).max(4.0)
        };
        Some(self.buf.bounds_for_range(
            &self.value,
            self.password,
            range_utf16,
            element_bounds,
            pad_x,
            pad_y,
            0.0,
            window,
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let pad_x = if self.bare { 0.0 } else { 10.0 };
        let b = self.buf.byte_index_for_point(
            &self.value,
            self.password,
            point,
            pad_x,
            0.0,
            0.0,
            window,
        );
        Some(utf16_len(&self.value[..b]))
    }
}

impl EventEmitter<Submitted> for TextInput {}
impl EventEmitter<Changed> for TextInput {}

impl Focusable for TextInput {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = crate::Theme::of(cx);
        let focused = self.focus.is_focused(window);
        let entity = cx.entity();
        let focus = self.focus.clone();
        let bounds_cell = self.buf.bounds.clone();
        let metrics_cell = self.buf.metrics.clone();
        let ime = canvas(
            move |bounds, window, _| {
                bounds_cell.set(bounds);
                let style = window.text_style();
                let rem = window.rem_size();
                let font_size = style.font_size.to_pixels(rem);
                let line_h =
                    px(f32::from(style.line_height.to_pixels(font_size.into(), rem)).max(18.0));
                *metrics_cell.borrow_mut() = (font_size, line_h, style.font());
            },
            move |bounds, _, window, cx| {
                window.handle_input(&focus, ElementInputHandler::new(bounds, entity.clone()), cx);
            },
        )
        .absolute()
        .inset_0();
        let body = if self.value.is_empty() {
            let mut row = div().flex().items_center().text_color(t.muted_foreground);
            if focused {
                row = row.child(caret_el(&t));
            }
            row.child(self.placeholder.clone()).into_any_element()
        } else {
            render_line_segments(
                &self.value,
                0,
                focused,
                self.buf.selection_range(self.value.len()),
                self.buf.cursor,
                self.password,
                &t,
            )
        };
        let mut el = div()
            .relative()
            .track_focus(&self.focus)
            .w_full()
            .min_h(px(28.))
            .flex()
            .items_center()
            .text_size(px(13.))
            .text_color(t.foreground)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                    this.focus.focus(window);
                    this.buf.dragging = true;
                    let pad_x = if this.bare { 0.0 } else { 10.0 };
                    let idx = this.buf.byte_index_for_point(
                        &this.value,
                        this.password,
                        ev.position,
                        pad_x,
                        0.0,
                        0.0,
                        window,
                    );
                    this.buf.move_to(idx, this.value.len(), ev.modifiers.shift);
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, window, cx| {
                if this.buf.dragging && ev.pressed_button == Some(MouseButton::Left) {
                    let pad_x = if this.bare { 0.0 } else { 10.0 };
                    let idx = this.buf.byte_index_for_point(
                        &this.value,
                        this.password,
                        ev.position,
                        pad_x,
                        0.0,
                        0.0,
                        window,
                    );
                    this.buf.move_to(idx, this.value.len(), true);
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _: &MouseUpEvent, _, _| {
                    this.buf.dragging = false;
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _: &MouseUpEvent, _, _| {
                    this.buf.dragging = false;
                }),
            )
            .on_key_down(cx.listener(Self::on_key_down))
            .child(ime)
            .child(body);
        if !self.bare {
            el = el
                .px(px(10.))
                .py(px(4.))
                .rounded(px(6.))
                .bg(t.background)
                .border_1()
                .border_color(if focused { t.ring } else { t.input });
        }
        el
    }
}

pub struct Textarea {
    pub placeholder: SharedString,
    pub value: String,
    pub bare: bool,
    pub submit_on_enter: bool,
    pub min_height: Pixels,
    pub max_height: Option<Pixels>,
    buf: EditState,
    focus: FocusHandle,
    scroll: ScrollHandle,
}

impl Textarea {
    pub fn new(
        placeholder: impl Into<SharedString>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            placeholder: placeholder.into(),
            value: String::new(),
            bare: false,
            submit_on_enter: false,
            min_height: px(64.),
            max_height: None,
            buf: EditState::new(false),
            focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
        }
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn text(&self) -> &str {
        &self.value
    }

    pub fn set_value(&mut self, value: impl Into<String>, cx: &mut Context<Self>) {
        self.value = value.into();
        if self.max_height.is_some() {
            self.buf.reset_to_end(&self.value);
            self.scroll.scroll_to_bottom();
        } else {
            self.buf.reset_to_start();
        }
        cx.notify();
    }

    pub fn set_text(&mut self, value: impl Into<String>, cx: &mut Context<Self>) {
        self.set_value(value, cx);
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.set_value(String::new(), cx);
    }

    fn maybe_scroll_end(&self) {
        if self.buf.cursor >= self.value.len() {
            self.scroll.scroll_to_bottom();
        }
    }

    fn on_key_down(&mut self, ev: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let ks = &ev.keystroke;
        if ks.key == "enter" {
            if self.submit_on_enter && !ks.modifiers.shift {
                cx.emit(Submitted(self.value.clone()));
                return;
            }
            self.buf.replace_selection(&mut self.value, "\n");
            self.maybe_scroll_end();
            cx.emit(Changed(self.value.clone()));
            cx.notify();
            return;
        }
        match handle_common_key(&mut self.buf, &mut self.value, false, ks, cx) {
            CommonKeyResult::Moved => {
                cx.notify();
                return;
            }
            CommonKeyResult::Edited => {
                self.maybe_scroll_end();
                cx.emit(Changed(self.value.clone()));
                cx.notify();
                return;
            }
            CommonKeyResult::NotHandled => {}
        }
        if is_printable(ks)
            && let Some(ch) = &ks.key_char
        {
            self.buf.replace_selection(&mut self.value, ch);
            self.maybe_scroll_end();
            cx.emit(Changed(self.value.clone()));
            cx.notify();
        }
    }
}

impl EntityInputHandler for Textarea {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let br = utf16_range_to_byte_range(&self.value, range.clone());
        *adjusted_range = Some(range);
        Some(self.value[br].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(self.buf.selected_text_range(&self.value))
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.buf.marked_text_range(&self.value)
    }

    fn unmark_text(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        if self.buf.marked.take().is_some() {
            cx.emit(Changed(self.value.clone()));
            cx.notify();
        }
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.buf.commit_text(&mut self.value, range, text);
        self.maybe_scroll_end();
        cx.emit(Changed(self.value.clone()));
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        new_text: &str,
        new_selected_range: Option<Range<usize>>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.buf
            .mark_text(&mut self.value, range, new_text, new_selected_range);
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let (pad_x, pad_y) = if self.bare { (0.0, 0.0) } else { (10.0, 8.0) };
        let scroll_y = (-f32::from(self.scroll.offset().y)).max(0.0);
        Some(self.buf.bounds_for_range(
            &self.value,
            false,
            range_utf16,
            element_bounds,
            pad_x,
            pad_y,
            scroll_y,
            window,
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let (pad_x, pad_y) = if self.bare { (0.0, 0.0) } else { (10.0, 8.0) };
        let scroll_y = (-f32::from(self.scroll.offset().y)).max(0.0);
        let b = self.buf.byte_index_for_point(
            &self.value,
            false,
            point,
            pad_x,
            pad_y,
            scroll_y,
            window,
        );
        Some(utf16_len(&self.value[..b]))
    }
}

impl EventEmitter<Submitted> for Textarea {}
impl EventEmitter<Changed> for Textarea {}

impl Focusable for Textarea {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Textarea {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = crate::Theme::of(cx);
        let focused = self.focus.is_focused(window);
        let entity = cx.entity();
        let focus = self.focus.clone();
        let bounds_cell = self.buf.bounds.clone();
        let metrics_cell = self.buf.metrics.clone();
        let ime = canvas(
            move |bounds, window, _| {
                bounds_cell.set(bounds);
                let style = window.text_style();
                let rem = window.rem_size();
                let font_size = style.font_size.to_pixels(rem);
                let line_h =
                    px(f32::from(style.line_height.to_pixels(font_size.into(), rem)).max(18.0));
                *metrics_cell.borrow_mut() = (font_size, line_h, style.font());
            },
            move |bounds, _, window, cx| {
                window.handle_input(&focus, ElementInputHandler::new(bounds, entity.clone()), cx);
            },
        )
        .absolute()
        .inset_0();
        let body = if self.value.is_empty() {
            let mut row = div().flex().items_center().text_color(t.muted_foreground);
            if focused {
                row = row.child(caret_el(&t));
            }
            row.child(self.placeholder.clone()).into_any_element()
        } else {
            let sel = self.buf.selection_range(self.value.len());
            let mut lines_col = div().flex().flex_col().w_full();
            let mut offset = 0usize;
            for line in self.value.split('\n') {
                lines_col = lines_col.child(render_line_segments(
                    line,
                    offset,
                    focused,
                    sel.clone(),
                    self.buf.cursor,
                    false,
                    &t,
                ));
                offset += line.len() + 1;
            }
            lines_col.into_any_element()
        };
        let mut el = div()
            .id(("textarea-scroll", cx.entity_id()))
            .relative()
            .track_scroll(&self.scroll)
            .track_focus(&self.focus)
            .w_full()
            .min_h(self.min_height)
            .flex()
            .items_start()
            .text_size(px(13.))
            .text_color(t.foreground)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                    this.focus.focus(window);
                    this.buf.dragging = true;
                    let (pad_x, pad_y) = if this.bare { (0.0, 0.0) } else { (10.0, 8.0) };
                    let scroll_y = (-f32::from(this.scroll.offset().y)).max(0.0);
                    let idx = this.buf.byte_index_for_point(
                        &this.value,
                        false,
                        ev.position,
                        pad_x,
                        pad_y,
                        scroll_y,
                        window,
                    );
                    this.buf.move_to(idx, this.value.len(), ev.modifiers.shift);
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, window, cx| {
                if this.buf.dragging && ev.pressed_button == Some(MouseButton::Left) {
                    let (pad_x, pad_y) = if this.bare { (0.0, 0.0) } else { (10.0, 8.0) };
                    let scroll_y = (-f32::from(this.scroll.offset().y)).max(0.0);
                    let idx = this.buf.byte_index_for_point(
                        &this.value,
                        false,
                        ev.position,
                        pad_x,
                        pad_y,
                        scroll_y,
                        window,
                    );
                    this.buf.move_to(idx, this.value.len(), true);
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _: &MouseUpEvent, _, _| {
                    this.buf.dragging = false;
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _: &MouseUpEvent, _, _| {
                    this.buf.dragging = false;
                }),
            )
            .on_key_down(cx.listener(Self::on_key_down))
            .child(ime)
            .child(body);
        if let Some(max_h) = self.max_height {
            el = el.max_h(max_h).overflow_y_scroll();
        }
        if !self.bare {
            el = el
                .px(px(10.))
                .py(px(8.))
                .rounded(px(6.))
                .bg(t.background)
                .border_1()
                .border_color(if focused { t.ring } else { t.input });
        }
        el
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_replace_and_ime_marking() {
        let mut val = "hello world".to_string();
        let mut buf = EditState::new(false);
        buf.select_all(val.len());
        assert_eq!(buf.selection_range(val.len()), 0..11);

        buf.move_to(5, val.len(), false);
        buf.move_to(11, val.len(), true);
        assert_eq!(buf.selection_range(val.len()), 5..11);

        buf.mark_text(&mut val, None, "nihao", None);
        assert_eq!(val, "hellonihao");
        assert_eq!(buf.marked_text_range(&val), Some(5..10));

        buf.commit_text(&mut val, None, "你好");
        assert_eq!(val, "hello你好");
        assert_eq!(buf.marked_text_range(&val), None);
        assert!(buf.undo(&mut val));
        assert_eq!(val, "hello world");
        assert!(buf.redo(&mut val));
        assert_eq!(val, "hello你好");
    }

    #[test]
    fn vertical_movement_preserves_column() {
        let val = "abcd\nxy\n12345";
        let mut buf = EditState::new(false);
        buf.move_to(3, val.len(), false); // 'd' on line 1 (col 3)
        buf.move_vertical(val, true, false);
        assert_eq!(buf.cursor, 7); // end of "xy" (len 2)
        buf.move_vertical(val, true, false);
        assert_eq!(buf.cursor, 11); // col 3 on "12345"
        buf.move_vertical(val, false, false);
        assert_eq!(buf.cursor, 7);
    }
}
