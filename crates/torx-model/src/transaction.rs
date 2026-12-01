//! Mode-switch transactions. The compositor drives the actual protocol
//! steps; this module keeps the bookkeeping honest: snapshot the current
//! mode's slices, derive missing slices for the target, and roll back
//! cleanly if the switch is aborted.

use crate::derive;
use crate::events::ModelEvent;
use crate::mode::Mode;
use crate::store::WindowStore;
use torx_layout::Rect;

/// A switch in progress.
#[derive(Debug)]
pub struct ModeTransaction {
    from: Mode,
    to: Mode,
    /// Dock slices snapshotted before the switch, for restore-on-failure.
    dock_backup: Vec<(torx_layout::WindowId, Option<crate::per_mode::DockSlice>)>,
    /// Set by commit(); read by the compositor to distinguish paths.
    #[allow(dead_code)]
    committed: bool,
}

impl ModeTransaction {
    /// Begin a transaction: snapshot slices of `from` for every window.
    pub fn begin(store: &mut WindowStore, from: Mode, to: Mode) -> ModeTransaction {
        let dock_backup = store
            .iter()
            .map(|w| (w.id, w.per_mode.dock))
            .collect();
        ModeTransaction { from, to, dock_backup, committed: false }
    }

    /// Derive missing dock slices for every window entering dock mode.
    /// `fallback` produces the cascaded default rectangle.
    pub fn prepare_dock(&mut self, store: &mut WindowStore, fallback: Rect) {
        let ids: Vec<_> = store.ids().collect();
        for id in ids {
            if let Some(w) = store.get_mut(id) {
                derive::ensure_slices(w, fallback);
            }
        }
    }

    /// Commit: mark done and emit the switch event.
    pub fn commit(self, store: &mut WindowStore) {
        let ModeTransaction { from, to, .. } = self;
        store.events.push(ModelEvent::ModeSwitched { from, to });
        // committed flag folded away, the value is consumed by move.
    }

    /// Roll back: restore the snapshotted dock slices.
    pub fn rollback(self, store: &mut WindowStore) {
        let ModeTransaction { dock_backup, .. } = self;
        for (id, slice) in dock_backup {
            if let Some(w) = store.get_mut(id) {
                w.per_mode.dock = slice;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::window::WindowState;

    fn store_with_two() -> WindowStore {
        let mut s = WindowStore::new();
        let a = s.allocate_id();
        let b = s.allocate_id();
        s.insert(WindowState::new(a, "a", "a", 1, 0));
        s.insert(WindowState::new(b, "b", "b", 1, 0));
        s
    }

    #[test]
    fn prepare_derives_missing_slices() {
        let mut store = store_with_two();
        let mut tx = ModeTransaction::begin(&mut store, Mode::Classic, Mode::Dock);
        tx.prepare_dock(&mut store, Rect::new(0, 0, 800, 600));
        for w in store.iter() {
            assert!(w.per_mode.dock.is_some());
        }
        tx.commit(&mut store);
    }

    #[test]
    fn rollback_restores_snapshots() {
        let mut store = store_with_two();
        let mut tx = ModeTransaction::begin(&mut store, Mode::Dock, Mode::Classic);
        // Simulate the engine mangling slices during the switch.
        let ids: Vec<_> = store.ids().collect();
        for id in ids {
            if let Some(w) = store.get_mut(id) {
                w.per_mode.set_dock(crate::per_mode::DockSlice {
                    rect: Rect::new(1, 1, 1, 1),
                    maximized: true,
                });
            }
        }
        tx.rollback(&mut store);
        for w in store.iter() {
            assert!(w.per_mode.dock.is_none(), "snapshot restored absence");
        }
    }

    #[test]
    fn commit_emits_event() {
        let mut store = store_with_two();
        let tx = ModeTransaction::begin(&mut store, Mode::Dock, Mode::Classic);
        tx.commit(&mut store);
        let events: Vec<_> = store.events.drain().collect();
        assert!(events.iter().any(|e| matches!(
            e,
            ModelEvent::ModeSwitched { from: Mode::Dock, to: Mode::Classic }
        )));
    }
}
