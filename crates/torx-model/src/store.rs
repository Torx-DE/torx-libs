//! The window store: id allocation and the map of live windows.

use crate::events::{EventBus, ModelEvent};
use crate::window::WindowState;
use crate::workspace::WorkspaceId;
use torx_layout::WindowId;
use std::collections::HashMap;

/// The authoritative set of windows. Ordering lives in the focus tracker
/// and per-mode engines; this is the single source of records.
#[derive(Debug, Default)]
pub struct WindowStore {
    windows: HashMap<WindowId, WindowState>,
    next_id: WindowId,
    pub events: EventBus,
}

impl WindowStore {
    pub fn new() -> Self {
        Self { windows: HashMap::new(), next_id: 1, events: EventBus::new() }
    }

    /// Allocate the next window id.
    pub fn allocate_id(&mut self) -> WindowId {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    /// Insert a fully constructed record.
    pub fn insert(&mut self, state: WindowState) {
        let id = state.id;
        self.windows.insert(id, state);
        self.events.push(ModelEvent::Opened(id));
    }

    /// Remove a window, returning it.
    pub fn remove(&mut self, id: WindowId) -> Option<WindowState> {
        let removed = self.windows.remove(&id);
        if removed.is_some() {
            self.events.push(ModelEvent::Closed(id));
        }
        removed
    }

    pub fn get(&self, id: WindowId) -> Option<&WindowState> {
        self.windows.get(&id)
    }

    pub fn get_mut(&mut self, id: WindowId) -> Option<&mut WindowState> {
        self.windows.get_mut(&id)
    }

    pub fn len(&self) -> usize {
        self.windows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.windows.is_empty()
    }

    pub fn ids(&self) -> impl Iterator<Item = WindowId> + '_ {
        self.windows.keys().copied()
    }

    pub fn iter(&self) -> impl Iterator<Item = &WindowState> {
        self.windows.values()
    }

    /// All windows on one workspace, unordered.
    pub fn on_workspace(&self, ws: WorkspaceId) -> Vec<WindowState> {
        let mut v: Vec<WindowState> = self
            .windows
            .values()
            .filter(|w| w.workspace == ws)
            .cloned()
            .collect();
        // Deterministic order for UI/tests: focus order (lower = more
        // recent), then id.
        v.sort_by_key(|w| (w.focus_order, w.id));
        v
    }

    /// Move a window to another workspace, emitting the event.
    pub fn move_to_workspace(&mut self, id: WindowId, to: WorkspaceId) {
        if let Some(w) = self.windows.get_mut(&id) {
            if w.workspace != to {
                w.workspace = to;
                self.events.push(ModelEvent::WorkspaceChanged { window: id, to });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_monotonic() {
        let mut s = WindowStore::new();
        assert_eq!(s.allocate_id(), 1);
        assert_eq!(s.allocate_id(), 2);
    }

    #[test]
    fn insert_remove_emit_events() {
        let mut s = WindowStore::new();
        let id = s.allocate_id();
        s.insert(WindowState::new(id, "foot", "foot", 1, 0));
        assert!(s.events.len() >= 1);
        assert!(s.remove(id).is_some());
        assert_eq!(s.len(), 0);
    }

    #[test]
    fn workspace_filtering_is_deterministic() {
        let mut s = WindowStore::new();
        let a = s.allocate_id();
        let b = s.allocate_id();
        s.insert(WindowState::new(a, "a", "a", 1, 5));
        s.insert(WindowState::new(b, "b", "b", 1, 1));
        let on_ws = s.on_workspace(1);
        assert_eq!(on_ws[0].id, b, "more recently focused first");
        assert_eq!(on_ws[1].id, a);
    }
}
