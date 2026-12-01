//! @keyframes and animation shorthands. Parsing lands in phase 1; the
//! tween system in torx-shell drives them.

/// A keyframe stop: a percentage (or 0/100 for from/to) plus declarations.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyframeStop {
    pub percent: f32,
    pub declarations: Vec<(String, crate::values::Value)>,
}

/// A named @keyframes rule.
#[derive(Debug, Clone, PartialEq)]
pub struct Keyframes {
    pub name: String,
    pub stops: Vec<KeyframeStop>,
}

impl Keyframes {
    /// Property values at normalized time t (0..1), interpolating numeric
    /// lengths and colors between adjacent stops.
    pub fn sample(&self, t: f32) -> Vec<(String, crate::values::Value)> {
        let t = t.clamp(0.0, 1.0);
        let mut stops = self.stops.clone();
        stops.sort_by(|a, b| a.percent.partial_cmp(&b.percent).unwrap_or(std::cmp::Ordering::Equal));
        if stops.is_empty() {
            return Vec::new();
        }
        // Find bracketing stops.
        let mut prev = stops.first().expect("non-empty").clone();
        let mut next = stops.last().expect("non-empty").clone();
        for s in &stops {
            if s.percent as f32 / 100.0 <= t {
                prev = s.clone();
            }
        }
        for s in stops.iter().rev() {
            if s.percent as f32 / 100.0 >= t {
                next = s.clone();
            }
        }
        let span = (next.percent - prev.percent) / 100.0;
        let local = if span > 0.0 { (t - prev.percent as f32 / 100.0) / span } else { 0.0 };

        let mut out = Vec::new();
        for (name, pv) in &prev.declarations {
            if let Some((_, nv)) = next.declarations.iter().find(|(n, _)| n == name) {
                out.push((name.clone(), crate::values::Value::lerp_value(pv, nv, local)));
            }
        }
        out
    }
}

/// Parsed `animation: name 300ms ease-out` shorthand.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimationRef {
    pub name: String,
    pub duration_ms: u32,
    pub easing: crate::transitions::Easing,
}

/// Parse an `animation` shorthand.
pub fn parse_animation(value: &str) -> Option<AnimationRef> {
    let parts: Vec<&str> = value.split_whitespace().collect();
    if parts.len() < 2 {
        return None;
    }
    let name = parts[0].to_string();
    let dur = parts[1];
    let duration_ms = if let Some(ms) = dur.strip_suffix("ms") {
        ms.parse::<u32>().ok()?
    } else if let Some(s) = dur.strip_suffix("s") {
        (s.parse::<f32>().ok()? * 1000.0) as u32
    } else {
        return None;
    };
    let easing = parts.get(2).and_then(|e| crate::transitions::Easing::parse(e)).unwrap_or(crate::transitions::Easing::EaseOut);
    Some(AnimationRef { name, duration_ms, easing })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::Value;

    fn kf() -> Keyframes {
        Keyframes {
            name: "pop".into(),
            stops: vec![
                KeyframeStop {
                    percent: 0.0,
                    declarations: vec![("opacity".into(), Value::Px(0.0))],
                },
                KeyframeStop {
                    percent: 100.0,
                    declarations: vec![("opacity".into(), Value::Px(1.0))],
                },
            ],
        }
    }

    #[test]
    fn parses_animation_shorthand() {
        let a = parse_animation("pop 300ms ease-in").unwrap();
        assert_eq!(a.name, "pop");
        assert_eq!(a.duration_ms, 300);
        assert_eq!(a.easing, crate::transitions::Easing::EaseIn);
    }

    #[test]
    fn samples_interpolate() {
        let k = kf();
        let mid = k.sample(0.5);
        assert_eq!(mid[0].1, Value::Px(0.5));
        let end = k.sample(1.0);
        assert_eq!(end[0].1, Value::Px(1.0));
    }
}
