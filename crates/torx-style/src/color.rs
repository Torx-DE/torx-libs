//! Colour parsing and blending.

/// An 8-bit RGBA colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const TRANSPARENT: Color = Color { r: 0, g: 0, b: 0, a: 0 };
    pub const BLACK: Color = Color { r: 0, g: 0, b: 0, a: 255 };
    pub const WHITE: Color = Color { r: 255, g: 255, b: 255, a: 255 };

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Parse hex (`#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`), `rgb(...)`,
    /// `rgba(...)` with either commas or spaces, or a small set of CSS
    /// named colours the shell actually uses.
    pub fn parse(s: &str) -> Option<Color> {
        let s = s.trim();
        if let Some(hex) = s.strip_prefix('#') {
            return parse_hex(hex);
        }
        let lower = s.to_ascii_lowercase();
        if let Some(rest) = lower.strip_prefix("rgba(") {
            return parse_func(rest, true);
        }
        if let Some(rest) = lower.strip_prefix("rgb(") {
            return parse_func(rest, false);
        }
        match lower.as_str() {
            "black" => Some(Color::BLACK),
            "white" => Some(Color::WHITE),
            "transparent" => Some(Color::TRANSPARENT),
            "red" => Some(Color::rgb(255, 0, 0)),
            "green" => Some(Color::rgb(0, 128, 0)),
            "blue" => Some(Color::rgb(0, 0, 255)),
            "yellow" => Some(Color::rgb(255, 255, 0)),
            "orange" => Some(Color::rgb(255, 165, 0)),
            "gray" | "grey" => Some(Color::rgb(128, 128, 128)),
            _ => None,
        }
    }

    /// Premultiplied-style blend of `self` over `other` by alpha fraction
    /// (used for opacity animations).
    pub fn with_alpha(self, a: u8) -> Color {
        Color { a, ..self }
    }

    /// Linear interpolate towards another colour (t in 0..1).
    pub fn lerp(self, other: Color, t: f32) -> Color {
        let t = t.clamp(0.0, 1.0);
        let f = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
        Color {
            r: f(self.r, other.r),
            g: f(self.g, other.g),
            b: f(self.b, other.b),
            a: f(self.a, other.a),
        }
    }

    /// `[r, g, b, a]` floats 0..1, ready for tiny-skia / GL.
    pub fn floats(self) -> [f32; 4] {
        [
            self.r as f32 / 255.0,
            self.g as f32 / 255.0,
            self.b as f32 / 255.0,
            self.a as f32 / 255.0,
        ]
    }
}

fn parse_hex(hex: &str) -> Option<Color> {
    let nib = |c: char| c.to_digit(16).map(|d| d as u8);
    let pair = |s: &[char]| -> Option<u8> {
        let hi = nib(s[0])?;
        let lo = nib(s[1])?;
        Some(hi * 16 + lo)
    };
    let chars: Vec<char> = hex.chars().collect();
    match chars.len() {
        3 => {
            let e = |c: char| nib(c).map(|d| d * 16 + d);
            Some(Color::rgb(e(chars[0])?, e(chars[1])?, e(chars[2])?))
        }
        4 => {
            let e = |c: char| nib(c).map(|d| d * 16 + d);
            Some(Color::rgba(e(chars[0])?, e(chars[1])?, e(chars[2])?, e(chars[3])?))
        }
        6 => Some(Color::rgb(pair(&chars[0..2])?, pair(&chars[2..4])?, pair(&chars[4..6])?)),
        8 => Some(Color::rgba(
            pair(&chars[0..2])?,
            pair(&chars[2..4])?,
            pair(&chars[4..6])?,
            pair(&chars[6..8])?,
        )),
        _ => None,
    }
}

fn parse_func(rest: &str, has_alpha: bool) -> Option<Color> {
    let inner = rest.strip_suffix(')')?;
    let parts: Vec<&str> = inner.split([',', ' ']).map(str::trim).filter(|p| !p.is_empty()).collect();
    let num = |s: &str| -> Option<f32> {
        if let Some(pct) = s.strip_suffix('%') {
            return pct.parse::<f32>().ok().map(|p| p / 100.0 * 255.0);
        }
        s.parse::<f32>().ok()
    };
    if parts.len() < 3 {
        return None;
    }
    let r = num(parts[0])?;
    let g = num(parts[1])?;
    let b = num(parts[2])?;
    // RGB parts are 0-255 (or percentages); alpha is 0-1, a percentage,
    // or a raw 0-255 byte, the usual CSS ambiguity, resolved by form.
    #[allow(unused_variables)]
    let alpha_of = |tok: &str, raw: f32| -> f32 {
        if tok.ends_with('%') {
            raw
        } else if tok.contains('.') && raw <= 1.0 {
            raw * 255.0
        } else {
            raw
        }
    };
    let cl = |v: f32| v.round().clamp(0.0, 255.0) as u8;
    let _ = alpha_of; // alpha already resolved below
    let a_final = if has_alpha && parts.len() >= 4 {
        let tok = parts[3];
        if tok.ends_with('%') {
            num(tok)?
        } else if tok.contains('.') {
            num(tok)? * 255.0
        } else {
            num(tok)?
        }
    } else {
        255.0
    };
    Some(Color::rgba(cl(r), cl(g), cl(b), cl(a_final)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_forms() {
        assert_eq!(Color::parse("#ff0000"), Some(Color::rgb(255, 0, 0)));
        assert_eq!(Color::parse("#f00"), Some(Color::rgb(255, 0, 0)));
        assert_eq!(Color::parse("#11223344"), Some(Color::rgba(0x11, 0x22, 0x33, 0x44)));
        assert_eq!(Color::parse("#ba"), None);
    }

    #[test]
    fn rgb_forms() {
        assert_eq!(Color::parse("rgb(1, 2, 3)"), Some(Color::rgb(1, 2, 3)));
        assert_eq!(Color::parse("rgba(1 2 3 / 0.5)"), None, "slash syntax is phase 2");
        assert_eq!(Color::parse("rgba(10, 20, 30, 0.5)"), Some(Color::rgba(10, 20, 30, 128)));
        assert_eq!(Color::parse("rgba(1 2 3 0)"), Some(Color::rgba(1, 2, 3, 0)));
        assert_eq!(Color::parse("rgba(20 30 40 128)"), Some(Color::rgba(20, 30, 40, 128)));
    }

    #[test]
    fn named_and_percent() {
        assert_eq!(Color::parse("white"), Some(Color::WHITE));
        assert_eq!(Color::parse("transparent"), Some(Color::TRANSPARENT));
        assert_eq!(Color::parse("rgb(100%, 0%, 0%)"), Some(Color::rgb(255, 0, 0)));
    }

    #[test]
    fn lerp_and_alpha() {
        let a = Color::rgb(0, 0, 0);
        let b = Color::rgb(255, 255, 255);
        assert_eq!(a.lerp(b, 0.5), Color::rgb(128, 128, 128));
        assert_eq!(a.with_alpha(0), Color::rgba(0, 0, 0, 0));
    }
}
