//! System services for Torx. v0.1 implements the services that need no
//! D-Bus daemon: desktop entries, icon lookup, battery (sysfs) and the
//! clock. The D-Bus-backed services are stubs and will be lazy: a
//! connection exists only while a widget needs it.

pub mod appmenu;
pub mod audio;
pub mod bluetooth;
pub mod clock;
pub mod dbus;
pub mod desktop_entries;
pub mod icons;
pub mod logind;
pub mod network;
pub mod notifications;
pub mod power;
pub mod registry;
pub mod timezone;
pub mod tray;

pub use desktop_entries::{DesktopEntry, DesktopIndex};
pub use icons::{find_icon_path, load_icon, IconBitmap};
pub use power::{read_battery, BatteryInfo};
pub use registry::Services;
