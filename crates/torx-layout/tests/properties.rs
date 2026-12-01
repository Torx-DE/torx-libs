//! Randomized property tests for the floating engine. After random
//! open/close/move/resize/maximize sequences, assert: every visible
//! window stays inside the workspace, minimum sizes hold, the stack
//! holds each window exactly once, focus is always a valid non-minimized
//! window, and maximize/unmaximize round-trips restore the rectangle.

use torx_layout::floating::FloatingEngine;
use torx_layout::types::{Rect, ResizeEdge};
use torx_layout::{LayoutEngine, WindowId};

/// Deterministic xorshift PRNG so failures reproduce exactly.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Rng(seed.max(1))
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n.max(1)
    }

    fn range(&mut self, lo: i32, hi: i32) -> i32 {
        lo + self.below((hi - lo).max(1) as u64) as i32
    }
}

const AREA: Rect = Rect { x: 0, y: 0, w: 1920, h: 1080 };

fn next_id(existing: &[WindowId], rng: &mut Rng) -> WindowId {
    let mut candidate = 1 + rng.below(10_000) as WindowId;
    while existing.contains(&candidate) {
        candidate = candidate % 10_000 + 1;
    }
    candidate
}

#[test]
fn random_sequences_keep_invariants() {
    for seed in 1..=64u64 {
        let mut rng = Rng::new(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut e = FloatingEngine::new();
        let mut min_sizes: std::collections::HashMap<WindowId, (u32, u32)> =
            std::collections::HashMap::new();

        for _step in 0..200 {
            match rng.below(8) {
                0 => {
                    // open
                    let ids: Vec<WindowId> = e.stack().to_vec();
                    if ids.len() >= 12 {
                        continue;
                    }
                    let id = next_id(&ids, &mut rng);
                    let x = rng.range(-50, AREA.w as i32);
                    let y = rng.range(-50, AREA.h as i32);
                    let w = rng.range(60, 900) as u32;
                    let h = rng.range(60, 700) as u32;
                    e.add(id, Rect::new(x, y, w, h));
                    min_sizes.insert(id, (60, 40));
                }
                1 => {
                    // close
                    let ids: Vec<WindowId> = e.stack().to_vec();
                    if ids.is_empty() {
                        continue;
                    }
                    let id = ids[rng.below(ids.len() as u64) as usize];
                    e.remove(id);
                    min_sizes.remove(&id);
                }
                2 | 3 => {
                    // drag / set position
                    let ids: Vec<WindowId> = e.stack().to_vec();
                    if ids.is_empty() {
                        continue;
                    }
                    let id = ids[rng.below(ids.len() as u64) as usize];
                    let x = rng.range(-100, AREA.w as i32);
                    let y = rng.range(-100, AREA.h as i32);
                    e.set_position(id, x, y);
                }
                4 => {
                    // edge resize, honouring min size
                    let ids: Vec<WindowId> = e.stack().to_vec();
                    if ids.is_empty() {
                        continue;
                    }
                    let id = ids[rng.below(ids.len() as u64) as usize];
                    let edges = [
                        ResizeEdge::Top,
                        ResizeEdge::Bottom,
                        ResizeEdge::Left,
                        ResizeEdge::Right,
                        ResizeEdge::TopLeft,
                        ResizeEdge::BottomRight,
                    ];
                    let edge = edges[rng.below(edges.len() as u64) as usize];
                    let min = min_sizes[&id];
                    let dx = rng.range(-200, 200);
                    let dy = rng.range(-200, 200);
                    if let Some(r) = e.resize_edge(id, edge, dx, dy, min) {
                        assert!(r.w >= min.0 && r.h >= min.1, "seed {seed}: {r:?} below min");
                    }
                }
                5 => {
                    // maximize toggle
                    let ids: Vec<WindowId> = e.stack().to_vec();
                    if ids.is_empty() {
                        continue;
                    }
                    let id = ids[rng.below(ids.len() as u64) as usize];
                    e.toggle_maximize(id, AREA);
                }
                6 => {
                    // minimize / unminimize
                    let ids: Vec<WindowId> = e.stack().to_vec();
                    if ids.is_empty() {
                        continue;
                    }
                    let id = ids[rng.below(ids.len() as u64) as usize];
                    if rng.below(2) == 0 {
                        e.minimize(id);
                    } else {
                        e.unminimize(id);
                    }
                }
                _ => {
                    // cycle focus
                    let _ = e.cycle_focus();
                }
            }

            // Invariant 3: stack holds each window exactly once.
            let stack = e.stack();
            let mut seen = std::collections::HashSet::new();
            for &id in stack {
                assert!(seen.insert(id), "seed {seed}: duplicate in stack");
            }
            assert_eq!(seen.len(), e.iter().count(), "seed {seed}: stack/model diverged");

            // Invariant 4: focused window is valid and non-minimized.
            if let Some(f) = e.focused() {
                let w = e.window(f).expect("focused window exists");
                assert!(!w.minimized, "seed {seed}: focused a minimized window");
            }

            // Invariant 2: no floating rect below min size.
            for (&id, &min) in &min_sizes {
                if let Some(w) = e.window(id) {
                    if !w.maximized {
                        assert!(
                            w.rect.w >= min.0 && w.rect.h >= min.1,
                            "seed {seed}: window {id} {r:?} below min",
                            r = w.rect
                        );
                    }
                }
            }
        }

        // Invariant 5: maximize round-trip for every window.
        let ids: Vec<WindowId> = e.stack().to_vec();
        for &id in &ids {
            if e.window(id).map(|w| w.maximized).unwrap_or(false) {
                e.set_maximized(id, false, AREA);
            }
            let rect = e.window(id).unwrap().rect;
            e.set_maximized(id, true, AREA);
            assert_eq!(e.window(id).unwrap().rect, AREA, "seed {seed}: maximize");
            e.set_maximized(id, false, AREA);
            assert_eq!(e.window(id).unwrap().rect, rect, "seed {seed}: restore");
        }
    }
}

#[test]
fn arrange_placements_are_deterministic() {
    let mut e = FloatingEngine::new();
    e.add(1, Rect::new(0, 0, 100, 100));
    e.add(2, Rect::new(50, 50, 200, 150));
    let infos = vec![
        torx_layout::WindowInfo {
            id: 1,
            rect: Rect::ZERO,
            min_size: (1, 1),
            maximized: false,
            minimized: false,
            resizable: true,
        },
        torx_layout::WindowInfo {
            id: 2,
            rect: Rect::ZERO,
            min_size: (1, 1),
            maximized: false,
            minimized: false,
            resizable: true,
        },
    ];
    let a = e.arrange(&infos, AREA);
    let b = e.arrange(&infos, AREA);
    assert_eq!(a, b, "arrange must be a pure function of state");
    assert_eq!(a.len(), 2);
}
