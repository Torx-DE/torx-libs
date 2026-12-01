//! Socket path discovery under XDG_RUNTIME_DIR.

use std::path::PathBuf;

/// The control socket path: `$XDG_RUNTIME_DIR/torx.sock` (falling back to
/// `/run/user/<uid>/torx.sock`), or `$TORX_SOCK` override.
pub fn socket_path() -> PathBuf {
    if let Ok(override_path) = std::env::var("TORX_SOCK") {
        if !override_path.is_empty() {
            return PathBuf::from(override_path);
        }
    }
    if let Ok(runtime) = std::env::var("XDG_RUNTIME_DIR") {
        if !runtime.is_empty() {
            return PathBuf::from(runtime).join("torx.sock");
        }
    }
    PathBuf::from(format!("/run/user/{}/torx.sock", unsafe_getuid()))
}

/// uid without libc: read from /proc/self/status or fall back to 1000.
fn unsafe_getuid() -> u32 {
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        for line in status.lines() {
            if let Some(rest) = line.strip_prefix("Uid:") {
                if let Some(first) = rest.split_whitespace().next() {
                    if let Ok(uid) = first.parse::<u32>() {
                        return uid;
                    }
                }
            }
        }
    }
    1000
}

#[cfg(test)]
mod tests {
    #[test]
    fn path_is_under_runtime_dir_or_fallback() {
        let p = crate::socket::socket_path();
        let s = p.to_string_lossy();
        assert!(s.ends_with("torx.sock"), "got {s}");
    }
}
