//! Strip layout engine (niri-style columns on an infinite strip). Not
//! implemented in v0.1: the module keeps the crate layout stable so the
//! engine can drop in without touching callers.

pub use column::ColumnEngine;
pub use scroll::NOT_IMPLEMENTED_IN_V0_1;
pub use viewport::Viewport;

mod column;
mod scroll;
mod viewport;
