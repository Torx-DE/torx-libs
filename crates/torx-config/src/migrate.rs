//! Migrating older schema versions. Only schema 1 exists today; the hook
//! exists so future formats can transform in place before validation.

/// Run any registered migrations over a parsed config value.
/// v0.1: nothing to do, but the seam is here and tested.
pub fn migrate(value: &mut crate::jsonc::Value) -> Result<(), crate::error::ConfigError> {
    // Future: match on value.get("schema") and transform older layouts.
    let _ = value;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn migrate_is_a_noop_for_schema_1() {
        let mut v = crate::jsonc::parse(r#"{"schema": 1, "a": 1}"#).unwrap();
        crate::migrate::migrate(&mut v).unwrap();
        assert_eq!(v.get("a").unwrap().as_u32(), Some(1));
    }
}
