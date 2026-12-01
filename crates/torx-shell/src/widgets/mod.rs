//! Widget builders. Each returns an optional widget node for the current
//! state; containers (bar, dock) assemble them.

pub mod app_menu;
pub mod app_name;
pub mod battery;
pub mod bluetooth;
pub mod clock;
pub mod dock;
pub mod about;
pub mod launcher;
pub mod logo;
pub mod menu;
pub mod minimized;
pub mod settings;
pub mod mode_switcher;
pub mod network;
pub mod notifications;
pub mod splash;
pub mod separator;
pub mod tray;
pub mod volume;
pub mod workspaces;

pub use clock::build as build_clock;
pub use dock::build as build_dock;
pub use launcher::build as build_launcher;
pub use logo::build as build_logo;
pub use workspaces::build as build_workspaces;
