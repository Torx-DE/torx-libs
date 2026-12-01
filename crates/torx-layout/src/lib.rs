//! Pure layout engines for the Torx desktop. Engines never touch Wayland
//! protocol objects: they map [`types::WindowInfo`] to
//! [`engine::Placement`], which keeps them unit-testable and lets mode
//! switching swap engines freely. v0.1 ships the floating engine used by
//! Dock mode; tiling and strip are stubs returning
//! [`LayoutError::NotImplemented`].

pub mod engine;
pub mod floating;
pub mod gaps;
pub mod strip;
pub mod tiling;
pub mod types;

/// A stable identifier for a window across the whole compositor.
pub type WindowId = u64;

pub use engine::{LayoutEngine, Placement, WindowInfo};
pub use types::{Point, Rect, ResizeEdge, Size, Vector};
