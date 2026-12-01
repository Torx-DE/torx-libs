//! BSP tiling engine. Not implemented in v0.1 (the floating engine ships
//! first); this module keeps the crate layout stable.

use crate::engine::{LayoutEngine, Placement, WindowInfo};
use crate::types::Rect;

/// BSP / master-stack hybrid placeholder. C2 fills in the real tree-backed
/// engine.
#[derive(Debug, Clone, Default)]
pub struct BspEngine;

impl LayoutEngine for BspEngine {
    fn arrange(&mut self, _windows: &[WindowInfo], _area: Rect) -> Vec<Placement> {
        Vec::new()
    }
}
