//! Derivation rules when a window first enters a mode without a slice
//! (design doc, section 6.3).

use crate::per_mode::{ClassicSlice, DockSlice, PerModeState, StripSlice, TilingSlice};
use crate::window::WindowState;
use torx_layout::Rect;

/// Derive the Dock slice from whatever information exists: keep the
/// Classic slice's rectangle when present (the two floating modes agree
/// by design), otherwise place at `fallback` (the cascaded default from
/// the engine).
pub fn derive_dock(win: &WindowState, fallback: Rect) -> DockSlice {
    if let Some(classic) = win.per_mode.classic {
        DockSlice { rect: classic.rect, maximized: classic.maximized }
    } else {
        DockSlice { rect: fallback, maximized: false }
    }
}

/// Derive the Classic slice (same rules, mirrored).
pub fn derive_classic(win: &WindowState, fallback: Rect) -> ClassicSlice {
    if let Some(dock) = win.per_mode.dock {
        ClassicSlice { rect: dock.rect, z_order: 0, maximized: dock.maximized }
    } else {
        ClassicSlice { rect: fallback, z_order: 0, maximized: false }
    }
}

/// Derive the Tiling slice: order by focus (the engine inserts in focus
/// order; the slice stores the ratio the window enters with).
pub fn derive_tiling(_win: &WindowState, _focus_rank: usize, _total: usize) -> TilingSlice {
    TilingSlice {
        tree_path: String::new(),
        split_ratio: 0.5,
    }
}

/// Derive the Strip slice: one column per window in focus order, default
/// column width.
pub fn derive_strip(_win: &WindowState, column_index: u32, default_width: u32) -> StripSlice {
    StripSlice { column_index, column_width: default_width, row_in_column: 0 }
}

/// Fill any missing slices for a window entering `mode`-adjacent storage.
/// Used by the switch transaction before engines rearrange.
pub fn ensure_slices(win: &mut WindowState, dock_fallback: Rect) {
    if win.per_mode.dock.is_none() {
        win.per_mode.set_dock(derive_dock(win, dock_fallback));
    }
}

/// Load a slice from persistent state into the engine's terms.
pub fn dock_slice_of(win: &WindowState) -> Option<DockSlice> {
    win.per_mode.dock
}

/// Test helper: an all-empty per-mode state.
pub fn empty() -> PerModeState {
    PerModeState::default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window() -> WindowState {
        WindowState::new(1, "foot", "foot", 1, 0)
    }

    #[test]
    fn dock_from_classic_keeps_rect() {
        let mut w = window();
        w.per_mode.set_classic(ClassicSlice { rect: Rect::new(20, 30, 200, 150), z_order: 0, maximized: false });
        let d = derive_dock(&w, Rect::new(0, 0, 800, 600));
        assert_eq!(d.rect, Rect::new(20, 30, 200, 150));
    }

    #[test]
    fn dock_fallback_when_nothing_known() {
        let w = window();
        let d = derive_dock(&w, Rect::new(0, 0, 800, 600));
        assert_eq!(d.rect, Rect::new(0, 0, 800, 600));
        assert!(!d.maximized);
    }

    #[test]
    fn ensure_slices_is_idempotent() {
        let mut w = window();
        ensure_slices(&mut w, Rect::new(0, 0, 800, 600));
        let first = w.per_mode.dock;
        ensure_slices(&mut w, Rect::new(50, 50, 800, 600));
        assert_eq!(w.per_mode.dock, first);
    }

    #[test]
    fn strip_gets_focused_columns() {
        let w = window();
        let s = derive_strip(&w, 3, 640);
        assert_eq!(s.column_index, 3);
        assert_eq!(s.column_width, 640);
    }
}
