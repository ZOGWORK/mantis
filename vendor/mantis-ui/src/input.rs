use gpui::{
    Bounds, Context, ElementInputHandler, EntityInputHandler, EventEmitter, FocusHandle, Focusable,
    InteractiveElement, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, ParentElement,
    Pixels, Point, Render, ScrollHandle, SharedString, StatefulInteractiveElement, Styled,
    UTF16Selection, Window, canvas, div, px,
};
use std::ops::Range;

#[derive(Clone, Debug)]
pub struct Submitted(pub String);

#[derive(Clone, Debug)]
pub struct Changed(pub String);

fn read_paste(cx: &mut gpui::App) -> Option<String> {
    cx.read_from_clipboard().and_then(|item| item.text())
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

pub struct TextInput {
    pub placeholder: SharedString,
    pub value: String,
    pub bare: bool,
    pub password: bool,
    cursor: usize,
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
            cursor: 0,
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
        self.cursor = self.value.len();
        cx.notify();
    }

    pub fn set_text(&mut self, value: impl Into<String>, cx: &mut Context<Self>) {
        self.set_value(value, cx);
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.set_value(String::new(), cx);
    }

    fn insert_at_cursor(&mut self, text: &str) {
        let pos = self.cursor.min(self.value.len());
        self.value.insert_str(pos, text);
        self.cursor = pos + text.len();
    }

    fn on_key_down(&mut self, ev: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let ks = &ev.keystroke;
        let paste = (ks.modifiers.control || ks.modifiers.platform)
            && !ks.modifiers.alt
            && ks.key.eq_ignore_ascii_case("v");
        if paste {
            if let Some(pasted) = read_paste(cx) {
                let single_line = pasted.replace("\r\n", " ").replace(['\r', '\n'], " ");
                self.insert_at_cursor(&single_line);
                cx.emit(Changed(self.value.clone()));
                cx.notify();
            }
            return;
        }
        match ks.key.as_str() {
            "enter" => {
                cx.emit(Submitted(self.value.clone()));
                return;
            }
            "left" => {
                self.cursor = prev_char_boundary(&self.value, self.cursor);
                cx.notify();
                return;
            }
            "right" => {
                self.cursor = next_char_boundary(&self.value, self.cursor);
                cx.notify();
                return;
            }
            "home" => {
                self.cursor = 0;
                cx.notify();
                return;
            }
            "end" => {
                self.cursor = self.value.len();
                cx.notify();
                return;
            }
            "backspace" => {
                if self.cursor > 0 {
                    let prev = prev_char_boundary(&self.value, self.cursor);
                    self.value.drain(prev..self.cursor);
                    self.cursor = prev;
                    cx.emit(Changed(self.value.clone()));
                    cx.notify();
                }
                return;
            }
            "delete" => {
                if self.cursor < self.value.len() {
                    let next = next_char_boundary(&self.value, self.cursor);
                    self.value.drain(self.cursor..next);
                    cx.emit(Changed(self.value.clone()));
                    cx.notify();
                }
                return;
            }
            _ => {}
        }
        if is_printable(ks)
            && let Some(ch) = &ks.key_char
        {
            self.insert_at_cursor(ch);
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
        let pos = utf16_len(&self.value[..self.cursor.min(self.value.len())]);
        Some(UTF16Selection {
            range: pos..pos,
            reversed: false,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        None
    }

    fn unmark_text(&mut self, _window: &mut Window, _cx: &mut Context<Self>) {}

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let clean = text.replace("\r\n", " ").replace(['\r', '\n'], " ");
        if let Some(r) = range {
            let br = utf16_range_to_byte_range(&self.value, r);
            let start = br.start;
            self.value.replace_range(br, &clean);
            self.cursor = start + clean.len();
        } else {
            self.insert_at_cursor(&clean);
        }
        cx.emit(Changed(self.value.clone()));
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        new_text: &str,
        _new_selected_range: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.replace_text_in_range(range, new_text, window, cx);
    }

    fn bounds_for_range(
        &mut self,
        _range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(element_bounds)
    }

    fn character_index_for_point(
        &mut self,
        _point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        Some(utf16_len(&self.value[..self.cursor.min(self.value.len())]))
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
        let display: SharedString = if self.value.is_empty() {
            self.placeholder.clone()
        } else if self.password {
            "*".repeat(self.value.chars().count()).into()
        } else {
            self.value.clone().into()
        };
        let color = if self.value.is_empty() {
            t.muted_foreground
        } else {
            t.foreground
        };
        let entity = cx.entity();
        let focus = self.focus.clone();
        let ime = canvas(
            |_, _, _| {},
            move |bounds, _, window, cx| {
                window.handle_input(&focus, ElementInputHandler::new(bounds, entity.clone()), cx);
            },
        )
        .absolute()
        .inset_0();
        let mut el = div()
            .relative()
            .track_focus(&self.focus)
            .w_full()
            .min_h(px(28.))
            .flex()
            .items_center()
            .text_size(px(13.))
            .text_color(color)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _: &MouseDownEvent, window, _cx| {
                    this.focus.focus(window);
                }),
            )
            .on_key_down(cx.listener(Self::on_key_down))
            .child(ime)
            .child(display);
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
    cursor: usize,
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
            cursor: 0,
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
        self.cursor = self.value.len();
        self.scroll.scroll_to_bottom();
        cx.notify();
    }

    pub fn set_text(&mut self, value: impl Into<String>, cx: &mut Context<Self>) {
        self.set_value(value, cx);
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.set_value(String::new(), cx);
    }

    fn insert_at_cursor(&mut self, text: &str) {
        let pos = self.cursor.min(self.value.len());
        self.value.insert_str(pos, text);
        self.cursor = pos + text.len();
    }

    fn on_key_down(&mut self, ev: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let ks = &ev.keystroke;
        let paste = (ks.modifiers.control || ks.modifiers.platform)
            && !ks.modifiers.alt
            && ks.key.eq_ignore_ascii_case("v");
        if paste {
            if let Some(pasted) = read_paste(cx) {
                self.insert_at_cursor(&pasted.replace("\r\n", "\n"));
                self.scroll.scroll_to_bottom();
                cx.emit(Changed(self.value.clone()));
                cx.notify();
            }
            return;
        }
        match ks.key.as_str() {
            "enter" => {
                if self.submit_on_enter && !ks.modifiers.shift {
                    cx.emit(Submitted(self.value.clone()));
                    return;
                }
                self.insert_at_cursor("\n");
                self.scroll.scroll_to_bottom();
                cx.emit(Changed(self.value.clone()));
                cx.notify();
                return;
            }
            "left" => {
                self.cursor = prev_char_boundary(&self.value, self.cursor);
                cx.notify();
                return;
            }
            "right" => {
                self.cursor = next_char_boundary(&self.value, self.cursor);
                cx.notify();
                return;
            }
            "home" => {
                self.cursor = 0;
                cx.notify();
                return;
            }
            "end" => {
                self.cursor = self.value.len();
                cx.notify();
                return;
            }
            "backspace" => {
                if self.cursor > 0 {
                    let prev = prev_char_boundary(&self.value, self.cursor);
                    self.value.drain(prev..self.cursor);
                    self.cursor = prev;
                    self.scroll.scroll_to_bottom();
                    cx.emit(Changed(self.value.clone()));
                    cx.notify();
                }
                return;
            }
            "delete" => {
                if self.cursor < self.value.len() {
                    let next = next_char_boundary(&self.value, self.cursor);
                    self.value.drain(self.cursor..next);
                    cx.emit(Changed(self.value.clone()));
                    cx.notify();
                }
                return;
            }
            _ => {}
        }
        if is_printable(ks)
            && let Some(ch) = &ks.key_char
        {
            self.insert_at_cursor(ch);
            self.scroll.scroll_to_bottom();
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
        let pos = utf16_len(&self.value[..self.cursor.min(self.value.len())]);
        Some(UTF16Selection {
            range: pos..pos,
            reversed: false,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        None
    }

    fn unmark_text(&mut self, _window: &mut Window, _cx: &mut Context<Self>) {}

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let clean = text.replace("\r\n", "\n");
        if let Some(r) = range {
            let br = utf16_range_to_byte_range(&self.value, r);
            let start = br.start;
            self.value.replace_range(br, &clean);
            self.cursor = start + clean.len();
        } else {
            self.insert_at_cursor(&clean);
        }
        self.scroll.scroll_to_bottom();
        cx.emit(Changed(self.value.clone()));
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        new_text: &str,
        _new_selected_range: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.replace_text_in_range(range, new_text, window, cx);
    }

    fn bounds_for_range(
        &mut self,
        _range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(element_bounds)
    }

    fn character_index_for_point(
        &mut self,
        _point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        Some(utf16_len(&self.value[..self.cursor.min(self.value.len())]))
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
        let display: SharedString = if self.value.is_empty() {
            self.placeholder.clone()
        } else {
            self.value.clone().into()
        };
        let color = if self.value.is_empty() {
            t.muted_foreground
        } else {
            t.foreground
        };
        let entity = cx.entity();
        let focus = self.focus.clone();
        let ime = canvas(
            |_, _, _| {},
            move |bounds, _, window, cx| {
                window.handle_input(&focus, ElementInputHandler::new(bounds, entity.clone()), cx);
            },
        )
        .absolute()
        .inset_0();
        let mut el = div()
            .id("textarea-scroll")
            .relative()
            .track_scroll(&self.scroll)
            .track_focus(&self.focus)
            .w_full()
            .min_h(self.min_height)
            .flex()
            .items_start()
            .text_size(px(13.))
            .text_color(color)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _: &MouseDownEvent, window, _cx| {
                    this.focus.focus(window);
                }),
            )
            .on_key_down(cx.listener(Self::on_key_down))
            .child(ime)
            .child(display);
        if let Some(max_h) = self.max_height {
            el = el.max_h(max_h).overflow_y_scroll();
        }
        if !self.bare {
            el = el
                .px(px(10.))
                .py(px(8.))
                .rounded(px(8.))
                .bg(t.background)
                .border_1()
                .border_color(if focused { t.ring } else { t.input });
        }
        el
    }
}
