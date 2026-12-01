//! Shared window model for the Torx desktop. Every mode reads and
//! writes the same persistent records, so switching modes never loses
//! information: each mode owns only its own slice of
//! [`per_mode::PerModeState`], and slices for other modes are derived
//! lazily on first switch (see [`derive`]).

pub mod derive;
pub mod events;
pub mod focus;
pub mod mode;
pub mod per_mode;
pub mod store;
pub mod transaction;
pub mod window;
pub mod workspace;

pub use mode::Mode;
pub use store::WindowStore;
pub use window::WindowState;
pub use workspace::WorkspaceId;
