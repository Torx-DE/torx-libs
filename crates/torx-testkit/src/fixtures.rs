//! Shared fixtures.

use torx_model::{Mode, WindowState};

/// Build a small window set on one workspace for tests.
pub fn sample_workspace(count: u32) -> (torx_model::WindowStore, Vec<u64>) {
    let mut store = torx_model::WindowStore::new();
    let mut ids = Vec::new();
    for i in 0..count {
        let id = store.allocate_id();
        store.insert(WindowState::new(id, format!("app{i}"), format!("Window {i}"), 1, i as u64 + 1));
        ids.push(id);
    }
    (store, ids)
}

#[test]
fn mode_names_are_neutral() {
    assert_eq!(Mode::Dock.display(), "Dock");
}
