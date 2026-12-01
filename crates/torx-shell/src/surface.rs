//! Shell surfaces: the bar, the dock and overlays as first-class elements
//! rendered into the same scene as client windows.

use torx_layout::Rect;

use crate::tree::WidgetNode;

/// What kind of shell surface this is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceKind {
    Background,
    Bar,
    Dock,
    Launcher,
    ModePicker,
    Splash,
}

/// One shell surface with its reserved screen zone and widget tree.
#[derive(Debug, Clone)]
pub struct ShellSurface {
    pub id: String,
    pub kind: SurfaceKind,
    /// The area this surface reserves on the output (exclusive zone).
    pub zone: Rect,
    /// The painted area (may be smaller than the zone, e.g. the floating
    /// dock pill).
    pub paint_area: Rect,
    /// Widget tree root.
    pub root: WidgetNode,
    /// Surfaces sit above windows except overlays, which sit above
    /// everything.
    pub overlay: bool,
}

impl ShellSurface {
    pub fn hit_zone(&self, x: i32, y: i32) -> bool {
        self.zone.contains(torx_layout::Point::new(x, y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::WidgetNode;

    #[test]
    fn zone_hit_test() {
        let s = ShellSurface {
            id: "bar".into(),
            kind: SurfaceKind::Bar,
            zone: Rect::new(0, 0, 1920, 28),
            paint_area: Rect::new(0, 0, 1920, 28),
            root: WidgetNode::new("bar"),
            overlay: false,
        };
        assert!(s.hit_zone(100, 10));
        assert!(!s.hit_zone(100, 50));
    }
}
