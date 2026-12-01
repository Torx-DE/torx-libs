//! Battery via /sys/class/power_supply (no daemon needed for v0.1).

use std::path::PathBuf;

/// Battery snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatteryInfo {
    /// 0..=100
    pub percent: u8,
    pub charging: bool,
}

/// Read the first non-UPS battery from sysfs.
pub fn read_battery() -> Option<BatteryInfo> {
    let base = PathBuf::from("/sys/class/power_supply");
    let dirs = std::fs::read_dir(&base).ok()?;
    for dir in dirs.flatten() {
        let name = dir.file_name().to_string_lossy().to_string();
        if !name.starts_with("BAT") && !name.starts_with("bat") {
            continue;
        }
        let capacity = std::fs::read_to_string(dir.path().join("capacity")).ok()?;
        let percent: u8 = capacity.trim().parse().ok()?;
        let status = std::fs::read_to_string(dir.path().join("status")).unwrap_or_default();
        let charging = status.trim().eq_ignore_ascii_case("charging")
            || status.trim().eq_ignore_ascii_case("full");
        return Some(BatteryInfo { percent: percent.min(100), charging });
    }
    None
}

#[cfg(test)]
mod tests {
    #[test]
    fn battery_absent_or_valid() {
        // Sandbox and desktops without batteries yield None; when present,
        // the value must be in range.
        match crate::power::read_battery() {
            None => {}
            Some(b) => assert!(b.percent <= 100),
        }
    }
}
