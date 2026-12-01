//! Diagnostics with file, line and message (design doc, section 8.6).

use std::fmt;

/// A byte range in the source file, kept as line/column for humans.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Span {
    pub line: u32,
    pub col: u32,
}

impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.line, self.col)
    }
}

/// A configuration error, ready to be shown in an error overlay
/// (design doc, section 8.6: keep the previous tree, show the problem).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError {
    pub file: String,
    pub at: Span,
    pub message: String,
}

impl ConfigError {
    pub fn new(file: impl Into<String>, at: Span, message: impl Into<String>) -> Self {
        Self { file: file.into(), at, message: message.into() }
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at {}", self.message, self.at)
    }
}

impl std::error::Error for ConfigError {}
