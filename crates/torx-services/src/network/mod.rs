//! Network state: milestone C8 (NetworkManager or iwd over D-Bus).

pub mod iwd;
pub mod networkmanager;

/// Milestone that implements this service.
pub const MILESTONE: &str = "C8";
