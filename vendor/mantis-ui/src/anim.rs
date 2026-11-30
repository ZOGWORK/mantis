use gpui::{ElementId, Window};
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::time::Instant;

#[derive(Clone, Copy, Debug)]
pub struct Ease(pub f32, pub f32, pub f32, pub f32);

impl Ease {
    pub const OUT: Self = Self(0.0, 0.0, 0.2, 1.0);
    pub const EASE_OUT: Self = Self(0.0, 0.0, 0.2, 1.0);
    pub const STANDARD: Self = Self(0.2, 0.0, 0.0, 1.0);
    pub const IN_OUT: Self = Self(0.4, 0.0, 0.2, 1.0);

    pub fn at(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Transition {
    pub duration_ms: u64,
    pub ease: Ease,
}

impl Transition {
    pub const DEFAULT: Self = Self {
        duration_ms: 200,
        ease: Ease::STANDARD,
    };

    pub const fn ms(duration_ms: u64, ease: Ease) -> Self {
        Self { duration_ms, ease }
    }
}

pub fn key(parent: &ElementId, suffix: &str) -> ElementId {
    ElementId::NamedChild(Box::new(parent.clone()), suffix.to_string().into())
}

#[derive(Clone, Copy)]
struct TweenState {
    from: f32,
    to: f32,
    current: f32,
    started: Instant,
}

thread_local! {
    static TWEENS: RefCell<HashMap<u64, TweenState>> = RefCell::new(HashMap::new());
}

fn id_hash(id: &ElementId) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    id.hash(&mut h);
    h.finish()
}

pub fn tween(
    id: impl Into<ElementId>,
    target: f32,
    transition: Transition,
    window: &mut Window,
) -> f32 {
    if transition.duration_ms == 0 {
        return target;
    }
    let id = id.into();
    let k = id_hash(&id);
    let now = Instant::now();
    let (val, done) = TWEENS.with(|map| {
        let mut map = map.borrow_mut();
        let entry = map.entry(k).or_insert(TweenState {
            from: target,
            to: target,
            current: target,
            started: now,
        });
        if (entry.to - target).abs() > f32::EPSILON {
            *entry = TweenState {
                from: entry.current,
                to: target,
                current: entry.current,
                started: now,
            };
        }
        let elapsed_ms = now.duration_since(entry.started).as_secs_f32() * 1000.0;
        let raw_t = (elapsed_ms / transition.duration_ms as f32).clamp(0.0, 1.0);
        let eased = transition.ease.at(raw_t);
        let val = entry.from + (entry.to - entry.from) * eased;
        entry.current = val;
        (val, raw_t >= 1.0)
    });
    if !done {
        window.request_animation_frame();
    }
    val
}

pub fn tween_from(
    id: impl Into<ElementId>,
    from: f32,
    to: f32,
    transition: Transition,
    window: &mut Window,
) -> f32 {
    if transition.duration_ms == 0 {
        return to;
    }
    let id = id.into();
    let k = id_hash(&id);
    let now = Instant::now();
    let (val, done) = TWEENS.with(|map| {
        let mut map = map.borrow_mut();
        let entry = map.entry(k).or_insert(TweenState {
            from,
            to,
            current: from,
            started: now,
        });
        let elapsed_ms = now.duration_since(entry.started).as_secs_f32() * 1000.0;
        let raw_t = (elapsed_ms / transition.duration_ms as f32).clamp(0.0, 1.0);
        let eased = transition.ease.at(raw_t);
        let val = entry.from + (to - entry.from) * eased;
        entry.current = val;
        (val, raw_t >= 1.0)
    });
    if !done {
        window.request_animation_frame();
    }
    val
}
