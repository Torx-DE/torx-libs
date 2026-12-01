//! Per-mode geometry and state slices. Each mode owns only its own
//! slice, so toggling away and back restores the earlier arrangement
//! exactly. Missing slices are derived lazily on the first switch into
//! that mode (see [`crate::derive`]).

use torx_layout::Rect;

/// Dock mode slice: floating rectangle plus maximize state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DockSlice {
    pub rect: Rect,
    pub maximized: bool,
}

/// Classic mode slice: rectangle, z-order and maximize state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ClassicSlice {
    pub rect: Rect,
    pub z_order: u32,
    pub maximized: bool,
}

/// Tiling mode slice: position in the BSP/master-stack tree.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TilingSlice {
    /// Path in the tree, e.g. `0/1/0`. Engine-specific; kept opaque here.
    pub tree_path: String,
    pub split_ratio: f32,
}

/// Strip mode slice: column placement on the infinite strip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StripSlice {
    pub column_index: u32,
    pub column_width: u32,
    pub row_in_column: u32,
}

/// The per-mode slice container. `None` = not yet derived for that mode.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PerModeState {
    pub tiling: Option<TilingSlice>,
    pub classic: Option<ClassicSlice>,
    pub dock: Option<DockSlice>,
    pub strip: Option<StripSlice>,
}

impl PerModeState {
    /// Access the slice for `mode` in a match-friendly way.
    pub fn slice_dock(&self) -> Option<DockSlice> {
        self.dock
    }

    /// Store the dock slice.
    pub fn set_dock(&mut self, slice: DockSlice) {
        self.dock = Some(slice);
    }

    /// Access for the classic mode.
    pub fn set_classic(&mut self, slice: ClassicSlice) {
        self.classic = Some(slice);
    }

    /// Access for the tiling mode.
    pub fn set_tiling(&mut self, slice: TilingSlice) {
        self.tiling = Some(slice);
    }

    /// Access for the strip mode.
    pub fn set_strip(&mut self, slice: StripSlice) {
        self.strip = Some(slice);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slices_are_independent() {
        let mut pm = PerModeState::default();
        assert!(pm.dock.is_none());
        pm.set_dock(DockSlice { rect: Rect::new(10, 10, 100, 100), maximized: false });
        pm.set_classic(ClassicSlice { rect: Rect::ZERO, z_order: 1, maximized: false });
        assert_eq!(pm.slice_dock().unwrap().rect, Rect::new(10, 10, 100, 100));
        assert_eq!(pm.classic.unwrap().z_order, 1);
        assert!(pm.tiling.is_none(), "tiling slice stays absent until derived");
    }
}
