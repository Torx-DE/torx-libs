//! Schema versioning. v0.1 supports exactly schema 1; a JSON Schema file
//! for editor autocomplete ships with the packaging (C6).

/// The schema version stamped into every shipped config file.
pub const SUPPORTED_SCHEMA: u32 = 1;

/// Check a parsed config value's schema field, migrating when possible.
pub fn check_schema(value: &crate::jsonc::Value, file: &str) -> Result<(), crate::error::ConfigError> {
    match value.get("schema").and_then(|s| s.as_u32()) {
        None => Ok(()), // absence means "current" for hand-written files
        Some(v) if v == SUPPORTED_SCHEMA => Ok(()),
        Some(v) => Err(crate::error::ConfigError::new(
            file,
            Default::default(),
            format!(
                "config schema {v} is newer than this build (supported: {SUPPORTED_SCHEMA})"
            ),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_checks() {
        let v = crate::jsonc::parse(r#"{"schema": 1}"#).unwrap();
        assert!(check_schema(&v, "t").is_ok());
        let v = crate::jsonc::parse(r#"{"schema": 2}"#).unwrap();
        assert!(check_schema(&v, "t").is_err());
        let v = crate::jsonc::parse(r#"{}"#).unwrap();
        assert!(check_schema(&v, "t").is_ok());
    }
}
