//! Diagnostics: clear errors for unsupported CSS (design doc, section 16).

/// A problem found while parsing or applying CSS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: Severity,
    pub message: String,
    pub line: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// Unsupported-but-known (later phase): surfaced in a debug overlay.
    Info,
    /// Invalid or unsupported value; the declaration is dropped.
    Warning,
    /// Parse-level failure; the rule is dropped.
    Error,
}

impl std::fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let tag = match self.severity {
            Severity::Info => "info",
            Severity::Warning => "warning",
            Severity::Error => "error",
        };
        write!(f, "[css {}] line {}: {}", tag, self.line, self.message)
    }
}

/// Collected diagnostics for one stylesheet load.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Diagnostics {
    pub items: Vec<Diagnostic>,
}

impl Diagnostics {
    pub fn push(&mut self, severity: Severity, line: u32, message: impl Into<String>) {
        self.items.push(Diagnostic { severity, message: message.into(), line });
    }

    pub fn has_errors(&self) -> bool {
        self.items.iter().any(|d| d.severity == Severity::Error)
    }

    /// Human-readable dump for the error overlay / logs.
    pub fn render(&self) -> String {
        self.items.iter().map(|d| d.to_string()).collect::<Vec<_>>().join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_and_error_flag() {
        let mut d = Diagnostics::default();
        d.push(Severity::Info, 1, "box-shadow is phase 2");
        d.push(Severity::Error, 7, "unexpected token");
        assert!(d.has_errors());
        assert!(d.render().contains("[css error] line 7: unexpected token"));
    }
}
