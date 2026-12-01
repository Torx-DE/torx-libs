//! CSS transitions (parsed in phase 1, driven by the shell tween system).

/// One `transition: <prop> <ms> <easing>` component.
#[derive(Debug, Clone, PartialEq)]
pub struct Transition {
    /// Property the transition applies to (`all` = every animated property).
    pub property: String,
    pub duration_ms: u32,
    pub easing: Easing,
}

/// Easing curves the tween engine supports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Easing {
    Linear,
    EaseOut,
    EaseIn,
    EaseInOut,
}

impl Easing {
    pub fn parse(s: &str) -> Option<Easing> {
        match s {
            "linear" => Some(Easing::Linear),
            "ease-out" => Some(Easing::EaseOut),
            "ease-in" => Some(Easing::EaseIn),
            "ease-in-out" => Some(Easing::EaseInOut),
            _ => None,
        }
    }

    /// Map t (0..1) through the curve.
    pub fn apply(&self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Easing::Linear => t,
            // Approximations of the CSS curves.
            Easing::EaseOut => 1.0 - (1.0 - t) * (1.0 - t),
            Easing::EaseIn => t * t,
            Easing::EaseInOut => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    1.0 - 2.0 * (1.0 - t) * (1.0 - t)
                }
            }
        }
    }
}

/// Parse a `transition` declaration value like
/// `background 120ms ease-out` or `all 200ms linear`.
pub fn parse_transition(value: &str) -> Option<Transition> {
    let parts: Vec<&str> = value.split_whitespace().collect();
    if parts.len() < 2 {
        return None;
    }
    let property = parts[0].to_string();
    let duration_ms = if let Some(ms) = parts[1].strip_suffix("ms") {
        ms.parse::<u32>().ok()?
    } else if let Some(s) = parts[1].strip_suffix('s') {
        (s.parse::<f32>().ok()? * 1000.0) as u32
    } else {
        return None;
    };
    let easing = parts.get(2).and_then(|e| Easing::parse(e)).unwrap_or(Easing::EaseOut);
    Some(Transition { property, duration_ms, easing })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_shorthand() {
        let t = parse_transition("background 120ms ease-out").unwrap();
        assert_eq!(t.property, "background");
        assert_eq!(t.duration_ms, 120);
        assert_eq!(t.easing, Easing::EaseOut);
    }

    #[test]
    fn seconds_supported() {
        let t = parse_transition("all 0.2s").unwrap();
        assert_eq!(t.duration_ms, 200);
        assert_eq!(t.easing, Easing::EaseOut);
    }

    #[test]
    fn easing_curves() {
        assert_eq!(Easing::Linear.apply(0.5), 0.5);
        assert!(Easing::EaseOut.apply(0.5) > 0.5);
        assert!(Easing::EaseIn.apply(0.5) < 0.5);
        assert_eq!(Easing::EaseOut.apply(1.0), 1.0);
    }
}
