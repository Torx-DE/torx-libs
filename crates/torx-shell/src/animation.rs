//! Tween system for shell and window animations: a small whitelist of
//! animated properties, driven by frame time. The compositor advances
//! tweens every frame and repaints while any is active; nothing redraws
//! when idle.

use std::collections::HashMap;

use torx_layout::Rect;
use torx_layout::WindowId;
use torx_style::Color;

/// What a tween animates.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TweenTarget {
    /// Window geometry interpolation (open/close/minimize/space slide).
    WindowRect(WindowId),
    /// Shell surface opacity (0..1).
    SurfaceOpacity(String),
    /// Dock item scale (1.0 = normal).
    ItemScale(String),
    /// Colour interpolation (e.g. hover tint).
    Color(String),
}

/// A running interpolation.
#[derive(Debug, Clone, PartialEq)]
pub struct Tween {
    pub target: TweenTarget,
    pub start_ms: u32,
    pub duration_ms: u32,
    pub easing: torx_style::transitions::Easing,
    pub from: TweenValue,
    pub to: TweenValue,
}

impl Tween {
    /// Current value at `now_ms`; `None` when finished (and removable).
    pub fn value_at(&self, now_ms: u32) -> Option<TweenValue> {
        let elapsed = now_ms.saturating_sub(self.start_ms);
        if elapsed >= self.duration_ms {
            return Some(self.to.clone());
        }
        let t = self.easing.apply(elapsed as f32 / self.duration_ms as f32);
        Some(TweenValue::lerp(&self.from, &self.to, t))
    }

    pub fn finished(&self, now_ms: u32) -> bool {
        now_ms.saturating_sub(self.start_ms) >= self.duration_ms
    }
}

/// Interpolable values.
#[derive(Debug, Clone, PartialEq)]
pub enum TweenValue {
    Rect(Rect),
    Float(f32),
    Color(Color),
}

impl TweenValue {
    pub fn lerp(a: &TweenValue, b: &TweenValue, t: f32) -> TweenValue {
        match (a, b) {
            (TweenValue::Rect(ra), TweenValue::Rect(rb)) => TweenValue::Rect(Rect::new(
                (ra.x as f32 + (rb.x - ra.x) as f32 * t).round() as i32,
                (ra.y as f32 + (rb.y - ra.y) as f32 * t).round() as i32,
                (ra.w as f32 + (rb.w as i32 - ra.w as i32) as f32 * t).round().max(0.0) as u32,
                (ra.h as f32 + (rb.h as i32 - ra.h as i32) as f32 * t).round().max(0.0) as u32,
            )),
            (TweenValue::Float(fa), TweenValue::Float(fb)) => TweenValue::Float(fa + (fb - fa) * t),
            (TweenValue::Color(ca), TweenValue::Color(cb)) => TweenValue::Color(ca.lerp(*cb, t)),
            _ => b.clone(),
        }
    }
}

/// All active tweens, keyed by target for update-in-place.
#[derive(Debug, Default)]
pub struct TweenRegistry {
    active: HashMap<TweenTarget, Tween>,
    pub now_ms: u32,
}

impl TweenRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Start (or restart) a tween. `target` equality replaces.
    pub fn start(
        &mut self,
        target: TweenTarget,
        from: TweenValue,
        to: TweenValue,
        duration_ms: u32,
        easing: torx_style::transitions::Easing,
    ) {
        self.active.insert(
            target.clone(),
            Tween { target, start_ms: self.now_ms, duration_ms, easing, from, to },
        );
    }

    /// Current value for a target, if animating.
    pub fn value(&self, target: &TweenTarget) -> Option<TweenValue> {
        self.active.get(target).and_then(|t| t.value_at(self.now_ms))
    }

    pub fn is_active(&self, target: &TweenTarget) -> bool {
        self.active.contains_key(target)
    }

    /// Advance the clock and drop finished tweens. Returns whether any
    /// tween is still running (the compositor keeps animating frames
    /// while true).
    pub fn tick(&mut self, now_ms: u32) -> bool {
        self.now_ms = now_ms;
        self.active.retain(|_, t| !t.finished(now_ms));
        !self.active.is_empty()
    }

    /// Reset a target to its end value immediately.
    pub fn finish(&mut self, target: &TweenTarget) {
        if let Some(t) = self.active.remove(target) {
            self.active.insert(
                target.clone(),
                Tween { start_ms: 0, duration_ms: 0, from: t.to.clone(), to: t.to, ..t },
            );
        }
    }

    pub fn len(&self) -> usize {
        self.active.len()
    }

    pub fn is_empty(&self) -> bool {
        self.active.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tween_completes() {
        let mut reg = TweenRegistry::new();
        reg.start(
            TweenTarget::ItemScale("foot".into()),
            TweenValue::Float(1.0),
            TweenValue::Float(1.25),
            100,
            torx_style::transitions::Easing::Linear,
        );
        assert!(reg.is_active(&TweenTarget::ItemScale("foot".into())));
        let mid = reg.value_at_probe(&TweenTarget::ItemScale("foot".into()), 50);
        assert!((mid - 1.125).abs() < 0.01, "mid = {mid}");
        let end = reg.value_at_probe(&TweenTarget::ItemScale("foot".into()), 150);
        assert!((end - 1.25).abs() < 1e-6);
        assert!(!reg.tick(150), "registry drains after finish");
    }

    #[test]
    fn rect_lerp_rounds() {
        let a = TweenValue::Rect(Rect::new(0, 0, 100, 100));
        let b = TweenValue::Rect(Rect::new(100, 50, 200, 150));
        let mid = TweenValue::lerp(&a, &b, 0.5);
        match mid {
            TweenValue::Rect(r) => assert_eq!(r, Rect::new(50, 25, 150, 125)),
            _ => panic!("wrong variant"),
        }
    }

    #[test]
    fn restart_replaces() {
        let mut reg = TweenRegistry::new();
        reg.start(
            TweenTarget::SurfaceOpacity("bar".into()),
            TweenValue::Float(0.0),
            TweenValue::Float(1.0),
            500,
            torx_style::transitions::Easing::Linear,
        );
        reg.start(
            TweenTarget::SurfaceOpacity("bar".into()),
            TweenValue::Float(1.0),
            TweenValue::Float(0.0),
            500,
            torx_style::transitions::Easing::Linear,
        );
        assert_eq!(reg.len(), 1, "same target replaces");
    }
}

impl TweenRegistry {
    /// Test helper: evaluate a target's value at an arbitrary time without
    /// mutating the clock.
    #[doc(hidden)]
    pub fn value_at_probe(&self, target: &TweenTarget, now_ms: u32) -> f32 {
        match self.active.get(target).and_then(|t| t.value_at(now_ms)) {
            Some(TweenValue::Float(f)) => f,
            _ => f32::NAN,
        }
    }
}
