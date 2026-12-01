//! Focus tracking shared across modes.

use crate::workspace::WorkspaceId;
use torx_layout::WindowId;
use std::collections::HashMap;
use std::collections::VecDeque;

/// Focus history with the recency counter used to fill
/// [`crate::WindowState::focus_order`].
#[derive(Debug, Clone, Default)]
pub struct FocusTracker {
    stack: VecDeque<WindowId>,
    counter: u64,
    /// Per-window recency values survive window removal snapshots.
    orders: HashMap<WindowId, u64>,
}

impl FocusTracker {
    pub fn new() -> Self {
        Self::default()
    }

    /// Record that `id` received focus. Returns the assigned focus order.
    pub fn focus(&mut self, id: WindowId) -> u64 {
        self.counter += 1;
        self.orders.insert(id, self.counter);
        if let Some(pos) = self.stack.iter().position(|&w| w == id) {
            self.stack.remove(pos);
        }
        self.stack.push_front(id);
        self.counter
    }

    pub fn remove(&mut self, id: WindowId) {
        self.stack.retain(|&w| w != id);
        self.orders.remove(&id);
    }

    /// The currently focused window, if any.
    pub fn current(&self) -> Option<WindowId> {
        self.stack.front().copied()
    }

    /// Most-recently-focused windows on `workspace`, front = most recent.
    /// Windows filtered out here keep their global recency.
    pub fn recent_on(&self, workspace: WorkspaceId, on_workspace: &dyn Fn(WindowId) -> Option<WorkspaceId>) -> Vec<WindowId> {
        self.stack
            .iter()
            .copied()
            .filter(|&id| on_workspace(id) == Some(workspace))
            .collect()
    }

    /// The stored focus order for a window (0 = never focused).
    pub fn order_of(&self, id: WindowId) -> u64 {
        self.orders.get(&id).copied().unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focus_updates_recency() {
        let mut f = FocusTracker::new();
        f.focus(1);
        f.focus(2);
        assert_eq!(f.current(), Some(2));
        assert!(f.order_of(2) > f.order_of(1));
        f.focus(1);
        assert_eq!(f.current(), Some(1));
    }

    #[test]
    fn remove_forgets_window() {
        let mut f = FocusTracker::new();
        f.focus(1);
        f.remove(1);
        assert_eq!(f.current(), None);
        assert_eq!(f.order_of(1), 0);
    }

    #[test]
    fn recent_filters_by_workspace() {
        let mut f = FocusTracker::new();
        let mut ws = HashMap::new();
        ws.insert(1u64, 1u32);
        ws.insert(2u64, 2u32);
        f.focus(1);
        f.focus(2);
        let lookup = |id: WindowId| ws.get(&id).copied();
        assert_eq!(f.recent_on(1, &lookup), vec![1]);
        assert_eq!(f.recent_on(2, &lookup), vec![2]);
    }
}
