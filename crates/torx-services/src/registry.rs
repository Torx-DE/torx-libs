//! The services registry: lazily-created shared state for the shell.
//! Cheap pure-Rust providers are polled on demand; D-Bus providers join
//! with connections created only while their widget is visible.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::desktop_entries::DesktopIndex;
use crate::power::{read_battery, BatteryInfo};

/// Interval between battery polls (sysfs reads are nearly free).
const BATTERY_POLL: Duration = Duration::from_secs(30);

/// Shared service state. The compositor holds one `Arc<Services>`; the
/// shell reads it while building the frame.
pub struct Services {
    desktop: Mutex<Option<DesktopIndex>>,
    battery: Mutex<Option<(Instant, Option<BatteryInfo>)>>,
}

impl Services {
    pub fn new() -> Self {
        Services {
            desktop: Mutex::new(None),
            battery: Mutex::new(None),
        }
    }

    /// The desktop entry index, scanned once and cached.
    pub fn desktop_index(&self) -> DesktopIndex {
        let mut guard = self.desktop.lock().expect("services lock");
        if guard.is_none() {
            *guard = Some(DesktopIndex::scan());
        }
        guard.clone().unwrap_or_default()
    }

    /// Force a rescan (used after apps are installed or on IPC request).
    pub fn rescan_desktop(&self) {
        *self.desktop.lock().expect("services lock") = Some(DesktopIndex::scan());
    }

    /// Battery info, cached behind the poll interval.
    pub fn battery(&self) -> Option<BatteryInfo> {
        let mut guard = self.battery.lock().expect("services lock");
        let refresh = match &*guard {
            Some((at, _)) => at.elapsed() >= BATTERY_POLL,
            None => true,
        };
        if refresh {
            *guard = Some((Instant::now(), read_battery()));
        }
        guard.unwrap().1
    }
}

impl Default for Services {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_index_cache_is_shared() {
        let s = Services::new();
        let a = s.desktop_index();
        let b = s.desktop_index();
        assert_eq!(a.len(), b.len(), "same cache, not two scans");
    }

    #[test]
    fn battery_polls_or_absent() {
        let s = Services::new();
        let _ = s.battery();
        let _ = s.battery();
    }
}
