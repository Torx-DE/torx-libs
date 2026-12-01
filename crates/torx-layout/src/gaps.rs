//! Workspace gaps: outer margins around the usable area and inner gaps
//! between windows.

use crate::types::Rect;

/// Gap configuration, in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gaps {
    pub outer: u32,
    pub inner: u32,
}

impl Gaps {
    pub const ZERO: Gaps = Gaps { outer: 0, inner: 0 };

    pub const fn new(outer: u32, inner: u32) -> Self {
        Self { outer, inner }
    }

    /// Shrink `area` by the outer gaps on every side.
    pub fn apply_outer(self, area: Rect) -> Rect {
        let dx = self.outer as i32;
        let dy = self.outer as i32;
        let inner = area.inflate(-dx, -dy);
        // Guard against degenerate areas on tiny outputs.
        if inner.w == 0 || inner.h == 0 {
            area
        } else {
            inner
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outer_gaps_shrink_area() {
        let g = Gaps::new(10, 4);
        let area = Rect::new(0, 0, 800, 600);
        assert_eq!(g.apply_outer(area), Rect::new(10, 10, 780, 580));
    }

    #[test]
    fn gaps_never_invert_area() {
        let g = Gaps::new(500, 0);
        let area = Rect::new(0, 0, 100, 100);
        assert_eq!(g.apply_outer(area), area);
    }
}
