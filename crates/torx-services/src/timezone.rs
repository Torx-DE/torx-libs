//! Timezone resolution. v0.1 relies on the libc timezone through chrono's
//! Local; per-zone display arrives with the logind/timedated service.

/// The timezone identifier in use (best effort; informational only).
pub fn current_zone() -> Option<String> {
    if let Ok(tz) = std::env::var("TZ") {
        if !tz.is_empty() {
            return Some(tz);
        }
    }
    // Readlink /etc/localtime: e.g. .../zoneinfo/Europe/Berlin
    let link = std::fs::read_link("/etc/localtime").ok()?;
    let s = link.to_string_lossy();
    s.split("zoneinfo/").nth(1).map(str::to_string)
}
