use gpui::{
    App, ClickEvent, Global, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::{Duration, Instant};

const TOAST_TTL: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Warning,
    Error,
    Loading,
}

#[derive(Clone)]
pub struct ToastItem {
    pub id: u64,
    pub kind: ToastKind,
    pub title: SharedString,
    pub description: Option<SharedString>,
    pub action: Option<(SharedString, Rc<dyn Fn(&ClickEvent, &mut App)>)>,
    pub created_at: Instant,
}

#[derive(Default)]
struct ToastState {
    next_id: u64,
    items: VecDeque<ToastItem>,
}

impl Global for ToastState {}

pub fn init(cx: &mut App) {
    if cx.try_global::<ToastState>().is_none() {
        cx.set_global(ToastState::default());
    }
}

#[derive(Clone)]
pub struct Toast {
    kind: ToastKind,
    title: SharedString,
    description: Option<SharedString>,
    action: Option<(SharedString, Rc<dyn Fn(&ClickEvent, &mut App)>)>,
}

impl Toast {
    pub fn success(title: impl Into<SharedString>) -> Self {
        Self {
            kind: ToastKind::Success,
            title: title.into(),
            description: None,
            action: None,
        }
    }

    pub fn warning(title: impl Into<SharedString>) -> Self {
        Self {
            kind: ToastKind::Warning,
            title: title.into(),
            description: None,
            action: None,
        }
    }

    pub fn error(title: impl Into<SharedString>) -> Self {
        Self {
            kind: ToastKind::Error,
            title: title.into(),
            description: None,
            action: None,
        }
    }

    pub fn loading(title: impl Into<SharedString>) -> Self {
        Self {
            kind: ToastKind::Loading,
            title: title.into(),
            description: None,
            action: None,
        }
    }

    pub fn info(title: impl Into<SharedString>) -> Self {
        Self {
            kind: ToastKind::Info,
            title: title.into(),
            description: None,
            action: None,
        }
    }

    pub fn description(mut self, desc: impl Into<SharedString>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        f: impl Fn(&ClickEvent, &mut App) + 'static,
    ) -> Self {
        self.action = Some((label.into(), Rc::new(f)));
        self
    }

    pub fn show(self, cx: &mut App) -> u64 {
        init(cx);
        let state = cx.global_mut::<ToastState>();
        state.next_id += 1;
        let id = state.next_id;
        state.items.push_back(ToastItem {
            id,
            kind: self.kind,
            title: self.title,
            description: self.description,
            action: self.action,
            created_at: Instant::now(),
        });
        while state.items.len() > 5 {
            state.items.pop_front();
        }
        id
    }

    pub fn replace(self, id: u64, cx: &mut App) {
        init(cx);
        let state = cx.global_mut::<ToastState>();
        if let Some(existing) = state.items.iter_mut().find(|item| item.id == id) {
            existing.kind = self.kind;
            existing.title = self.title;
            existing.description = self.description;
            existing.action = self.action;
            existing.created_at = Instant::now();
            return;
        }
        let _ = self.show(cx);
    }
}

pub fn dismiss_toast(id: u64, cx: &mut App) {
    if cx.try_global::<ToastState>().is_some() {
        cx.global_mut::<ToastState>()
            .items
            .retain(|item| item.id != id);
    }
}

pub fn toaster(cx: &App) -> gpui::AnyElement {
    let now = Instant::now();
    let items: Vec<ToastItem> = cx
        .try_global::<ToastState>()
        .map(|s| {
            s.items
                .iter()
                .filter(|item| {
                    item.kind == ToastKind::Loading
                        || now.duration_since(item.created_at) < TOAST_TTL
                })
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    if items.is_empty() {
        return div().into_any_element();
    }
    let t = crate::Theme::of(cx);
    let mut stack = div()
        .absolute()
        .bottom(px(16.))
        .right(px(16.))
        .flex()
        .flex_col()
        .gap(px(8.))
        .w(px(320.));
    for item in items {
        let border = match item.kind {
            ToastKind::Error => t.destructive,
            _ => t.border,
        };
        let id = item.id;
        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .child(
                div()
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .child(item.title),
            )
            .child(
                div()
                    .id(("toast-close", id))
                    .px(px(4.))
                    .text_size(px(11.))
                    .text_color(t.muted_foreground)
                    .cursor_pointer()
                    .on_click(move |_, _, cx| dismiss_toast(id, cx))
                    .child("×"),
            );
        let mut card = div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .p(px(12.))
            .rounded(px(10.))
            .bg(t.card)
            .border_1()
            .border_color(border)
            .text_size(px(12.5))
            .text_color(t.card_foreground)
            .child(header);
        if let Some(desc) = item.description {
            card = card.child(
                div()
                    .text_size(px(11.5))
                    .text_color(t.muted_foreground)
                    .child(desc),
            );
        }
        if let Some((label, cb)) = item.action {
            card = card.child(
                div().flex().child(
                    div()
                        .id(("toast-act", id))
                        .mt(px(4.))
                        .px(px(8.))
                        .py(px(3.))
                        .rounded(px(5.))
                        .bg(t.secondary)
                        .text_size(px(11.5))
                        .text_color(t.secondary_foreground)
                        .cursor_pointer()
                        .on_click(move |ev, _, cx| cb(ev, cx))
                        .child(label),
                ),
            );
        }
        stack = stack.child(card);
    }
    stack.into_any_element()
}
