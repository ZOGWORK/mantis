use gpui::{
    Animation, AnimationExt as _, AnyElement, AnyView, App, AppContext, ClickEvent, ElementId,
    FontWeight, Hsla, InteractiveElement, IntoElement, ParentElement, Pixels, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px, svg,
};
use std::rc::Rc;

// ---------------------------------------------------------------------------
// Tooltip
// ---------------------------------------------------------------------------

pub fn tooltip(
    text: impl Into<SharedString>,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text = text.into();
    move |_window, cx| {
        let text = text.clone();
        cx.new(move |_cx| TooltipView { text: text.clone() }).into()
    }
}

struct TooltipView {
    text: SharedString,
}

impl gpui::Render for TooltipView {
    fn render(&mut self, _window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let t = crate::Theme::of(cx);
        div()
            .px(px(8.))
            .py(px(4.))
            .rounded(px(6.))
            .bg(t.popover)
            .border_1()
            .border_color(t.border)
            .text_size(px(11.5))
            .text_color(t.popover_foreground)
            .child(self.text.clone())
    }
}

// ---------------------------------------------------------------------------
// Icon & Wordmark & ChatText
// ---------------------------------------------------------------------------

#[derive(IntoElement)]
pub struct Icon {
    name: SharedString,
    size: Pixels,
    color: Option<Hsla>,
}

impl Icon {
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            size: px(16.),
            color: None,
        }
    }

    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

impl RenderOnce for Icon {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self
            .color
            .unwrap_or_else(|| crate::Theme::of(cx).foreground);
        svg()
            .path(format!("icons/{}.svg", self.name))
            .size(self.size)
            .text_color(color)
    }
}

#[derive(IntoElement)]
pub struct Wordmark {
    size: Pixels,
}

impl Wordmark {
    pub fn new(size: Pixels) -> Self {
        Self { size }
    }
}

impl Default for Wordmark {
    fn default() -> Self {
        Self::new(px(15.))
    }
}

impl RenderOnce for Wordmark {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = crate::Theme::of(cx);
        div()
            .text_size(self.size)
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(t.foreground)
            .child("Mantis")
    }
}

#[derive(IntoElement)]
pub struct ChatText {
    text: SharedString,
    truncate: bool,
}

impl ChatText {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            truncate: false,
        }
    }

    pub fn truncate(mut self) -> Self {
        self.truncate = true;
        self
    }
}

impl RenderOnce for ChatText {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        if self.truncate {
            div()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .child(gpui::StyledText::new(self.text))
                .into_any_element()
        } else {
            gpui::StyledText::new(self.text).into_any_element()
        }
    }
}

// ---------------------------------------------------------------------------
// Button, ButtonGroup, GroupButton, Toggle
// ---------------------------------------------------------------------------

#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    #[default]
    Default,
    Primary,
    Secondary,
    Outline,
    Ghost,
    Destructive,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub enum ButtonSize {
    Xs,
    Sm,
    #[default]
    Md,
    Lg,
    Icon,
    IconXs,
    IconSm,
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    variant: ButtonVariant,
    size: ButtonSize,
    icon_start: Option<SharedString>,
    icon_end: Option<SharedString>,
    disabled: bool,
    tooltip_text: Option<SharedString>,
    on_click: Option<ClickHandler>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            variant: ButtonVariant::Default,
            size: ButtonSize::Md,
            icon_start: None,
            icon_end: None,
            disabled: false,
            tooltip_text: None,
            on_click: None,
        }
    }

    pub fn icon(id: impl Into<ElementId>, icon: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: SharedString::default(),
            variant: ButtonVariant::Ghost,
            size: ButtonSize::Icon,
            icon_start: Some(icon.into()),
            icon_end: None,
            disabled: false,
            tooltip_text: None,
            on_click: None,
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn icon_start(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon_start = Some(icon.into());
        self
    }

    pub fn icon_end(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon_end = Some(icon.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip_text = Some(text.into());
        self
    }

    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }
}

fn button_style(
    variant: ButtonVariant,
    size: ButtonSize,
    t: &crate::Theme,
) -> (gpui::Hsla, gpui::Hsla, gpui::Hsla, Pixels, Pixels, Pixels) {
    let (bg, fg, border) = match variant {
        ButtonVariant::Default | ButtonVariant::Primary => {
            (t.primary, t.primary_foreground, t.primary)
        }
        ButtonVariant::Secondary => (t.secondary, t.secondary_foreground, t.secondary),
        ButtonVariant::Outline => (crate::alpha(t.background, 0.), t.foreground, t.border),
        ButtonVariant::Ghost => (
            crate::alpha(t.background, 0.),
            t.foreground,
            crate::alpha(t.border, 0.),
        ),
        ButtonVariant::Destructive => (t.destructive, t.destructive_foreground, t.destructive),
    };
    let (h, px_pad, text_sz) = match size {
        ButtonSize::Xs => (px(22.), px(7.), px(11.)),
        ButtonSize::Sm => (px(26.), px(10.), px(12.)),
        ButtonSize::Md => (px(32.), px(12.), px(13.)),
        ButtonSize::Lg => (px(38.), px(16.), px(14.)),
        ButtonSize::Icon => (px(28.), px(6.), px(13.)),
        ButtonSize::IconXs => (px(20.), px(4.), px(11.)),
        ButtonSize::IconSm => (px(24.), px(5.), px(12.)),
    };
    (bg, fg, border, h, px_pad, text_sz)
}

impl RenderOnce for Button {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = crate::Theme::of(cx);
        let (bg, fg, border, h, px_pad, text_sz) = button_style(self.variant, self.size, &t);
        let mut el = div()
            .id(self.id)
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .h(h)
            .px(px_pad)
            .rounded(px(7.))
            .bg(bg)
            .border_1()
            .border_color(border)
            .text_size(text_sz)
            .font_weight(FontWeight::MEDIUM)
            .text_color(fg)
            .when(!self.disabled, |d| {
                d.cursor_pointer().hover(|s| s.opacity(0.88))
            })
            .when(self.disabled, |d| d.opacity(0.45));

        if let Some(icon) = self.icon_start {
            el = el.child(Icon::new(icon).size(px(14.)).color(fg));
        }
        if !self.label.is_empty() {
            el = el.child(self.label);
        }
        if let Some(icon) = self.icon_end {
            el = el.child(Icon::new(icon).size(px(14.)).color(fg));
        }
        if let Some(tip) = self.tooltip_text {
            el = el.tooltip(tooltip(tip));
        }
        if let Some(cb) = self.on_click
            && !self.disabled
        {
            el = el.on_click(move |ev, window, cx| cb(ev, window, cx));
        }
        el
    }
}

#[derive(IntoElement)]
pub struct GroupButton {
    id: ElementId,
    label: SharedString,
    icon: Option<SharedString>,
    size: ButtonSize,
    variant: ButtonVariant,
    active: bool,
    on_click: Option<ClickHandler>,
}

impl GroupButton {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            size: ButtonSize::Sm,
            variant: ButtonVariant::Ghost,
            active: false,
            on_click: None,
        }
    }

    pub fn icon(id: impl Into<ElementId>, icon: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: SharedString::default(),
            icon: Some(icon.into()),
            size: ButtonSize::IconSm,
            variant: ButtonVariant::Ghost,
            active: false,
            on_click: None,
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for GroupButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = crate::Theme::of(cx);
        let (mut bg, mut fg, mut border, h, px_pad, text_sz) =
            button_style(self.variant, self.size, &t);
        if self.active {
            bg = t.accent;
            fg = t.accent_foreground;
            border = t.accent;
        } else if matches!(self.variant, ButtonVariant::Ghost) {
            fg = t.muted_foreground;
        }
        let icon_sz = px(f32::from(text_sz) + 1.0);
        let mut el = div()
            .id(self.id)
            .flex()
            .items_center()
            .justify_center()
            .gap(px(4.))
            .h(h)
            .px(px_pad)
            .rounded(px(5.))
            .border_1()
            .border_color(border)
            .text_size(text_sz)
            .cursor_pointer()
            .bg(bg)
            .text_color(fg);
        if let Some(icon) = self.icon {
            el = el.child(Icon::new(icon).size(icon_sz).color(fg));
        }
        if !self.label.is_empty() {
            el = el.child(self.label);
        }
        if let Some(cb) = self.on_click {
            el = el.on_click(move |ev, window, cx| cb(ev, window, cx));
        }
        el
    }
}

#[derive(IntoElement)]
pub struct ButtonGroup {
    children: Vec<AnyElement>,
}

impl ButtonGroup {
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
        }
    }

    pub fn button(mut self, btn: GroupButton) -> Self {
        self.children.push(btn.into_any_element());
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl Default for ButtonGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for ButtonGroup {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = crate::Theme::of(cx);
        div()
            .flex()
            .items_center()
            .gap(px(2.))
            .p(px(2.))
            .rounded(px(7.))
            .bg(t.muted)
            .border_1()
            .border_color(t.border)
            .children(self.children)
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub enum ToggleSize {
    Sm,
    #[default]
    Md,
}

#[derive(IntoElement)]
pub struct Toggle {
    id: ElementId,
    pressed: bool,
    size: ToggleSize,
    icon: Option<SharedString>,
    label: Option<SharedString>,
    on_change: Option<Rc<dyn Fn(bool, &mut Window, &mut App)>>,
}

impl Toggle {
    pub fn new(id: impl Into<ElementId>, pressed: bool) -> Self {
        Self {
            id: id.into(),
            pressed,
            size: ToggleSize::Md,
            icon: None,
            label: None,
            on_change: None,
        }
    }

    pub fn icon_only(id: impl Into<ElementId>, icon: impl AsRef<str>, pressed: bool) -> Self {
        Self {
            id: id.into(),
            pressed,
            size: ToggleSize::Md,
            icon: Some(icon.as_ref().to_string().into()),
            label: None,
            on_change: None,
        }
    }

    pub fn size(mut self, size: ToggleSize) -> Self {
        self.size = size;
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn on_change(mut self, f: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Toggle {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = crate::Theme::of(cx);
        let h = match self.size {
            ToggleSize::Sm => px(26.),
            ToggleSize::Md => px(32.),
        };
        let next = !self.pressed;
        let fg = if self.pressed {
            t.primary
        } else {
            t.foreground
        };
        let mut el = div()
            .id(self.id)
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .h(h)
            .px(px(8.))
            .rounded(px(6.))
            .cursor_pointer()
            .border_1()
            .border_color(if self.pressed { t.primary } else { t.border })
            .bg(if self.pressed {
                crate::alpha(t.primary, 0.14)
            } else {
                t.background
            })
            .text_color(fg);
        if let Some(icon) = self.icon {
            el = el.child(Icon::new(icon).size(px(14.)).color(fg));
        }
        if let Some(label) = self.label {
            el = el.text_size(px(12.)).child(label);
        }
        if let Some(cb) = self.on_change {
            el = el.on_click(move |_, window, cx| cb(next, window, cx));
        }
        el
    }
}

// ---------------------------------------------------------------------------
// Badge, Card, Empty, Alert
// ---------------------------------------------------------------------------

#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub enum BadgeVariant {
    #[default]
    Default,
    Secondary,
    Destructive,
    Outline,
}

#[derive(IntoElement)]
pub struct Badge {
    label: SharedString,
    variant: BadgeVariant,
    icon: Option<SharedString>,
    spinner: Option<SharedString>,
}

impl Badge {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            variant: BadgeVariant::Default,
            icon: None,
            spinner: None,
        }
    }

    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn spinner(mut self, id: impl Into<SharedString>) -> Self {
        self.spinner = Some(id.into());
        self
    }
}

impl RenderOnce for Badge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = crate::Theme::of(cx);
        let (bg, fg, border) = match self.variant {
            BadgeVariant::Default => (t.primary, t.primary_foreground, t.primary),
            BadgeVariant::Secondary => (t.secondary, t.secondary_foreground, t.secondary),
            BadgeVariant::Destructive => (t.destructive, t.destructive_foreground, t.destructive),
            BadgeVariant::Outline => (crate::alpha(t.background, 0.), t.foreground, t.border),
        };
        let mut el = div()
            .flex()
            .items_center()
            .gap(px(4.))
            .h(px(20.))
            .px(px(7.))
            .rounded(px(999.))
            .bg(bg)
            .border_1()
            .border_color(border)
            .text_size(px(11.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(fg);
        if let Some(icon) = self.icon {
            el = el.child(Icon::new(icon).size(px(11.)).color(fg));
        } else if let Some(sid) = self.spinner {
            let dot = div().size(px(6.)).rounded(px(3.)).bg(fg).with_animation(
                sid,
                Animation::new(std::time::Duration::from_millis(900)).repeat(),
                |d, delta| {
                    let pulse = 0.35 + 0.65 * (1.0 - (delta * 2.0 - 1.0).abs());
                    d.opacity(pulse)
                },
            );
            el = el.child(dot);
        }
        el.child(self.label)
    }
}

#[derive(IntoElement)]
pub struct CardHeader {
    title: SharedString,
    description: Option<SharedString>,
    small: bool,
}

impl CardHeader {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            small: false,
        }
    }

    pub fn description(mut self, desc: impl Into<SharedString>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }
}

impl RenderOnce for CardHeader {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = crate::Theme::of(cx);
        let mut el = div().flex().flex_col().gap(px(2.)).child(
            div()
                .text_size(if self.small { px(12.5) } else { px(14.) })
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.card_foreground)
                .child(self.title),
        );
        if let Some(desc) = self.description {
            el = el.child(
                div()
                    .text_size(px(11.5))
                    .text_color(t.muted_foreground)
                    .child(desc),
            );
        }
        el
    }
}

#[derive(IntoElement)]
pub struct Card {
    header: Option<CardHeader>,
    children: Vec<AnyElement>,
    small: bool,
}

impl Card {
    pub fn new() -> Self {
        Self {
            header: None,
            children: Vec::new(),
            small: false,
        }
    }

    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }

    pub fn header(mut self, header: CardHeader) -> Self {
        self.header = Some(header);
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.children.push(content.into_any_element());
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl Default for Card {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for Card {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = crate::Theme::of(cx);
        let pad = if self.small { px(10.) } else { px(14.) };
        let mut el = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .p(pad)
            .rounded(px(10.))
            .bg(t.card)
            .border_1()
            .border_color(t.border);
        if let Some(h) = self.header {
            el = el.child(h);
        }
        el.children(self.children)
    }
}

#[derive(IntoElement)]
pub struct Empty {
    title: SharedString,
    description: Option<SharedString>,
    icon: Option<SharedString>,
}

impl Empty {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            icon: None,
        }
    }

    pub fn description(mut self, desc: impl Into<SharedString>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }
}

impl RenderOnce for Empty {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = crate::Theme::of(cx);
        let mut el = div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .p(px(24.))
            .text_color(t.muted_foreground);
        if let Some(icon) = self.icon {
            el = el.child(Icon::new(icon).size(px(20.)).color(t.muted_foreground));
        }
        el = el.child(
            div()
                .text_size(px(13.))
                .text_color(t.foreground)
                .child(self.title),
        );
        if let Some(desc) = self.description {
            el = el.child(
                div()
                    .text_size(px(12.))
                    .text_color(t.muted_foreground)
                    .child(desc),
            );
        }
        el
    }
}

#[derive(IntoElement)]
pub struct Alert {
    title: SharedString,
    description: Option<SharedString>,
    destructive: bool,
}

impl Alert {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            destructive: false,
        }
    }

    pub fn description(mut self, desc: impl Into<SharedString>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }
}

impl RenderOnce for Alert {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = crate::Theme::of(cx);
        let border = if self.destructive {
            t.destructive
        } else {
            t.border
        };
        let fg = if self.destructive {
            t.destructive
        } else {
            t.foreground
        };
        let mut el = div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .p(px(10.))
            .rounded(px(8.))
            .border_1()
            .border_color(border)
            .bg(if self.destructive {
                crate::alpha(t.destructive, 0.08)
            } else {
                t.card
            })
            .child(
                div()
                    .text_size(px(12.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(fg)
                    .child(self.title),
            );
        if let Some(desc) = self.description {
            el = el.child(
                div()
                    .text_size(px(12.))
                    .text_color(t.muted_foreground)
                    .child(desc),
            );
        }
        el
    }
}

// ---------------------------------------------------------------------------
// Dialog, AlertDialog, Field, FieldGroup
// ---------------------------------------------------------------------------

#[derive(IntoElement)]
pub struct Field {
    label: Option<SharedString>,
    description: Option<SharedString>,
    control: Option<AnyElement>,
}

impl Field {
    pub fn new() -> Self {
        Self {
            label: None,
            description: None,
            control: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn description(mut self, desc: impl Into<SharedString>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn control(mut self, control: impl IntoElement) -> Self {
        self.control = Some(control.into_any_element());
        self
    }
}

impl Default for Field {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for Field {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = crate::Theme::of(cx);
        let mut el = div().flex().flex_col().gap(px(4.));
        if let Some(label) = self.label {
            el = el.child(
                div()
                    .text_size(px(12.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(t.foreground)
                    .child(label),
            );
        }
        if let Some(control) = self.control {
            el = el.child(control);
        }
        if let Some(desc) = self.description {
            el = el.child(
                div()
                    .text_size(px(11.5))
                    .text_color(t.muted_foreground)
                    .child(desc),
            );
        }
        el
    }
}

#[derive(IntoElement)]
pub struct FieldGroup {
    gap_px: Pixels,
    children: Vec<AnyElement>,
}

impl FieldGroup {
    pub fn new() -> Self {
        Self {
            gap_px: px(12.),
            children: Vec::new(),
        }
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap_px = px(gap);
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl Default for FieldGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for FieldGroup {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(self.gap_px)
            .children(self.children)
    }
}

#[derive(IntoElement)]
pub struct Dialog {
    id: ElementId,
    open: bool,
    width_px: Pixels,
    title: Option<SharedString>,
    description: Option<SharedString>,
    children: Vec<AnyElement>,
    footer: Vec<AnyElement>,
    on_close: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
}

impl Dialog {
    pub fn new(id: impl Into<ElementId>, open: bool) -> Self {
        Self {
            id: id.into(),
            open,
            width_px: px(460.),
            title: None,
            description: None,
            children: Vec::new(),
            footer: Vec::new(),
            on_close: None,
        }
    }

    pub fn width(mut self, w: Pixels) -> Self {
        self.width_px = w;
        self
    }

    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, desc: impl Into<SharedString>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn body(mut self, body: impl IntoElement) -> Self {
        self.children.push(body.into_any_element());
        self
    }

    pub fn child(mut self, body: impl IntoElement) -> Self {
        self.children.push(body.into_any_element());
        self
    }

    pub fn footer(mut self, item: impl IntoElement) -> Self {
        self.footer.push(item.into_any_element());
        self
    }
}

impl RenderOnce for Dialog {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        if !self.open {
            return div().id(self.id).into_any_element();
        }
        let t = crate::Theme::of(cx);
        let mut card = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w(self.width_px)
            .p(px(20.))
            .rounded(px(12.))
            .bg(t.card)
            .border_1()
            .border_color(t.border);
        if let Some(title) = self.title {
            card = card.child(
                div()
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.card_foreground)
                    .child(title),
            );
        }
        if let Some(desc) = self.description {
            card = card.child(
                div()
                    .text_size(px(12.5))
                    .text_color(t.muted_foreground)
                    .child(desc),
            );
        }
        if !self.children.is_empty() {
            card = card.children(self.children);
        }
        if !self.footer.is_empty() {
            card = card.child(div().flex().justify_end().gap(px(8.)).children(self.footer));
        }
        if let Some(on_close) = self.on_close {
            card = card.on_mouse_down_out(move |_, window, cx| on_close(window, cx));
        }
        div()
            .id(self.id)
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .bg(gpui::hsla(0., 0., 0., 0.55))
            .child(card)
            .into_any_element()
    }
}

pub fn alert_dialog_action(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    Button::new(id, label).variant(ButtonVariant::Destructive)
}

pub fn alert_dialog_cancel(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    Button::new(id, label).variant(ButtonVariant::Outline)
}

#[derive(IntoElement)]
pub struct AlertDialog {
    id: ElementId,
    open: bool,
    title: Option<SharedString>,
    description: Option<SharedString>,
    actions: Vec<AnyElement>,
}

impl AlertDialog {
    pub fn new(id: impl Into<ElementId>, open: bool) -> Self {
        Self {
            id: id.into(),
            open,
            title: None,
            description: None,
            actions: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, desc: impl Into<SharedString>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn footer(mut self, item: impl IntoElement) -> Self {
        self.actions.push(item.into_any_element());
        self
    }

    pub fn action(mut self, item: impl IntoElement) -> Self {
        self.actions.push(item.into_any_element());
        self
    }

    pub fn cancel(mut self, item: impl IntoElement) -> Self {
        self.actions.push(item.into_any_element());
        self
    }
}

impl RenderOnce for AlertDialog {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        if !self.open {
            return div().id(self.id).into_any_element();
        }
        let t = crate::Theme::of(cx);
        let mut card = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w(px(400.))
            .p(px(20.))
            .rounded(px(12.))
            .bg(t.card)
            .border_1()
            .border_color(t.border);
        if let Some(title) = self.title {
            card = card.child(
                div()
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.card_foreground)
                    .child(title),
            );
        }
        if let Some(desc) = self.description {
            card = card.child(
                div()
                    .text_size(px(12.5))
                    .text_color(t.muted_foreground)
                    .child(desc),
            );
        }
        if !self.actions.is_empty() {
            card = card.child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.))
                    .children(self.actions),
            );
        }
        div()
            .id(self.id)
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .bg(gpui::hsla(0., 0., 0., 0.55))
            .child(card)
            .into_any_element()
    }
}

// ---------------------------------------------------------------------------
// Slider, Switch, Tabs
// ---------------------------------------------------------------------------

#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    disabled: bool,
    on_change: Option<Rc<dyn Fn(f32, &mut Window, &mut App)>>,
}

impl Slider {
    pub fn new(id: impl Into<ElementId>, value: f32) -> Self {
        Self {
            id: id.into(),
            value,
            min: 0.0,
            max: 1.0,
            step: 0.0,
            disabled: false,
            on_change: None,
        }
    }

    pub fn min(mut self, min: f32) -> Self {
        self.min = min;
        self
    }

    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }

    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, f: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

fn slider_value(b: gpui::Bounds<Pixels>, x: Pixels, min: f32, max: f32, step: f32) -> f32 {
    let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
    let w = f32::from(b.size.width).max(1.0);
    let rel = ((f32::from(x) - f32::from(b.origin.x)) / w).clamp(0.0, 1.0);
    if rel <= 0.0 {
        return min;
    }
    if rel >= 1.0 {
        return max;
    }
    let mut val = min + rel * (max - min);
    if step > 0.0 {
        let dir = if max >= min { 1.0 } else { -1.0 };
        val = min + ((val - min).abs() / step).round() * step * dir;
    }
    val.clamp(lo, hi)
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = crate::Theme::of(cx);
        let raw_span = self.max - self.min;
        let frac = if raw_span.abs() < 0.0001 {
            0.0
        } else {
            ((self.value - self.min) / raw_span).clamp(0.0, 1.0)
        };
        let bounds_state = window.use_keyed_state(crate::key(&self.id, "bounds"), cx, |_, _| {
            gpui::Bounds::<Pixels>::default()
        });
        let drag_state = window.use_keyed_state(crate::key(&self.id, "drag"), cx, |_, _| false);
        let bounds_for_canvas = bounds_state.clone();
        let measure = gpui::canvas(
            move |bounds, _window, cx| {
                bounds_for_canvas.update(cx, |b, _| *b = bounds);
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();
        let mut el = div()
            .id(self.id)
            .relative()
            .flex()
            .items_center()
            .w_full()
            .h(px(18.))
            .when(!self.disabled, |d| d.cursor_pointer())
            .when(self.disabled, |d| d.opacity(0.5))
            .child(measure)
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(4.))
                    .rounded(px(2.))
                    .bg(t.muted)
                    .child(
                        div()
                            .h_full()
                            .w(gpui::relative(frac))
                            .rounded(px(2.))
                            .bg(t.primary),
                    ),
            )
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .child(div().w(gpui::relative(frac)))
                    .child(
                        div()
                            .ml(px(-6.))
                            .size(px(12.))
                            .rounded(px(6.))
                            .bg(t.primary_foreground)
                            .border_2()
                            .border_color(t.primary),
                    ),
            );
        if !self.disabled
            && let Some(cb) = self.on_change
        {
            let (min, max, step) = (self.min, self.max, self.step);
            let drag_down = drag_state.clone();
            let drag_move = drag_state.clone();
            let drag_up = drag_state.clone();
            let drag_out = drag_state;
            let bounds_move = bounds_state.clone();
            let cb_move = cb.clone();
            let compute =
                move |x: Pixels, cx: &App| slider_value(*bounds_state.read(cx), x, min, max, step);
            let compute_move =
                move |x: Pixels, cx: &App| slider_value(*bounds_move.read(cx), x, min, max, step);
            el = el
                .on_mouse_down(gpui::MouseButton::Left, move |ev, window, cx| {
                    drag_down.update(cx, |d, _| *d = true);
                    let val = compute(ev.position.x, cx);
                    cb(val, window, cx);
                })
                .on_mouse_move(move |ev, window, cx| {
                    if *drag_move.read(cx) && ev.pressed_button == Some(gpui::MouseButton::Left) {
                        let val = compute_move(ev.position.x, cx);
                        cb_move(val, window, cx);
                    }
                })
                .on_mouse_up(gpui::MouseButton::Left, move |_, _, cx| {
                    drag_up.update(cx, |d, _| *d = false);
                })
                .on_mouse_up_out(gpui::MouseButton::Left, move |_, _, cx| {
                    drag_out.update(cx, |d, _| *d = false);
                });
        }
        el
    }
}

#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    checked: bool,
    on_change: Option<Rc<dyn Fn(bool, &mut Window, &mut App)>>,
}

impl Switch {
    pub fn new(id: impl Into<ElementId>, checked: bool) -> Self {
        Self {
            id: id.into(),
            checked,
            on_change: None,
        }
    }

    pub fn on_change(mut self, f: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Switch {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = crate::Theme::of(cx);
        let next = !self.checked;
        let mut el = div()
            .id(self.id)
            .flex()
            .items_center()
            .w(px(34.))
            .h(px(18.))
            .p(px(2.))
            .rounded(px(9.))
            .cursor_pointer()
            .bg(if self.checked { t.primary } else { t.muted })
            .justify_end()
            .when(!self.checked, |d| d.justify_start())
            .child(div().size(px(14.)).rounded(px(7.)).bg(t.primary_foreground));
        if let Some(cb) = self.on_change {
            el = el.on_click(move |_, window, cx| cb(next, window, cx));
        }
        el
    }
}

#[derive(IntoElement)]
pub struct Tabs {
    id: ElementId,
    items: Vec<SharedString>,
    selected: usize,
    on_change: Option<Rc<dyn Fn(usize, &mut Window, &mut App)>>,
}

impl Tabs {
    pub fn new(
        id: impl Into<ElementId>,
        items: impl IntoIterator<Item = impl Into<SharedString>>,
        selected: usize,
    ) -> Self {
        Self {
            id: id.into(),
            items: items.into_iter().map(Into::into).collect(),
            selected,
            on_change: None,
        }
    }

    pub fn on_change(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Tabs {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = crate::Theme::of(cx);
        let cb = self.on_change;
        let mut row = div()
            .id(self.id)
            .flex()
            .items_center()
            .gap(px(2.))
            .p(px(2.))
            .rounded(px(7.))
            .bg(t.muted);
        for (i, label) in self.items.into_iter().enumerate() {
            let active = i == self.selected;
            let cb = cb.clone();
            let mut tab = div()
                .id(("tab", i))
                .px(px(10.))
                .py(px(4.))
                .rounded(px(5.))
                .text_size(px(12.))
                .cursor_pointer()
                .bg(if active {
                    t.background
                } else {
                    crate::alpha(t.background, 0.)
                })
                .text_color(if active {
                    t.foreground
                } else {
                    t.muted_foreground
                })
                .child(label);
            if let Some(cb) = cb {
                tab = tab.on_click(move |_, window, cx| cb(i, window, cx));
            }
            row = row.child(tab);
        }
        row
    }
}

// ---------------------------------------------------------------------------
// Table
// ---------------------------------------------------------------------------

#[derive(IntoElement)]
pub struct Table {
    id: ElementId,
    children: Vec<AnyElement>,
}

impl Table {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            children: Vec::new(),
        }
    }

    pub fn header(mut self, header: TableHeader) -> Self {
        self.children.push(header.into_any_element());
        self
    }

    pub fn body(mut self, body: TableBody) -> Self {
        self.children.push(body.into_any_element());
        self
    }

    pub fn footer(mut self, footer: TableFooter) -> Self {
        self.children.push(footer.into_any_element());
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl RenderOnce for Table {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .id(self.id)
            .flex()
            .flex_col()
            .w_full()
            .children(self.children)
    }
}

#[derive(IntoElement)]
pub struct TableHeader {
    children: Vec<AnyElement>,
}

impl TableHeader {
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
        }
    }

    pub fn row(mut self, row: TableRow) -> Self {
        self.children.push(row.into_any_element());
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl Default for TableHeader {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for TableHeader {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div().flex().flex_col().w_full().children(self.children)
    }
}

#[derive(IntoElement)]
pub struct TableBody {
    children: Vec<AnyElement>,
}

impl TableBody {
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
        }
    }

    pub fn row(mut self, row: TableRow) -> Self {
        self.children.push(row.into_any_element());
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl Default for TableBody {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for TableBody {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div().flex().flex_col().w_full().children(self.children)
    }
}

#[derive(IntoElement)]
pub struct TableFooter {
    children: Vec<AnyElement>,
}

impl TableFooter {
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
        }
    }

    pub fn row(mut self, row: TableRow) -> Self {
        self.children.push(row.into_any_element());
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl Default for TableFooter {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for TableFooter {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div().flex().flex_col().w_full().children(self.children)
    }
}

#[derive(IntoElement)]
pub struct TableRow {
    children: Vec<AnyElement>,
    on_click: Option<ClickHandler>,
}

impl TableRow {
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            on_click: None,
        }
    }

    pub fn children<I>(mut self, items: I) -> Self
    where
        I: IntoIterator,
        I::Item: IntoElement,
    {
        self.children
            .extend(items.into_iter().map(IntoElement::into_any_element));
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }
}

impl Default for TableRow {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for TableRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = crate::Theme::of(cx);
        let mut d = div()
            .flex()
            .items_center()
            .w_full()
            .border_b_1()
            .border_color(t.border)
            .py(px(6.))
            .gap(px(8.))
            .children(self.children);
        if let Some(cb) = self.on_click {
            d = d
                .cursor_pointer()
                .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                    cb(&ClickEvent::default(), window, cx);
                });
        }
        d
    }
}

#[derive(IntoElement)]
pub struct TableHead {
    content: AnyElement,
    align_right: bool,
}

impl TableHead {
    pub fn new(content: impl IntoElement) -> Self {
        Self {
            content: content.into_any_element(),
            align_right: false,
        }
    }

    pub fn right(mut self) -> Self {
        self.align_right = true;
        self
    }
}

impl RenderOnce for TableHead {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = crate::Theme::of(cx);
        let mut d = div()
            .flex()
            .flex_1()
            .min_w_0()
            .text_size(px(11.5))
            .font_weight(FontWeight::MEDIUM)
            .text_color(t.muted_foreground)
            .child(self.content);
        if self.align_right {
            d = d.justify_end();
        }
        d
    }
}

#[derive(IntoElement)]
pub struct TableCell {
    content: AnyElement,
    align_right: bool,
    span_cols: usize,
}

impl TableCell {
    pub fn new(content: impl IntoElement) -> Self {
        Self {
            content: content.into_any_element(),
            align_right: false,
            span_cols: 1,
        }
    }

    pub fn right(mut self) -> Self {
        self.align_right = true;
        self
    }

    pub fn span(mut self, cols: usize) -> Self {
        self.span_cols = cols.max(1);
        self
    }
}

impl RenderOnce for TableCell {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut d = div()
            .flex()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .text_size(px(12.))
            .child(self.content);
        if self.span_cols > 1 {
            d.style().flex_grow = Some(self.span_cols as f32);
        }
        if self.align_right {
            d = d.justify_end();
        }
        d
    }
}

// ---------------------------------------------------------------------------
// ScrollArea, Resizable, MessageScroller
// ---------------------------------------------------------------------------

#[derive(IntoElement)]
pub struct ScrollArea {
    id: ElementId,
    height: Option<Pixels>,
    horizontal_scroll: bool,
    full: bool,
    children: Vec<AnyElement>,
}

impl ScrollArea {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            height: None,
            horizontal_scroll: false,
            full: false,
            children: Vec::new(),
        }
    }

    pub fn h(mut self, h: Pixels) -> Self {
        self.height = Some(h);
        self
    }

    pub fn horizontal(mut self) -> Self {
        self.horizontal_scroll = true;
        self
    }

    pub fn size_full(mut self) -> Self {
        self.full = true;
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl RenderOnce for ScrollArea {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut d = div().id(self.id).flex().flex_col().w_full();
        if self.horizontal_scroll {
            d = d.overflow_scroll();
        } else {
            d = d.overflow_y_scroll();
        }
        if self.full {
            d = d.size_full().min_h_0();
        } else if let Some(h) = self.height {
            d = d.h(h);
        } else {
            d = d.flex_1().min_h_0();
        }
        d.children(self.children)
    }
}

#[derive(IntoElement)]
pub struct ResizablePanelGroup {
    id: ElementId,
    vertical_layout: bool,
    full: bool,
    items: Vec<ResizableItem>,
}

enum ResizableItem {
    Panel(ResizablePanel),
    Handle(ResizableHandle),
    Other(AnyElement),
}

impl ResizablePanelGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            vertical_layout: false,
            full: false,
            items: Vec::new(),
        }
    }

    pub fn vertical(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            vertical_layout: true,
            full: false,
            items: Vec::new(),
        }
    }

    pub fn size_full(mut self) -> Self {
        self.full = true;
        self
    }

    pub fn panel(mut self, panel: ResizablePanel) -> Self {
        self.items.push(ResizableItem::Panel(panel));
        self
    }

    pub fn handle(mut self, handle: ResizableHandle) -> Self {
        self.items.push(ResizableItem::Handle(handle));
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.items
            .push(ResizableItem::Other(child.into_any_element()));
        self
    }
}

impl RenderOnce for ResizablePanelGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = crate::Theme::of(cx);
        let vertical = self.vertical_layout;

        let mut panel_mins = Vec::new();
        let mut panel_defaults = Vec::new();
        for item in &self.items {
            if let ResizableItem::Panel(p) = item {
                panel_mins.push(p.min_pct.clamp(5.0, 90.0));
                panel_defaults.push(p.default_pct.max(5.0));
            }
        }
        let total_default: f32 = panel_defaults.iter().sum::<f32>().max(1.0);
        let initial_pcts: Vec<f32> = panel_defaults
            .iter()
            .map(|d| (*d / total_default) * 100.0)
            .collect();

        let split_state = window.use_keyed_state(crate::key(&self.id, "splits"), cx, |_, _| {
            initial_pcts.clone()
        });
        if split_state.read(cx).len() != panel_mins.len() {
            split_state.update(cx, |s, _| *s = initial_pcts);
        }
        let drag_state = window.use_keyed_state(crate::key(&self.id, "drag"), cx, |_, _| {
            Option::<usize>::None
        });
        let bounds_state = window.use_keyed_state(crate::key(&self.id, "bounds"), cx, |_, _| {
            std::rc::Rc::new(std::cell::Cell::new(gpui::Bounds::<gpui::Pixels>::default()))
        });

        let pcts = split_state.read(cx).clone();
        let bounds_for_canvas = bounds_state.read(cx).clone();
        let bounds_for_move = bounds_state.read(cx).clone();

        let mut d = div().id(self.id.clone()).relative().flex();
        if vertical {
            d = d.flex_col();
        }
        if self.full {
            d = d.size_full();
        }

        if panel_mins.len() >= 2 {
            let drag_move = drag_state.clone();
            let split_move = split_state.clone();
            let drag_up = drag_state.clone();
            let drag_up_out = drag_state.clone();
            let mins = panel_mins.clone();
            d = d
                .on_mouse_move(move |ev: &gpui::MouseMoveEvent, _, cx| {
                    if ev.pressed_button != Some(gpui::MouseButton::Left) {
                        if drag_move.read(cx).is_some() {
                            drag_move.update(cx, |d, _| *d = None);
                        }
                        return;
                    }
                    let Some(h_idx) = *drag_move.read(cx) else {
                        return;
                    };
                    let bounds = bounds_for_move.get();
                    let pos_pct = if vertical {
                        let total = f32::from(bounds.size.height);
                        if total <= 1.0 {
                            return;
                        }
                        (f32::from(ev.position.y - bounds.origin.y) / total) * 100.0
                    } else {
                        let total = f32::from(bounds.size.width);
                        if total <= 1.0 {
                            return;
                        }
                        (f32::from(ev.position.x - bounds.origin.x) / total) * 100.0
                    };
                    split_move.update(cx, |sizes, _| {
                        if h_idx + 1 >= sizes.len() {
                            return;
                        }
                        let prefix: f32 = sizes[..h_idx].iter().sum();
                        let pair_sum = sizes[h_idx] + sizes[h_idx + 1];
                        let min_a = mins[h_idx].min(pair_sum);
                        let min_b = mins[h_idx + 1].min(pair_sum);
                        let (lo, hi) = if min_a <= pair_sum - min_b {
                            (min_a, pair_sum - min_b)
                        } else {
                            let half = pair_sum * 0.5;
                            (half, half)
                        };
                        let new_a = (pos_pct - prefix).clamp(lo, hi);
                        sizes[h_idx] = new_a;
                        sizes[h_idx + 1] = pair_sum - new_a;
                    });
                })
                .on_mouse_up(gpui::MouseButton::Left, move |_, _, cx| {
                    drag_up.update(cx, |d, _| *d = None);
                })
                .on_mouse_up_out(gpui::MouseButton::Left, move |_, _, cx| {
                    drag_up_out.update(cx, |d, _| *d = None);
                })
                .child(
                    gpui::canvas(
                        move |bounds, _, _| bounds_for_canvas.set(bounds),
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .inset_0(),
                );
        }

        let panel_count = panel_mins.len();
        let mut panel_pos = 0usize;
        let mut handle_pos = 0usize;
        for item in self.items {
            match item {
                ResizableItem::Panel(panel) => {
                    let mut p = div()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .min_h_0()
                        .children(panel.children);
                    if panel_count >= 2 && panel_pos + 1 < panel_count {
                        let frac = (pcts.get(panel_pos).copied().unwrap_or(50.0) / 100.0)
                            .clamp(0.05, 0.95);
                        p = if vertical {
                            p.h(gpui::relative(frac))
                        } else {
                            p.w(gpui::relative(frac))
                        };
                    } else if panel_count >= 2 {
                        p = p.flex_1();
                    } else {
                        let frac = (panel.default_pct / 100.0).clamp(0.05, 0.95);
                        p = if vertical {
                            p.h(gpui::relative(frac))
                        } else {
                            p.w(gpui::relative(frac))
                        };
                    }
                    panel_pos += 1;
                    d = d.child(p);
                }
                ResizableItem::Handle(_handle) => {
                    let h_idx = handle_pos;
                    let hid = crate::key(&self.id, &format!("h{handle_pos}"));
                    handle_pos += 1;
                    let drag_down = drag_state.clone();
                    let mut h = div()
                        .id(hid)
                        .flex()
                        .items_center()
                        .justify_center()
                        .on_mouse_down(gpui::MouseButton::Left, move |_, _, cx| {
                            drag_down.update(cx, |d, _| *d = Some(h_idx));
                        });
                    h = if vertical {
                        h.h(px(5.))
                            .w_full()
                            .cursor_ns_resize()
                            .child(div().h(px(1.)).w_full().bg(t.border))
                    } else {
                        h.w(px(5.))
                            .h_full()
                            .cursor_ew_resize()
                            .child(div().w(px(1.)).h_full().bg(t.border))
                    };
                    d = d.child(h);
                }
                ResizableItem::Other(el) => {
                    d = d.child(el);
                }
            }
        }
        d
    }
}

#[derive(IntoElement)]
pub struct ResizablePanel {
    children: Vec<AnyElement>,
    default_pct: f32,
    min_pct: f32,
}

impl ResizablePanel {
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            default_pct: 50.0,
            min_pct: 5.0,
        }
    }

    pub fn default_size(mut self, pct: f32) -> Self {
        self.default_pct = pct;
        self
    }

    pub fn min_size(mut self, pct: f32) -> Self {
        self.min_pct = pct;
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl Default for ResizablePanel {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for ResizablePanel {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .h(gpui::relative((self.default_pct / 100.0).clamp(0.05, 0.95)))
            .min_w_0()
            .min_h_0()
            .children(self.children)
    }
}

#[derive(IntoElement)]
pub struct ResizableHandle;

impl ResizableHandle {
    pub fn new() -> Self {
        Self
    }
}

impl Default for ResizableHandle {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for ResizableHandle {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = crate::Theme::of(cx);
        div().h(px(1.)).w_full().bg(t.border)
    }
}

#[derive(Clone, Copy, Default)]
pub struct ScrollableState {
    pub end: bool,
}

#[derive(Clone, Default)]
pub struct MessageScrollerHandle {
    scroll: gpui::ScrollHandle,
    animate_pending: Rc<std::cell::Cell<bool>>,
}

impl MessageScrollerHandle {
    pub fn new() -> Self {
        Self {
            scroll: gpui::ScrollHandle::new(),
            animate_pending: Rc::new(std::cell::Cell::new(false)),
        }
    }

    pub fn scrollable(&self) -> ScrollableState {
        let offset = self.scroll.offset();
        let max = self.scroll.max_offset();
        let end = (-offset.y) >= (max.height - px(4.0));
        ScrollableState { end }
    }

    pub fn scroll_to_end(&self, animated: bool) {
        if animated {
            self.animate_pending.set(true);
        } else {
            self.animate_pending.set(false);
            self.scroll.scroll_to_bottom();
        }
    }
}

#[derive(IntoElement)]
pub struct MessageScrollerItem {
    content: AnyElement,
    message_id: Option<String>,
}

impl MessageScrollerItem {
    pub fn new(content: impl IntoElement) -> Self {
        Self {
            content: content.into_any_element(),
            message_id: None,
        }
    }

    pub fn message_id(mut self, id: impl Into<String>) -> Self {
        self.message_id = Some(id.into());
        self
    }
}

impl RenderOnce for MessageScrollerItem {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let d = div().flex().flex_col().w_full().min_w_0();
        if let Some(id) = self.message_id {
            return d
                .id(SharedString::from(id))
                .child(self.content)
                .into_any_element();
        }
        d.child(self.content).into_any_element()
    }
}

#[derive(IntoElement)]
pub struct MessageScroller {
    id: ElementId,
    handle: gpui::ScrollHandle,
    animate_pending: Rc<std::cell::Cell<bool>>,
    auto: bool,
    edge_threshold: Pixels,
    fade_edges: bool,
    gap_px: Option<Pixels>,
    pad: Option<gpui::Edges<Pixels>>,
    items: Vec<MessageScrollerItem>,
}

impl MessageScroller {
    pub fn new(id: impl Into<ElementId>, handle: &MessageScrollerHandle) -> Self {
        Self {
            id: id.into(),
            handle: handle.scroll.clone(),
            animate_pending: handle.animate_pending.clone(),
            auto: false,
            edge_threshold: px(64.),
            fade_edges: false,
            gap_px: None,
            pad: None,
            items: Vec::new(),
        }
    }

    pub fn auto_scroll(mut self, auto: bool) -> Self {
        self.auto = auto;
        self
    }

    pub fn scroll_edge_threshold(mut self, px_thresh: Pixels) -> Self {
        self.edge_threshold = px_thresh;
        self
    }

    pub fn gap(mut self, px_gap: Pixels) -> Self {
        self.gap_px = Some(px_gap);
        self
    }

    pub fn fade(mut self, fade: bool) -> Self {
        self.fade_edges = fade;
        self
    }

    pub fn padding(mut self, edges: gpui::Edges<Pixels>) -> Self {
        self.pad = Some(edges);
        self
    }

    pub fn item(mut self, item: MessageScrollerItem) -> Self {
        self.items.push(item);
        self
    }
}

impl RenderOnce for MessageScroller {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.animate_pending.get() {
            let max_y = f32::from(self.handle.max_offset().height);
            let cur_y = -f32::from(self.handle.offset().y);
            if max_y <= 0.0 || (max_y - cur_y).abs() <= 1.0 {
                self.animate_pending.set(false);
                self.handle.scroll_to_bottom();
            } else {
                let next_y = cur_y + (max_y - cur_y) * 0.35;
                self.handle.set_offset(gpui::point(px(0.), px(-next_y)));
                window.request_animation_frame();
            }
        } else if self.auto {
            let max_y = f32::from(self.handle.max_offset().height);
            let cur_y = -f32::from(self.handle.offset().y);
            let dist = (max_y - cur_y).max(0.0);
            if max_y <= 0.0 || dist <= f32::from(self.edge_threshold) {
                self.handle.scroll_to_bottom();
            }
        }
        let fade_edges = self.fade_edges;
        let bg = crate::Theme::of(cx).background;
        let mut d = div()
            .id(self.id)
            .track_scroll(&self.handle)
            .flex()
            .flex_col()
            .w_full()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .overflow_y_scroll()
            .overflow_x_hidden();
        if let Some(gap) = self.gap_px {
            d = d.gap(gap);
        }
        if let Some(p) = self.pad {
            d = d.pt(p.top).pb(p.bottom).pl(p.left).pr(p.right);
        }
        d = d.children(self.items);
        if !fade_edges {
            return d.into_any_element();
        }
        div()
            .relative()
            .flex()
            .flex_col()
            .w_full()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .child(d)
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(px(12.))
                    .bg(crate::alpha(bg, 0.7)),
            )
            .child(
                div()
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .h(px(12.))
                    .bg(crate::alpha(bg, 0.7)),
            )
            .into_any_element()
    }
}

// ---------------------------------------------------------------------------
// Menus, Popover, ContextMenu, DropdownMenu
// ---------------------------------------------------------------------------

#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub enum MenuAlign {
    #[default]
    Start,
    End,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub enum OverlayAlign {
    #[default]
    Start,
    End,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub enum OverlaySide {
    Top,
    #[default]
    Bottom,
    Left,
    Right,
}

#[derive(IntoElement)]
pub struct MenuItem {
    label: SharedString,
    icon: Option<SharedString>,
    shortcut: Option<SharedString>,
    checked: bool,
    destructive: bool,
    on_select: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
}

impl MenuItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            shortcut: None,
            checked: false,
            destructive: false,
            on_select: None,
        }
    }

    pub fn radio(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            shortcut: None,
            checked: false,
            destructive: false,
            on_select: None,
        }
    }

    pub fn icon(mut self, icon: impl AsRef<str>) -> Self {
        self.icon = Some(icon.as_ref().to_string().into());
        self
    }

    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    pub fn on_select(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for MenuItem {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = crate::Theme::of(cx);
        let fg = if self.destructive {
            t.destructive
        } else {
            t.popover_foreground
        };
        let mut d = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(10.))
            .py(px(6.))
            .rounded(px(6.))
            .text_size(px(12.5))
            .text_color(fg)
            .cursor_pointer()
            .hover(|s| s.bg(t.accent));
        if self.checked {
            d = d.child(Icon::new("check").size(px(13.)).color(fg));
        }
        if let Some(icon) = self.icon {
            d = d.child(Icon::new(icon).size(px(13.)).color(fg));
        }
        d = d.child(div().flex_1().child(self.label));
        if let Some(sc) = self.shortcut {
            d = d.child(
                div()
                    .text_size(px(11.))
                    .text_color(t.muted_foreground)
                    .child(sc),
            );
        }
        if let Some(cb) = self.on_select {
            d.on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| cb(window, cx))
        } else {
            d
        }
    }
}

#[derive(IntoElement)]
pub struct MenuContent {
    width_px: Pixels,
    items: Vec<AnyElement>,
    on_close: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
}

#[derive(IntoElement)]
struct MenuSeparator;

impl RenderOnce for MenuSeparator {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = crate::Theme::of(cx);
        div().h(px(1.)).w_full().my(px(4.)).bg(t.border)
    }
}

impl MenuContent {
    pub fn new() -> Self {
        Self {
            width_px: px(160.),
            items: Vec::new(),
            on_close: None,
        }
    }

    pub fn width(mut self, w: Pixels) -> Self {
        self.width_px = w;
        self
    }

    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }

    pub fn label(mut self, text: impl Into<SharedString>) -> Self {
        self.items.push(
            div()
                .px(px(10.))
                .py(px(4.))
                .text_size(px(11.))
                .child(text.into())
                .into_any_element(),
        );
        self
    }

    pub fn item(mut self, item: impl IntoElement) -> Self {
        self.items.push(item.into_any_element());
        self
    }

    pub fn radio_group(
        mut self,
        chosen: Option<usize>,
        items: impl IntoIterator<Item = MenuItem>,
        on_change: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        let cb = Rc::new(on_change);
        for (i, mut item) in items.into_iter().enumerate() {
            item.checked = chosen == Some(i);
            let cb = cb.clone();
            item.on_select = Some(Rc::new(move |w, cx| cb(i, w, cx)));
            self.items.push(item.into_any_element());
        }
        self
    }

    pub fn separator(mut self) -> Self {
        self.items.push(MenuSeparator.into_any_element());
        self
    }
}

impl Default for MenuContent {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for MenuContent {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = crate::Theme::of(cx);
        div()
            .flex()
            .flex_col()
            .min_w(self.width_px)
            .p(px(4.))
            .rounded(px(8.))
            .bg(t.popover)
            .border_1()
            .border_color(t.border)
            .children(self.items)
    }
}

#[derive(IntoElement)]
pub struct DropdownMenu {
    id: ElementId,
    trigger: Option<AnyElement>,
    menu: MenuContent,
    _align: MenuAlign,
}

impl DropdownMenu {
    pub fn new(id: impl Into<ElementId>, menu: MenuContent) -> Self {
        Self {
            id: id.into(),
            trigger: None,
            menu,
            _align: MenuAlign::Start,
        }
    }

    pub fn align(mut self, align: MenuAlign) -> Self {
        self._align = align;
        self
    }

    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }
}

impl RenderOnce for DropdownMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let open_state = window.use_keyed_state(crate::key(&self.id, "open"), cx, |_, _| false);
        let trigger_bounds =
            window.use_keyed_state(crate::key(&self.id, "trigger_bounds"), cx, |_, _| {
                std::rc::Rc::new(std::cell::Cell::new(gpui::Bounds::<gpui::Pixels>::default()))
            });
        let bounds_for_canvas = trigger_bounds.read(cx).clone();
        let bounds_for_close = trigger_bounds.read(cx).clone();
        let is_open = *open_state.read(cx);
        let toggle = open_state.clone();
        let close_out = open_state.clone();
        let close_pick = open_state;
        let anchor_corner = match self._align {
            MenuAlign::End => gpui::Corner::TopRight,
            MenuAlign::Start => gpui::Corner::TopLeft,
        };
        let mut root = div().id(self.id).relative().flex().child(
            div()
                .relative()
                .flex()
                .on_mouse_down(gpui::MouseButton::Left, move |_, _, cx| {
                    cx.stop_propagation();
                    toggle.update(cx, |o, _| *o = !*o);
                })
                .children(self.trigger)
                .child(
                    gpui::canvas(
                        move |bounds, _, _| bounds_for_canvas.set(bounds),
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .inset_0(),
                ),
        );
        if is_open {
            let close_cb_pick = self.menu.on_close.clone();
            let close_cb_out = self.menu.on_close.clone();
            root = root.child(
                gpui::deferred(
                    gpui::anchored()
                        .anchor(anchor_corner)
                        .snap_to_window()
                        .child(
                            div()
                                .mt(px(4.))
                                .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                                    cx.stop_propagation();
                                    close_pick.update(cx, |o, _| *o = false);
                                    if let Some(cb) = &close_cb_pick {
                                        cb(window, cx);
                                    }
                                })
                                .on_mouse_down_out(move |ev, window, cx| {
                                    if !bounds_for_close.get().contains(&ev.position) {
                                        close_out.update(cx, |o, _| *o = false);
                                        if let Some(cb) = &close_cb_out {
                                            cb(window, cx);
                                        }
                                    }
                                })
                                .child(self.menu),
                        ),
                )
                .with_priority(10),
            );
        }
        root
    }
}

#[derive(IntoElement)]
pub struct ContextMenu {
    id: ElementId,
    menu: MenuContent,
    children: Vec<AnyElement>,
    full: bool,
}

impl ContextMenu {
    pub fn new(id: impl Into<ElementId>, menu: MenuContent) -> Self {
        Self {
            id: id.into(),
            menu,
            children: Vec::new(),
            full: false,
        }
    }

    pub fn size_full(mut self) -> Self {
        self.full = true;
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl RenderOnce for ContextMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let active_menu = window.use_keyed_state(
            ElementId::Name("__active_context_menu".into()),
            cx,
            |_, _| Option::<ElementId>::None,
        );
        let pos_state = window.use_keyed_state(crate::key(&self.id, "pos"), cx, |_, _| {
            Option::<gpui::Point<Pixels>>::None
        });
        let is_active = active_menu.read(cx).as_ref() == Some(&self.id);
        let pos = if is_active { *pos_state.read(cx) } else { None };
        let my_id = self.id.clone();
        let active_open = active_menu.clone();
        let active_close_pick = active_menu.clone();
        let active_close_out = active_menu;
        let open_pos = pos_state.clone();
        let close_out = pos_state.clone();
        let close_pick = pos_state;
        let mut d = div().id(self.id).flex().flex_col().on_mouse_down(
            gpui::MouseButton::Right,
            move |ev, _, cx| {
                active_open.update(cx, |a, _| *a = Some(my_id.clone()));
                open_pos.update(cx, |p, _| *p = Some(ev.position));
            },
        );
        if self.full {
            d = d.size_full();
        }
        d = d.children(self.children);
        if let Some(at) = pos {
            let close_cb_pick = self.menu.on_close.clone();
            let close_cb_out = self.menu.on_close.clone();
            d = d.child(
                gpui::deferred(
                    gpui::anchored().position(at).snap_to_window().child(
                        div()
                            .on_mouse_down(gpui::MouseButton::Right, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                                cx.stop_propagation();
                                close_pick.update(cx, |p, _| *p = None);
                                active_close_pick.update(cx, |a, _| *a = None);
                                if let Some(cb) = &close_cb_pick {
                                    cb(window, cx);
                                }
                            })
                            .on_mouse_down_out(move |_, window, cx| {
                                close_out.update(cx, |p, _| *p = None);
                                active_close_out.update(cx, |a, _| *a = None);
                                if let Some(cb) = &close_cb_out {
                                    cb(window, cx);
                                }
                            })
                            .child(self.menu),
                    ),
                )
                .with_priority(10),
            );
        }
        d
    }
}

#[derive(IntoElement)]
pub struct Popover {
    id: ElementId,
    open: bool,
    trigger: Option<AnyElement>,
    content: Option<AnyElement>,
    _side: OverlaySide,
    _align: OverlayAlign,
    width: Option<Pixels>,
    on_close: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
}

impl Popover {
    pub fn new(id: impl Into<ElementId>, open: bool) -> Self {
        Self {
            id: id.into(),
            open,
            trigger: None,
            content: None,
            _side: OverlaySide::Bottom,
            _align: OverlayAlign::Start,
            width: None,
            on_close: None,
        }
    }

    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }

    pub fn side(mut self, side: OverlaySide) -> Self {
        self._side = side;
        self
    }

    pub fn align(mut self, align: OverlayAlign) -> Self {
        self._align = align;
        self
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    pub fn child(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = crate::Theme::of(cx);
        let trigger_bounds =
            window.use_keyed_state(crate::key(&self.id, "trigger_bounds"), cx, |_, _| {
                std::rc::Rc::new(std::cell::Cell::new(gpui::Bounds::<gpui::Pixels>::default()))
            });
        let bounds_for_canvas = trigger_bounds.read(cx).clone();
        let bounds_for_close = trigger_bounds.read(cx).clone();
        let mut d = div().id(self.id).relative().flex().child(
            div().relative().flex().children(self.trigger).child(
                gpui::canvas(
                    move |bounds, _, _| bounds_for_canvas.set(bounds),
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            ),
        );
        if self.open
            && let Some(body) = self.content
        {
            let mut panel = match self._side {
                OverlaySide::Top => div().mb(px(4.)),
                OverlaySide::Bottom => div().mt(px(4.)),
                OverlaySide::Left => div().mr(px(4.)),
                OverlaySide::Right => div().ml(px(4.)),
            }
            .p(px(16.))
            .rounded(px(10.))
            .bg(t.popover)
            .border_1()
            .border_color(t.border)
            .child(body);
            if let Some(w) = self.width {
                panel = panel.w(w);
            }
            if let Some(on_close) = self.on_close {
                panel = panel.on_mouse_down_out(move |ev, window, cx| {
                    if !bounds_for_close.get().contains(&ev.position) {
                        on_close(window, cx);
                    }
                });
            }
            let anchor_corner = match (self._side, self._align) {
                (OverlaySide::Top, OverlayAlign::End) => gpui::Corner::BottomRight,
                (OverlaySide::Top, _) => gpui::Corner::BottomLeft,
                (OverlaySide::Bottom, OverlayAlign::End) => gpui::Corner::TopRight,
                (OverlaySide::Bottom, _) => gpui::Corner::TopLeft,
                (OverlaySide::Left, OverlayAlign::End) => gpui::Corner::BottomRight,
                (OverlaySide::Left, _) => gpui::Corner::TopRight,
                (OverlaySide::Right, OverlayAlign::End) => gpui::Corner::BottomLeft,
                (OverlaySide::Right, _) => gpui::Corner::TopLeft,
            };
            d = d.child(
                gpui::deferred(
                    gpui::anchored()
                        .anchor(anchor_corner)
                        .snap_to_window()
                        .child(panel),
                )
                .with_priority(10),
            );
        }
        d
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slider_reaches_unaligned_endpoints() {
        let bounds = gpui::Bounds::new(
            gpui::Point::new(px(10.), px(0.)),
            gpui::Size::new(px(100.), px(20.)),
        );
        assert_eq!(slider_value(bounds, px(10.), 0.0, 10.0, 3.0), 0.0);
        assert_eq!(slider_value(bounds, px(110.), 0.0, 10.0, 3.0), 10.0);
        assert_eq!(slider_value(bounds, px(60.), 0.0, 10.0, 3.0), 6.0);
        assert_eq!(slider_value(bounds, px(110.), 10.0, -10.0, 7.0), -10.0);
    }
}
