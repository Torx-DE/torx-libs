//! Model events: what changed, for the shell and renderer to react to.

use crate::mode::Mode;
use crate::workspace::WorkspaceId;
use torx_layout::WindowId;

/// Coarse model events. The compositor emits them after applying protocol
/// changes; the shell rebuilds affected widgets instead of polling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelEvent {
    /// A window was created.
    Opened(WindowId),
    /// A window closed and its record was removed.
    Closed(WindowId),
    /// Title/app_id of a window changed.
    Titled(WindowId),
    /// Focus moved (possibly to none).
    Focused(Option<WindowId>),
    /// A window moved between workspaces.
    WorkspaceChanged { window: WindowId, to: WorkspaceId },
    /// Window state flags changed (minimized/fullscreen/urgent).
    StateChanged(WindowId),
    /// Geometry changed in the active mode.
    GeometryChanged(WindowId),
    /// The session mode changed.
    ModeSwitched { from: Mode, to: Mode },
    /// The active workspace changed.
    WorkspaceFocused(WorkspaceId),
}

/// Simple event sink for tests and the IPC log.
#[derive(Debug, Default)]
pub struct EventBus {
    events: Vec<ModelEvent>,
}

impl EventBus {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, ev: ModelEvent) {
        self.events.push(ev);
    }

    /// Drain all pending events in order.
    pub fn drain(&mut self) -> std::vec::IntoIter<ModelEvent> {
        std::mem::take(&mut self.events).into_iter()
    }

    pub fn len(&self) -> usize {
        self.events.len()
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drain_empties() {
        let mut bus = EventBus::new();
        bus.push(ModelEvent::Opened(1));
        bus.push(ModelEvent::Focused(Some(1)));
        assert_eq!(bus.len(), 2);
        let drained: Vec<_> = bus.drain().collect();
        assert_eq!(drained.len(), 2);
        assert!(bus.is_empty());
    }
}
