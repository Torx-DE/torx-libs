//! Custom properties (`--x`) and `var()` resolution.

use std::collections::HashMap;

use crate::color::Color;
use crate::values::Value;

/// A resolved custom-property scope: `:root` variables inherited by all
/// nodes, plus node-local overrides.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VarScope {
    root: HashMap<String, Value>,
    local: HashMap<String, Value>,
}

impl VarScope {
    pub fn new() -> Self {
        Self::default()
    }

    /// Set a root-level variable (`:root { --accent: ... }`).
    pub fn set_root(&mut self, name: impl Into<String>, value: Value) {
        self.root.insert(normalize(name.into()), value);
    }

    /// Set a node-local variable.
    pub fn set_local(&mut self, name: impl Into<String>, value: Value) {
        self.local.insert(normalize(name.into()), value);
    }

    /// Merge inherited root variables (styles cascade down the tree).
    pub fn inherit(&self) -> VarScope {
        VarScope { root: self.root.clone(), local: HashMap::new() }
    }

    /// Resolve a value: substitute `Var` references recursively.
    /// Cycles resolve to `None` (treated as unset).
    pub fn resolve(&self, value: &Value) -> Option<Value> {
        self.resolve_depth(value, 0)
    }

    fn resolve_depth(&self, value: &Value, depth: u32) -> Option<Value> {
        if depth > 8 {
            return None; // cycle guard
        }
        match value {
            Value::Var(name, fallback) => {
                let key = normalize(name.clone());
                if let Some(v) = self.local.get(&key) {
                    return self.resolve_depth(v, depth + 1);
                }
                if let Some(v) = self.root.get(&key) {
                    return self.resolve_depth(v, depth + 1);
                }
                fallback.as_ref().and_then(|f| self.resolve_depth(f, depth + 1))
            }
            Value::List(items) => {
                // Resolve nested vars so `border: 1px solid var(--border)`
                // works (the shorthand parses into a List).
                let resolved: Vec<Value> = items
                    .iter()
                    .filter_map(|it| self.resolve_depth(it, depth + 1))
                    .collect();
                Some(Value::List(resolved))
            }
            other => Some(other.clone()),
        }
    }

    /// Convenience: resolve and interpret as a colour.
    pub fn color(&self, value: &Value) -> Option<Color> {
        self.resolve(value).and_then(|v| v.as_color())
    }

    /// Convenience: resolve and interpret as pixels.
    pub fn px(&self, value: &Value, base: f32) -> Option<f32> {
        self.resolve(value).and_then(|v| v.to_px(base))
    }
}

fn normalize(name: String) -> String {
    name.trim().trim_start_matches("--").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn var_resolution_with_fallback() {
        let mut vars = VarScope::new();
        vars.set_root("--accent", Value::Color(Color::rgb(122, 162, 247)));
        let v = Value::Var("--accent".into(), None);
        assert_eq!(vars.color(&v), Some(Color::rgb(122, 162, 247)));

        let v = Value::Var("--missing".into(), Some(Box::new(Value::Px(9.0))));
        assert_eq!(vars.px(&v, 0.0), Some(9.0));
    }

    #[test]
    fn local_overrides_root() {
        let mut vars = VarScope::new();
        vars.set_root("--x", Value::Px(1.0));
        vars.set_local("--x", Value::Px(2.0));
        assert_eq!(vars.px(&Value::Var("--x".into(), None), 0.0), Some(2.0));
    }

    #[test]
    fn chains_resolve() {
        let mut vars = VarScope::new();
        vars.set_root("--a", Value::Var("--b".into(), None));
        vars.set_root("--b", Value::Px(14.0));
        assert_eq!(vars.px(&Value::Var("--a".into(), None), 0.0), Some(14.0));
    }

    #[test]
    fn cycles_fail_cleanly() {
        let mut vars = VarScope::new();
        vars.set_root("--a", Value::Var("--b".into(), None));
        vars.set_root("--b", Value::Var("--a".into(), None));
        assert_eq!(vars.px(&Value::Var("--a".into(), None), 0.0), None);
    }
}
