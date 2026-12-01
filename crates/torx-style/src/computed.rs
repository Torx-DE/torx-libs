//! Computed style per node: resolved, defaulted values ready to paint.

use crate::color::Color;
use crate::cascade::Matched;
use crate::properties::Property;
use crate::keyframes::AnimationRef;
use crate::transitions::Transition;
use crate::values::Value;
use crate::variables::VarScope;

/// The resolved style the painter consumes.
#[derive(Debug, Clone, PartialEq)]
pub struct ComputedStyle {
    pub background: Option<Color>,
    pub color: Color,
    pub opacity: f32,
    /// Top-right-bottom-left radius.
    pub border_radius: [f32; 4],
    /// Top-right-bottom-left padding.
    pub padding: [f32; 4],
    /// Top-right-bottom-left margin.
    pub margin: [f32; 4],
    pub width: Option<Value>,
    pub height: Option<Value>,
    pub font_size: f32,
    pub font_family: Option<String>,
    pub border_width: f32,
    pub border_color: Option<Color>,
    pub transition: Option<Transition>,
    pub animation: Option<AnimationRef>,
    /// Raw custom properties declared on this node (for children).
    pub custom: Vec<(String, Value)>,
}

impl Default for ComputedStyle {
    fn default() -> Self {
        ComputedStyle {
            background: None,
            color: Color::rgb(232, 232, 238), // light grey default fg
            opacity: 1.0,
            border_radius: [0.0; 4],
            padding: [0.0; 4],
            margin: [0.0; 4],
            width: None,
            height: None,
            font_size: 13.0,
            font_family: None,
            border_width: 0.0,
            border_color: None,
            transition: None,
            animation: None,
            custom: Vec::new(),
        }
    }
}

/// Build a computed style from matched declarations (already cascade-sorted).
pub fn compute(matched: &[Matched], vars: &VarScope, base: f32) -> ComputedStyle {
    let mut style = ComputedStyle::default();
    for m in matched {
        let resolved = vars.resolve(&m.value);
        let name = m.name.as_str();
        match (name, resolved.as_ref()) {
            ("background", Some(Value::Color(c))) => style.background = Some(*c),
            ("color", Some(Value::Color(c))) => style.color = *c,
            ("color", Some(Value::Keyword(k))) => {
                if let Some(c) = Color::parse(k) {
                    style.color = c;
                }
            }
            ("opacity", Some(v)) => {
                if let Some(px) = v.to_px(1.0) {
                    style.opacity = px.clamp(0.0, 1.0);
                }
            }
            ("border-radius", Some(v)) => style.border_radius = four_sides(v, base),
            ("padding", Some(v)) => style.padding = four_sides(v, base),
            ("margin", Some(v)) => style.margin = four_sides(v, base),
            ("width", Some(v)) => style.width = Some(v.clone()),
            ("height", Some(v)) => style.height = Some(v.clone()),
            ("font-size", Some(v)) => {
                if let Some(px) = v.to_px(base) {
                    style.font_size = px.max(6.0);
                }
            }
            ("font-family", Some(v)) => {
                style.font_family = Some(strip_quotes(&render_value(v)));
            }
            ("border", Some(v)) => {
                // `1px solid rgba(...)`: width then color.
                if let Value::List(items) = v {
                    for item in items {
                        match item {
                            Value::Px(px) => style.border_width = *px,
                            Value::Color(c) => style.border_color = Some(*c),
                            _ => {}
                        }
                    }
                } else if let Some(px) = v.to_px(base) {
                    style.border_width = px;
                }
            }
            ("transition", Some(v)) => {
                if let Some(t) = crate::transitions::parse_transition(&v.to_string()) {
                    style.transition = Some(t);
                }
            }
            ("animation", Some(v)) => {
                if let Some(a) = crate::keyframes::parse_animation(&v.to_string()) {
                    style.animation = Some(a);
                }
            }
            _ => {}
        }
        if let Property::Custom(var_name) = crate::properties::Property::parse(name) {
            style.custom.push((var_name, m.value.clone()));
        }
    }
    style
}

fn render_value(v: &Value) -> String {
    match v {
        Value::Keyword(k) => k.clone(),
        Value::List(items) => items
            .iter()
            .map(render_value)
            .collect::<Vec<_>>()
            .join(" "),
        other => other.to_string(),
    }
}

fn strip_quotes(s: &str) -> String {
    s.trim_matches('"').trim_matches('\'').to_string()
}

/// Expand 1-4 value sides (top right bottom left).
pub fn four_sides(v: &Value, base: f32) -> [f32; 4] {
    let one = |v: &Value| v.to_px(base).unwrap_or(0.0);
    match v {
        Value::List(items) => {
            let vals: Vec<f32> = items.iter().map(one).collect();
            match vals.len() {
                1 => [vals[0]; 4],
                2 => [vals[0], vals[1], vals[0], vals[1]],
                3 => [vals[0], vals[1], vals[2], vals[1]],
                _ => [vals[0], vals[1], vals[2], vals[3]],
            }
        }
        single => [one(single); 4],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cascade::{collect, NodeState};
    use crate::parser::parse_stylesheet;
    use crate::selectors::NodeInfo;

    struct N {
        id: Option<String>,
        ty: String,
    }

    impl NodeInfo for N {
        fn style_id(&self) -> Option<&str> {
            self.id.as_deref()
        }
        fn style_classes(&self) -> &[String] {
            &[]
        }
        fn style_attr(&self, _n: &str) -> Option<&str> {
            None
        }
        fn style_type(&self) -> &str {
            &self.ty
        }
    }

    #[test]
    fn computes_full_style() {
        let sheet = parse_stylesheet(
            ":root { --bg: rgba(20,20,24,0.9); --r: 14px; } \
             #dock { background: var(--bg); border-radius: var(--r); padding: 6px 8px; \
             color: #e8e8ee; font-size: 12px; transition: opacity 100ms linear; }",
        );
        let root = N { id: None, ty: "root".into() };
        let dock = N { id: Some("dock".into()), ty: "dock".into() };
        let chain: Vec<&dyn NodeInfo> = vec![&root, &dock];
        let matched = collect(&chain, NodeState::default(), &sheet.rules);
        let vars = sheet.root_vars.clone();
        let style = compute(&matched, &vars, 100.0);
        assert_eq!(style.background, Some(Color::rgba(20, 20, 24, 230)));
        assert_eq!(style.border_radius, [14.0; 4]);
        assert_eq!(style.padding, [6.0, 8.0, 6.0, 8.0]);
        assert_eq!(style.font_size, 12.0);
        assert_eq!(style.transition.as_ref().map(|t| t.duration_ms), Some(100));
    }

    #[test]
    fn opacity_clamps() {
        let sheet = parse_stylesheet("#x { opacity: 2.5; }");
        let n = N { id: Some("x".into()), ty: "x".into() };
        let matched = collect(&[&n], NodeState::default(), &sheet.rules);
        let style = compute(&matched, &VarScope::new(), 0.0);
        assert_eq!(style.opacity, 1.0);
    }

    #[test]
    fn four_sides_expansion() {
        let v = Value::List(vec![Value::Px(1.0), Value::Px(2.0)]);
        assert_eq!(four_sides(&v, 0.0), [1.0, 2.0, 1.0, 2.0]);
        let v = Value::Px(5.0);
        assert_eq!(four_sides(&v, 0.0), [5.0; 4]);
    }
}
