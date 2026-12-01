//! The single interface every layout engine implements (design doc, section 7).

use crate::types::Rect;
use crate::WindowId;

/// Errors layout engines can produce. Engines are pure, so errors are
/// value-level, not panics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayoutError {
    /// Engine not shipped yet (tiling = C2, strip = C4).
    NotImplemented(&'static str),
    /// The referenced window is not managed by this engine.
    UnknownWindow(WindowId),
}

impl std::fmt::Display for LayoutError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LayoutError::NotImplemented(what) => write!(f, "not implemented yet: {what}"),
            LayoutError::UnknownWindow(id) => write!(f, "unknown window {id}"),
        }
    }
}

impl std::error::Error for LayoutError {}

/// What a window should look like after an arrangement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement {
    pub id: WindowId,
    pub rect: Rect,
    /// Higher z is drawn on top. Floating engines assign the stacking order.
    pub z: u32,
    pub visible: bool,
}

/// Input the engine needs about a window. Kept deliberately tiny: the
/// compositor translates from the full window model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowInfo {
    pub id: WindowId,
    pub rect: Rect,
    pub min_size: (u32, u32),
    pub maximized: bool,
    pub minimized: bool,
    /// Fixed-size dialogs must not be resized by the engine.
    pub resizable: bool,
}

/// The layout engine contract. Pure functions in, placements out.
pub trait LayoutEngine {
    /// Produce the full arrangement for `area`.
    fn arrange(&mut self, windows: &[WindowInfo], area: Rect) -> Vec<Placement>;
}
