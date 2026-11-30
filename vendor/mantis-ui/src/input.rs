use gpui::{
    Context, EventEmitter, FocusHandle, Focusable, InteractiveElement, IntoElement, KeyDownEvent,
    MouseButton, MouseDownEvent, ParentElement, Pixels, Render, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px,
};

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

pub struct TextInput {
    pub placeholder: SharedString,
    pub value: String,
    pub bare: bool,
    pub password: bool,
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
        let paste = (ks.modifiers.control || ks.modifiers.platform)
            && !ks.modifiers.alt
            && ks.key.eq_ignore_ascii_case("v");
        if paste {
            if let Some(pasted) = read_paste(cx) {
                self.value.push_str(&pasted.replace(['\r', '\n'], ""));
                cx.emit(Changed(self.value.clone()));
                cx.notify();
            }
            return;
        }
        if ks.key == "enter" {
            cx.emit(Submitted(self.value.clone()));
            return;
        }
        if ks.key == "backspace" {
            if self.value.pop().is_some() {
                cx.emit(Changed(self.value.clone()));
                cx.notify();
            }
            return;
        }
        if is_printable(ks)
            && let Some(ch) = &ks.key_char
        {
            self.value.push_str(ch);
            cx.emit(Changed(self.value.clone()));
            cx.notify();
        }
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
        let mut el = div()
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
    focus: FocusHandle,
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
        let paste = (ks.modifiers.control || ks.modifiers.platform)
            && !ks.modifiers.alt
            && ks.key.eq_ignore_ascii_case("v");
        if paste {
            if let Some(pasted) = read_paste(cx) {
                self.value.push_str(&pasted.replace("\r\n", "\n"));
                cx.emit(Changed(self.value.clone()));
                cx.notify();
            }
            return;
        }
        if ks.key == "enter" {
            if self.submit_on_enter && !ks.modifiers.shift {
                cx.emit(Submitted(self.value.clone()));
                return;
            }
            self.value.push('\n');
            cx.emit(Changed(self.value.clone()));
            cx.notify();
            return;
        }
        if ks.key == "backspace" {
            if self.value.pop().is_some() {
                cx.emit(Changed(self.value.clone()));
                cx.notify();
            }
            return;
        }
        if is_printable(ks)
            && let Some(ch) = &ks.key_char
        {
            self.value.push_str(ch);
            cx.emit(Changed(self.value.clone()));
            cx.notify();
        }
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
        let mut el = div()
            .id("textarea-scroll")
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
