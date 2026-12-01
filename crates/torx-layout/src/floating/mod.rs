//! The floating / stacking engine behind Dock mode (macOS-style).
//! Windows keep user-chosen rectangles and stack by z-order; new windows
//! never move or resize existing ones. Maximize and minimize are
//! remembered per window so toggling restores the user's rectangle
//! exactly.

pub mod snap;
pub mod stacking;

pub use stacking::{FloatingEngine, FloatingWindow};
