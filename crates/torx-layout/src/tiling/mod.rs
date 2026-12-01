//! Tiling layout engines. Intentionally unimplemented in v0.1: calling
//! them returns empty arrangements instead of panicking, so mode
//! switching code can be written against the real interface now.

pub mod bsp;
pub mod master_stack;
mod ops;
mod tree;

pub use bsp::BspEngine;
pub use master_stack::MasterStackEngine;
