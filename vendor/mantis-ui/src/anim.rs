use gpui::{ElementId, Window};

#[derive(Clone, Copy, Debug)]
pub struct Ease(pub f32, pub f32, pub f32, pub f32);

impl Ease {
    pub const OUT: Self = Self(0.0, 0.0, 0.2, 1.0);
    pub const EASE_OUT: Self = Self(0.0, 0.0, 0.2, 1.0);
    pub const STANDARD: Self = Self(0.2, 0.0, 0.0, 1.0);
    pub const IN_OUT: Self = Self(0.4, 0.0, 0.2, 1.0);

    pub fn at(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        // Smoothstep approximation for CSS cubic-bezier easing.
        t * t * (3.0 - 2.0 * t)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Transition {
    pub duration_ms: u64,
    pub ease: Ease,
}

impl Transition {
    pub const DEFAULT: Self = Self { duration_ms: 200, ease: Ease::STANDARD };

    pub const fn ms(duration_ms: u64, ease: Ease) -> Self {
        Self { duration_ms, ease }
    }
}

pub fn key(parent: &ElementId, suffix: &str) -> ElementId {
    ElementId::NamedChild(Box::new(parent.clone()), suffix.to_string().into())
}

pub fn tween(_id: impl Into<ElementId>, target: f32, _transition: Transition, _window: &mut Window) -> f32 {
    target
}

pub fn tween_from(_id: impl Into<ElementId>, _from: f32, to: f32, _transition: Transition, _window: &mut Window) -> f32 {
    to
}
