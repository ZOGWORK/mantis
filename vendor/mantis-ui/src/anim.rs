use gpui::{ElementId, Window};
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug)]
pub struct Ease(pub f32, pub f32, pub f32, pub f32);

impl Ease {
    pub const OUT: Self = Self(0.0, 0.0, 0.2, 1.0);
    pub const EASE_OUT: Self = Self(0.0, 0.0, 0.2, 1.0);
    pub const STANDARD: Self = Self(0.2, 0.0, 0.0, 1.0);
    pub const IN_OUT: Self = Self(0.4, 0.0, 0.2, 1.0);

    pub fn at(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        if t <= 0.0 || t >= 1.0 {
            return t;
        }
        let sample = |p1: f32, p2: f32, u: f32| -> f32 {
            let inv = 1.0 - u;
            3.0 * inv * inv * u * p1 + 3.0 * inv * u * u * p2 + u * u * u
        };
        let (mut lo, mut hi) = (0.0f32, 1.0f32);
        for _ in 0..14 {
            let mid = 0.5 * (lo + hi);
            if sample(self.0, self.2, mid) < t {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        sample(self.1, self.3, 0.5 * (lo + hi))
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
    orig_from: f32,
    from: f32,
    to: f32,
    current: f32,
    started: Instant,
    last_seen: Instant,
}

thread_local! {
    static TWEENS: RefCell<HashMap<u64, TweenState>> = RefCell::new(HashMap::new());
}

fn id_hash(id: &ElementId) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    id.hash(&mut h);
    h.finish()
}

fn prune_stale(map: &mut HashMap<u64, TweenState>, now: Instant) {
    if map.len() > 256 {
        map.retain(|_, s| now.duration_since(s.last_seen) < Duration::from_secs(30));
    }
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
        prune_stale(&mut map, now);
        let entry = map.entry(k).or_insert(TweenState {
            orig_from: target,
            from: target,
            to: target,
            current: target,
            started: now,
            last_seen: now,
        });
        entry.last_seen = now;
        if (entry.to - target).abs() > f32::EPSILON {
            *entry = TweenState {
                orig_from: entry.current,
                from: entry.current,
                to: target,
                current: entry.current,
                started: now,
                last_seen: now,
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
        prune_stale(&mut map, now);
        let entry = map.entry(k).or_insert(TweenState {
            orig_from: from,
            from,
            to,
            current: from,
            started: now,
            last_seen: now,
        });
        entry.last_seen = now;
        if (entry.orig_from - from).abs() > f32::EPSILON || (entry.to - to).abs() > f32::EPSILON {
            *entry = TweenState {
                orig_from: from,
                from,
                to,
                current: from,
                started: now,
                last_seen: now,
            };
        }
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
