//! Clock formatting (chrono, local time).

use chrono::Local;

/// Default bar format: weekday, day, month, time, macOS-like.
pub const DEFAULT_FORMAT: &str = "%a %d %b  %H:%M";

/// Format the current local time. English month/day names keep the bar
/// locale-independent in v0.1 (the localized clock arrives with the
/// timezone/locale service).
pub fn format_now(format: &str) -> String {
    Local::now().format(format).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_contain_a_time() {
        let s = format_now("%H:%M");
        assert_eq!(s.len(), 5);
        assert!(s.contains(':'));
    }

    #[test]
    fn weekday_expands() {
        let s = format_now("%a");
        assert!(!s.is_empty());
        assert!(s.chars().all(|c| c.is_ascii_alphabetic()), "got {s}");
    }
}
