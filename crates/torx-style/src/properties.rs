//! Table of supported properties per phase (design doc, section 8.4).
//! Unknown property names become diagnostics.

/// Properties supported in phase 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Property {
    Background,
    Color,
    Opacity,
    BorderRadius,
    Padding,
    Margin,
    Width,
    Height,
    FontSize,
    FontFamily,
    Border,
    Transition,
    Animation,
    Custom(String),
}

impl Property {
    /// Parse a property name. `Custom` for `--*` variables.
    pub fn parse(name: &str) -> Property {
        match name {
            "background" => Property::Background,
            "color" => Property::Color,
            "opacity" => Property::Opacity,
            "border-radius" => Property::BorderRadius,
            "padding" => Property::Padding,
            "margin" => Property::Margin,
            "width" => Property::Width,
            "height" => Property::Height,
            "font-size" => Property::FontSize,
            "font-family" => Property::FontFamily,
            "border" => Property::Border,
            "transition" => Property::Transition,
            "animation" => Property::Animation,
            other => Property::Custom(other.to_string()),
        }
    }

    /// Whether this name is recognised at all (else: diagnostic).
    pub fn is_known(name: &str) -> bool {
        !name.starts_with("--")
            && matches!(
                name,
                "background" | "color" | "opacity" | "border-radius" | "padding" | "margin" | "width"
                    | "height" | "font-size" | "font-family" | "border" | "transition" | "animation"
            )
    }

    /// Known but planned for a later phase, reported differently so users
    /// know the intent.
    pub fn is_later_phase(name: &str) -> bool {
        matches!(
            name,
            "box-shadow" | "backdrop-filter" | "transform" | "filter" | "gap" | "display"
                | "background-image" | "background-gradient" | "overflow" | "calc"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_and_custom() {
        assert_eq!(Property::parse("background"), Property::Background);
        assert!(matches!(Property::parse("--accent"), Property::Custom(_)));
        assert!(Property::is_known("font-size"));
        assert!(!Property::is_known("frobnicate"));
        assert!(Property::is_later_phase("box-shadow"));
    }
}
