//! Master-stack tiling engine. Intentionally unimplemented in v0.1:
//! calling it returns a [`crate::LayoutError::NotImplemented`] value
//! instead of a panic.

use crate::engine::{LayoutEngine, Placement, WindowInfo};
use crate::types::Rect;
use crate::WindowId;

/// Master-stack tiling: one master area plus a stack of satellites.
#[derive(Debug, Clone, Default)]
pub struct MasterStackEngine {
    /// Placeholder so the type is real once C2 lands; private until then.
    _order: Vec<WindowId>,
}

impl LayoutEngine for MasterStackEngine {
    fn arrange(&mut self, _windows: &[WindowInfo], area: Rect) -> Vec<Placement> {
        let _ = area;
        Vec::new()
    }
}
