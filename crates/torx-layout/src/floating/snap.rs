//! Drag-edge snapping for the floating engine: windows snap to the
//! workspace edges when dragged within `threshold` logical pixels.
//! Snapping only moves windows, it never resizes them. Window-to-window
//! edge snapping is deliberately out of scope for v0.1.

use crate::types::Rect;

/// Result of a snap attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SnapResult {
    pub rect: Rect,
    pub snapped: bool,
}

/// Try to snap `rect` against the edges of `area` within `threshold`
/// pixels. A window at least as large as the area snaps flush on both
/// axes.
pub fn snap_rect(rect: Rect, area: Rect, threshold: i32) -> SnapResult {
    if threshold <= 0 {
        return SnapResult { rect, snapped: false };
    }

    let mut best_dist = threshold;
    let mut snapped = false;
    let mut out = rect;

    if rect.w < area.w {
        consider(area.x, &mut out.x, &mut best_dist, &mut snapped);
        consider(area.right() - rect.w as i32, &mut out.x, &mut best_dist, &mut snapped);
    } else {
        out.x = area.x;
        snapped = true;
    }
    if rect.h < area.h {
        consider(area.y, &mut out.y, &mut best_dist, &mut snapped);
        consider(area.bottom() - rect.h as i32, &mut out.y, &mut best_dist, &mut snapped);
    } else {
        out.y = area.y;
        snapped = true;
    }

    SnapResult { rect: out, snapped }
}

/// Move `pos` onto `target` when within the running best distance.
fn consider(target: i32, pos: &mut i32, best_dist: &mut i32, snapped: &mut bool) {
    let dist = (target - *pos).abs();
    if dist <= *best_dist {
        *best_dist = dist;
        *pos = target;
        *snapped = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area() -> Rect {
        Rect::new(0, 0, 1920, 1080)
    }

    #[test]
    fn snaps_to_left_edge() {
        let rect = Rect::new(6, 300, 400, 300);
        let res = snap_rect(rect, area(), 10);
        assert!(res.snapped);
        assert_eq!(res.rect.x, 0);
        assert_eq!(res.rect.y, 300, "only the near axis moves");
    }

    #[test]
    fn snaps_to_right_edge() {
        // 6 px inside the right edge: x + w = 1914, target 1520 (x) with
        // the right edge at 1920.
        let rect = Rect::new(1514, 300, 400, 300);
        let res = snap_rect(rect, area(), 10);
        assert!(res.snapped);
        assert_eq!(res.rect.right(), area().right());
    }

    #[test]
    fn snaps_to_top_and_bottom() {
        let top = snap_rect(Rect::new(300, 4, 400, 300), area(), 10);
        assert!(top.snapped);
        assert_eq!(top.rect.y, 0);
        let bottom = snap_rect(Rect::new(300, 776, 400, 300), area(), 10);
        assert!(bottom.snapped);
        assert_eq!(bottom.rect.bottom(), 1080);
    }

    #[test]
    fn no_snap_when_far_away() {
        let rect = Rect::new(800, 300, 400, 300);
        let res = snap_rect(rect, area(), 10);
        assert!(!res.snapped);
        assert_eq!(res.rect, rect);
    }

    #[test]
    fn threshold_zero_disables_snapping() {
        let rect = Rect::new(6, 300, 400, 300);
        let res = snap_rect(rect, area(), 0);
        assert!(!res.snapped);
        assert_eq!(res.rect, rect);
    }

    #[test]
    fn oversized_window_snaps_flush() {
        // Snapping moves but never resizes: the oversized window is pulled
        // to the top-left corner.
        let rect = Rect::new(-5, -5, 2200, 1300);
        let res = snap_rect(rect, area(), 10);
        assert!(res.snapped);
        assert_eq!(res.rect.x, 0);
        assert_eq!(res.rect.y, 0);
        assert_eq!(res.rect.size(), rect.size());
    }
}
