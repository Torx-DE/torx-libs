//! The stacking state machine for floating windows: per-window
//! rectangles, the z-order list and the maximize/minimize bookkeeping.
//! Pure data; the compositor maps results onto Wayland configure events.

use std::collections::HashMap;

use crate::engine::{LayoutEngine, Placement, WindowInfo};
use crate::types::Rect;
use crate::WindowId;

/// One floating window's persistent layout slice (design doc, section 6.2,
/// `per_mode.dock`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FloatingWindow {
    pub id: WindowId,
    /// The user-chosen (or derived) rectangle. Restored on unmaximize.
    pub rect: Rect,
    pub maximized: bool,
    pub minimized: bool,
    /// Rectangle saved while maximized.
    restore_rect: Option<Rect>,
}

impl FloatingWindow {
    pub fn new(id: WindowId, rect: Rect) -> Self {
        Self { id, rect, maximized: false, minimized: false, restore_rect: None }
    }

    /// The rectangle to restore when unmaximizing.
    pub fn restore_rect(&self) -> Rect {
        self.restore_rect.unwrap_or(self.rect)
    }
}

/// Floating layout engine state.
#[derive(Debug, Clone, Default)]
pub struct FloatingEngine {
    windows: HashMap<WindowId, FloatingWindow>,
    /// Stacking order, bottom to top.
    stack: Vec<WindowId>,
}

/// Default size for a newly created window when the client has no opinion
/// (640x400 is the classic default; macOS-style windows are portrait-ish).
pub const DEFAULT_WINDOW_SIZE: (u32, u32) = (720, 480);

/// Cascade offset applied to each subsequent new window so they do not
/// perfectly overlap.
pub const CASCADE_STEP: i32 = 28;

impl FloatingEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn contains(&self, id: WindowId) -> bool {
        self.windows.contains_key(&id)
    }

    pub fn window(&self, id: WindowId) -> Option<&FloatingWindow> {
        self.windows.get(&id)
    }

    /// Mutable access for the compositor to sync protocol-driven moves.
    pub fn window_mut(&mut self, id: WindowId) -> Option<&mut FloatingWindow> {
        self.windows.get_mut(&id)
    }

    /// Bottom-to-top stacking order.
    pub fn stack(&self) -> &[WindowId] {
        &self.stack
    }

    /// Register a new window with an explicit rectangle, raised to the top.
    pub fn add(&mut self, id: WindowId, rect: Rect) {
        self.windows.insert(id, FloatingWindow::new(id, rect));
        self.stack.push(id);
    }

    /// Register a new window using a cascading default placement inside
    /// `area`, raised to the top. Returns the rectangle assigned.
    pub fn add_cascaded(&mut self, id: WindowId, area: Rect, preferred: Option<(u32, u32)>) -> Rect {
        let (w, h) = preferred.unwrap_or(DEFAULT_WINDOW_SIZE);
        let w = w.min(area.w);
        let h = h.min(area.h);
        let idx = self.stack.len() as i32;
        let x = area.x + (idx * CASCADE_STEP).rem_euclid((area.w as i32 - w as i32).max(1));
        let y = area.y + (idx * CASCADE_STEP).rem_euclid((area.h as i32 - h as i32).max(1));
        let rect = Rect::new(x, y, w, h).clamp_to(area);
        self.add(id, rect);
        rect
    }

    /// Remove a window entirely.
    pub fn remove(&mut self, id: WindowId) {
        self.windows.remove(&id);
        self.stack.retain(|&w| w != id);
    }

    /// Raise a window to the top of the stack. Unminimizes it.
    pub fn focus(&mut self, id: WindowId) {
        if let Some(w) = self.windows.get_mut(&id) {
            if w.minimized {
                w.minimized = false;
            }
        }
        if let Some(pos) = self.stack.iter().position(|&w| w == id) {
            let id = self.stack.remove(pos);
            self.stack.push(id);
        }
    }

    /// Current focused window (top of stack), skipping minimized windows.
    pub fn focused(&self) -> Option<WindowId> {
        self.stack.iter().rev().copied().find(|&id| {
            self.windows.get(&id).map(|w| !w.minimized).unwrap_or(false)
        })
    }

    /// Cycle focus to the next non-minimized window in reverse stacking
    /// order (the behaviour of cmd+tab style switchers).
    pub fn cycle_focus(&mut self) -> Option<WindowId> {
        let focused = self.focused()?;
        let candidates: Vec<WindowId> = self
            .stack
            .iter()
            .rev()
            .copied()
            .filter(|&id| self.windows.get(&id).map(|w| !w.minimized).unwrap_or(false))
            .collect();
        if candidates.len() < 2 {
            return Some(focused);
        }
        // Move the focused window to the bottom of the stack. The next
        // non-minimized window below it becomes the new top, the expected
        // cmd+tab ordering.
        if let Some(pos) = self.stack.iter().position(|&w| w == focused) {
            let f = self.stack.remove(pos);
            self.stack.insert(0, f);
        }
        self.focused()
    }

    /// Move a window by a delta. Falls back to the given fallback position
    /// when the window is unknown.
    pub fn move_by(&mut self, id: WindowId, dx: i32, dy: i32) {
        if let Some(w) = self.windows.get_mut(&id) {
            if w.maximized {
                // Dragging a maximized window unmaximizes it under the
                // cursor (macOS behaviour).
                let restore = w.restore_rect();
                let w_px = restore.w;
                let h_px = restore.h;
                let x = restore.x + dx;
                let y = restore.y + dy;
                w.maximized = false;
                w.restore_rect = None;
                w.rect = Rect::new(x, y, w_px, h_px);
            } else {
                w.rect = w.rect.translate(crate::types::Vector::new(dx, dy));
            }
        }
    }

    /// Set the absolute position (used by drags with snapping).
    pub fn set_position(&mut self, id: WindowId, x: i32, y: i32) {
        if let Some(w) = self.windows.get_mut(&id) {
            if w.maximized {
                let restore = w.restore_rect();
                w.maximized = false;
                w.restore_rect = None;
                w.rect = Rect::new(x, y, restore.w, restore.h);
            } else {
                let r = w.rect;
                w.rect = Rect::new(x, y, r.w, r.h);
            }
        }
    }

    /// Apply a resize against one edge, honouring minimum size.
    /// Returns the resulting rect, or `None` when the window is unknown or
    /// is not resizable.
    pub fn resize_edge(
        &mut self,
        id: WindowId,
        edge: crate::types::ResizeEdge,
        dx: i32,
        dy: i32,
        min_size: (u32, u32),
    ) -> Option<Rect> {
        let w = self.windows.get_mut(&id)?;
        if w.maximized {
            return Some(w.rect);
        }
        let r = w.rect;
        let (min_w, min_h) = (min_size.0.max(1), min_size.1.max(1));
        let mut new_r = r;
        if edge.dx() != 0 {
            let target_w = (r.w as i32 + edge.dx() * dx).max(min_w as i32) as u32;
            new_r.w = target_w;
            if edge.dx() < 0 {
                // Left edge: keep the right edge fixed.
                new_r.x = r.right() - target_w as i32;
            }
        }
        if edge.dy() != 0 {
            let target_h = (r.h as i32 + edge.dy() * dy).max(min_h as i32) as u32;
            new_r.h = target_h;
            if edge.dy() < 0 {
                new_r.y = r.bottom() - target_h as i32;
            }
        }
        w.rect = new_r;
        Some(new_r)
    }

    /// Toggle maximize inside `area`.
    pub fn toggle_maximize(&mut self, id: WindowId, area: Rect) {
        if let Some(w) = self.windows.get_mut(&id) {
            if w.maximized {
                let restore = w.restore_rect();
                w.maximized = false;
                w.restore_rect = None;
                w.rect = restore;
            } else {
                w.restore_rect = Some(w.rect);
                w.maximized = true;
                w.rect = area;
            }
        }
    }

    /// Set (not toggle) the maximized state.
    pub fn set_maximized(&mut self, id: WindowId, on: bool, area: Rect) {
        let is_max = self.windows.get(&id).map(|w| w.maximized).unwrap_or(false);
        if is_max != on {
            self.toggle_maximize(id, area);
        }
    }

    /// Minimize (Dock mode: window flies into the dock, design doc 6.1).
    pub fn minimize(&mut self, id: WindowId) {
        if let Some(w) = self.windows.get_mut(&id) {
            w.minimized = true;
        }
    }

    /// Unminimize, raising the window back to the top.
    pub fn unminimize(&mut self, id: WindowId) {
        self.focus(id);
    }

    /// Windows currently minimized, in stacking order.
    pub fn minimized(&self) -> Vec<WindowId> {
        self.stack
            .iter()
            .copied()
            .filter(|&id| self.windows.get(&id).map(|w| w.minimized).unwrap_or(false))
            .collect()
    }

    /// Read-only access for persistence into the window model.
    pub fn iter(&self) -> impl Iterator<Item = &FloatingWindow> {
        self.windows.values()
    }
}

impl LayoutEngine for FloatingEngine {
    /// Produce placements for the current state. `windows` acts as a filter:
    /// only windows present in it are placed (the compositor passes the
    /// windows alive on this workspace).
    fn arrange(&mut self, windows: &[WindowInfo], area: Rect) -> Vec<Placement> {
        let mut placements = Vec::with_capacity(windows.len());
        for (z, &id) in self.stack.iter().enumerate() {
            let Some(state) = self.windows.get(&id) else { continue };
            let Some(_info) = windows.iter().find(|w| w.id == id) else { continue };
            if state.minimized {
                placements.push(Placement { id, rect: state.rect, z: z as u32, visible: false });
                continue;
            }
            let rect = if state.maximized { area } else { state.rect };
            placements.push(Placement { id, rect, z: z as u32, visible: true });
        }
        placements
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::ResizeEdge;

    fn area() -> Rect {
        Rect::new(0, 0, 1920, 1080)
    }

    #[test]
    fn add_focus_order() {
        let mut e = FloatingEngine::new();
        e.add(1, Rect::new(0, 0, 100, 100));
        e.add(2, Rect::new(10, 10, 100, 100));
        assert_eq!(e.stack(), &[1, 2]);
        assert_eq!(e.focused(), Some(2));
        e.focus(1);
        assert_eq!(e.stack(), &[2, 1]);
        assert_eq!(e.focused(), Some(1));
    }

    #[test]
    fn add_cascaded_stays_inside_area() {
        let mut e = FloatingEngine::new();
        let mut last = Rect::ZERO;
        for i in 0..20u64 {
            let r = e.add_cascaded(100 + i, area(), None);
            assert!(area().contains_rect(r), "window {i} outside area: {r}");
            assert_ne!(r, last, "cascade repeated the same rect at {i}");
            last = r;
        }
    }

    #[test]
    fn remove_cleans_both_maps() {
        let mut e = FloatingEngine::new();
        e.add(1, Rect::ZERO);
        e.add(2, Rect::ZERO);
        e.remove(1);
        assert!(!e.contains(1));
        assert_eq!(e.stack(), &[2]);
    }

    #[test]
    fn resize_left_edge_keeps_right_fixed() {
        let mut e = FloatingEngine::new();
        e.add(1, Rect::new(100, 100, 200, 150));
        let r = e
            .resize_edge(1, ResizeEdge::Left, 30, 0, (100, 80))
            .unwrap();
        assert_eq!(r, Rect::new(130, 100, 170, 150));
    }

    #[test]
    fn resize_honours_min_size() {
        let mut e = FloatingEngine::new();
        e.add(1, Rect::new(0, 0, 200, 150));
        let r = e
            .resize_edge(1, ResizeEdge::BottomRight, -500, -500, (100, 80))
            .unwrap();
        assert_eq!(r.size(), crate::types::Size::new(100, 80));
    }

    #[test]
    fn maximize_restores_previous_rect() {
        let mut e = FloatingEngine::new();
        e.add(1, Rect::new(50, 40, 300, 200));
        e.toggle_maximize(1, area());
        assert_eq!(e.window(1).unwrap().rect, area());
        e.toggle_maximize(1, area());
        assert_eq!(e.window(1).unwrap().rect, Rect::new(50, 40, 300, 200));
    }

    #[test]
    fn drag_unmaximizes_under_cursor() {
        let mut e = FloatingEngine::new();
        e.add(1, Rect::new(500, 300, 400, 300));
        e.toggle_maximize(1, area());
        e.move_by(1, 120, 80);
        let w = e.window(1).unwrap();
        assert!(!w.maximized);
        assert_eq!(w.rect, Rect::new(620, 380, 400, 300));
    }

    #[test]
    fn minimized_windows_skip_focus_but_survive() {
        let mut e = FloatingEngine::new();
        e.add(1, Rect::ZERO);
        e.add(2, Rect::ZERO);
        e.minimize(2);
        assert_eq!(e.focused(), Some(1));
        assert_eq!(e.minimized(), vec![2]);
        e.cycle_focus();
        assert_eq!(e.focused(), Some(1), "cycle with one candidate keeps it");
        e.unminimize(2);
        assert_eq!(e.focused(), Some(2));
    }

    #[test]
    fn arrange_respects_stack_and_visibility() {
        let mut e = FloatingEngine::new();
        e.add(1, Rect::new(0, 0, 100, 100));
        e.add(2, Rect::new(10, 10, 100, 100));
        e.minimize(1);
        let infos = vec![
            WindowInfo { id: 1, rect: Rect::ZERO, min_size: (1, 1), maximized: false, minimized: true, resizable: true },
            WindowInfo { id: 2, rect: Rect::ZERO, min_size: (1, 1), maximized: false, minimized: false, resizable: true },
        ];
        let placements = e.arrange(&infos, area());
        let p1 = placements.iter().find(|p| p.id == 1).unwrap();
        let p2 = placements.iter().find(|p| p.id == 2).unwrap();
        assert!(!p1.visible);
        assert!(p2.visible);
        assert!(p2.z > p1.z);
        assert_eq!(p2.rect, Rect::new(10, 10, 100, 100));
    }

    #[test]
    fn cycle_focus_rotates_stack() {
        let mut e = FloatingEngine::new();
        e.add(1, Rect::ZERO);
        e.add(2, Rect::ZERO);
        e.add(3, Rect::ZERO);
        assert_eq!(e.focused(), Some(3));
        let next = e.cycle_focus().unwrap();
        assert_eq!(next, 2, "cycle moves focus to the window below the top");
        assert_eq!(e.focused(), Some(2));
    }
}
