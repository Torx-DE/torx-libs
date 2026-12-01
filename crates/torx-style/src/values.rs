//! Lengths, percentages, keywords and shared value types.

/// A style value after tokenization.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// Raw identifier/keyword (`auto`, `none`, `flex`).
    Keyword(String),
    /// Length in logical pixels.
    Px(f32),
    /// Percentage of the parent metric.
    Percent(f32),
    Color(crate::color::Color),
    /// A `var(--name, fallback)` reference.
    Var(String, Option<Box<Value>>),
    /// A transition shorthand, pre-parsed.
    Transition(crate::transitions::Transition),
    /// An animation shorthand, pre-parsed.
    Animation(crate::keyframes::AnimationRef),
    /// A comma/whitespace list of values (e.g. multiple shadows).
    List(Vec<Value>),
}

impl Value {
    /// Resolve pixel length against a base percentage metric.
    pub fn to_px(&self, base: f32) -> Option<f32> {
        match self {
            Value::Px(v) => Some(*v),
            Value::Percent(p) => Some(p / 100.0 * base),
            _ => None,
        }
    }

    /// Linear interpolation between two values (keyframes support).
    /// Works on colors and lengths; anything else snaps to `other` at t>0.
    pub fn lerp_value(&self, other: &Value, t: f32) -> Value {
        match (self, other) {
            (Value::Color(a), Value::Color(b)) => Value::Color(a.lerp(*b, t)),
            (Value::Px(a), Value::Px(b)) => Value::Px(a + (b - a) * t),
            (Value::Percent(a), Value::Percent(b)) => Value::Percent(a + (b - a) * t),
            _ => {
                if t >= 1.0 {
                    other.clone()
                } else {
                    self.clone()
                }
            }
        }
    }

    pub fn as_color(&self) -> Option<crate::color::Color> {
        match self {
            Value::Color(c) => Some(*c),
            Value::Keyword(k) => crate::color::Color::parse(k),
            _ => None,
        }
    }

    pub fn as_keyword(&self) -> Option<&str> {
        match self {
            Value::Keyword(k) => Some(k),
            _ => None,
        }
    }
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Keyword(k) => f.write_str(k),
            Value::Px(v) => write!(f, "{v}px"),
            Value::Percent(p) => write!(f, "{p}%"),
            Value::Color(c) => write!(f, "rgba({},{},{},{})", c.r, c.g, c.b, c.a),
            Value::Var(name, fallback) => match fallback {
                Some(fv) => write!(f, "var(--{name}, {fv})"),
                None => write!(f, "var(--{name})"),
            },
            Value::Transition(t) => {
                write!(f, "{} {}ms {:?}", t.property, t.duration_ms, t.easing)
            }
            Value::Animation(a) => write!(f, "{} {}ms", a.name, a.duration_ms),
            Value::List(items) => {
                let joined: Vec<String> = items.iter().map(|i| i.to_string()).collect();
                f.write_str(&joined.join(" "))
            }
        }
    }
}

/// Parse a single length token like `12px`, `8`, `50%`.
pub fn parse_length(token: &str) -> Option<Value> {
    let t = token.trim();
    if let Some(p) = t.strip_suffix('%') {
        return p.parse::<f32>().ok().map(Value::Percent);
    }
    if let Some(p) = t.strip_suffix("px") {
        return p.parse::<f32>().ok().map(Value::Px);
    }
    t.parse::<f32>().ok().map(Value::Px)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths() {
        assert_eq!(parse_length("12px"), Some(Value::Px(12.0)));
        assert_eq!(parse_length("8"), Some(Value::Px(8.0)));
        assert_eq!(parse_length("50%"), Some(Value::Percent(50.0)));
        assert_eq!(parse_length("abc"), None);
    }

    #[test]
    fn px_conversion() {
        assert_eq!(Value::Px(10.0).to_px(0.0), Some(10.0));
        assert_eq!(Value::Percent(50.0).to_px(200.0), Some(100.0));
    }
}
