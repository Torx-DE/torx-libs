//! Geometry primitives shared by every layout engine. All values are in
//! logical pixels (the compositor applies output scale for hardware).

use std::fmt;

/// A horizontal/vertical delta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Vector {
    pub x: i32,
    pub y: i32,
}

impl Vector {
    pub const ZERO: Vector = Vector { x: 0, y: 0 };

    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

impl std::ops::Add for Vector {
    type Output = Vector;
    fn add(self, rhs: Vector) -> Vector {
        Vector::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl std::ops::Sub for Vector {
    type Output = Vector;
    fn sub(self, rhs: Vector) -> Vector {
        Vector::new(self.x - rhs.x, self.y - rhs.y)
    }
}

/// A position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn to_vector(self) -> Vector {
        Vector::new(self.x, self.y)
    }
}

impl std::ops::Add<Vector> for Point {
    type Output = Point;
    fn add(self, rhs: Vector) -> Point {
        Point::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl std::ops::Sub for Point {
    type Output = Vector;
    fn sub(self, rhs: Point) -> Vector {
        Vector::new(self.x - rhs.x, self.y - rhs.y)
    }
}

/// A width/height pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Size {
    pub w: u32,
    pub h: u32,
}

impl Size {
    pub const fn new(w: u32, h: u32) -> Self {
        Self { w, h }
    }
}

/// An axis-aligned rectangle: top-left origin, positive extents. `w`/`h`
/// are `u32` while `x`/`y` are `i32` because windows may be dragged
/// partially off-screen but never have negative extents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

impl fmt::Display for Rect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Rect({}, {}, {}x{})", self.x, self.y, self.w, self.h)
    }
}

impl Rect {
    pub const ZERO: Rect = Rect { x: 0, y: 0, w: 0, h: 0 };

    pub const fn new(x: i32, y: i32, w: u32, h: u32) -> Self {
        Self { x, y, w, h }
    }

    pub const fn from_size(size: Size) -> Self {
        Self { x: 0, y: 0, w: size.w, h: size.h }
    }

    pub fn origin(self) -> Point {
        Point::new(self.x, self.y)
    }

    pub fn size(self) -> Size {
        Size::new(self.w, self.h)
    }

    /// Exclusive right edge.
    pub fn right(self) -> i32 {
        self.x + self.w as i32
    }

    /// Exclusive bottom edge.
    pub fn bottom(self) -> i32 {
        self.y + self.h as i32
    }

    pub fn contains(self, p: Point) -> bool {
        p.x >= self.x && p.x < self.right() && p.y >= self.y && p.y < self.bottom()
    }

    pub fn contains_rect(self, other: Rect) -> bool {
        other.x >= self.x
            && other.y >= self.y
            && other.right() <= self.right()
            && other.bottom() <= self.bottom()
    }

    pub fn intersects(self, other: Rect) -> bool {
        self.x < other.right()
            && other.x < self.right()
            && self.y < other.bottom()
            && other.y < self.bottom()
    }

    pub fn intersection(self, other: Rect) -> Rect {
        if !self.intersects(other) {
            return Rect::ZERO;
        }
        let x = self.x.max(other.x);
        let y = self.y.max(other.y);
        let r = self.right().min(other.right());
        let b = self.bottom().min(other.bottom());
        Rect::new(x, y, (r - x).max(0) as u32, (b - y).max(0) as u32)
    }

    pub fn translate(self, by: Vector) -> Rect {
        Rect::new(self.x + by.x, self.y + by.y, self.w, self.h)
    }

    pub fn with_origin(self, origin: Point) -> Rect {
        Rect::new(origin.x, origin.y, self.w, self.h)
    }

    /// Move the rectangle so it lies fully inside `bounds`. A rectangle
    /// larger than `bounds` is aligned to the top-left edge.
    pub fn clamp_to(self, bounds: Rect) -> Rect {
        let w = self.w.min(bounds.w);
        let h = self.h.min(bounds.h);
        let x = self
            .x
            .max(bounds.x)
            .min(bounds.right() - w as i32);
        let y = self
            .y
            .max(bounds.y)
            .min(bounds.bottom() - h as i32);
        Rect::new(x, y, w, h)
    }

    /// Grow by a symmetric amount (never inverts extents).
    pub fn inflate(self, dx: i32, dy: i32) -> Rect {
        Rect::new(
            self.x - dx,
            self.y - dy,
            (self.w as i32 + 2 * dx).max(0) as u32,
            (self.h as i32 + 2 * dy).max(0) as u32,
        )
    }

    pub fn center(self) -> Point {
        Point::new(self.x + self.w as i32 / 2, self.y + self.h as i32 / 2)
    }
}

/// The edge a resize gesture or server-side resize handle is attached to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResizeEdge {
    Top,
    Bottom,
    Left,
    Right,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl ResizeEdge {
    /// Horizontal component: `-1` resizes the left edge, `+1` the right.
    pub fn dx(self) -> i32 {
        match self {
            ResizeEdge::Left | ResizeEdge::TopLeft | ResizeEdge::BottomLeft => -1,
            ResizeEdge::Right | ResizeEdge::TopRight | ResizeEdge::BottomRight => 1,
            _ => 0,
        }
    }

    /// Vertical component: `-1` resizes the top edge, `+1` the bottom.
    pub fn dy(self) -> i32 {
        match self {
            ResizeEdge::Top | ResizeEdge::TopLeft | ResizeEdge::TopRight => -1,
            ResizeEdge::Bottom | ResizeEdge::BottomLeft | ResizeEdge::BottomRight => 1,
            _ => 0,
        }
    }

    /// Map an edge to the `xdg_toplevel.resize_edge` constant so the
    /// compositor never hardcodes protocol magic numbers.
    pub fn to_xdg(self) -> u32 {
        match self {
            ResizeEdge::Top => 0,
            ResizeEdge::Bottom => 1,
            ResizeEdge::Left => 4,
            ResizeEdge::TopLeft => 5,
            ResizeEdge::BottomLeft => 6,
            ResizeEdge::Right => 8,
            ResizeEdge::TopRight => 9,
            ResizeEdge::BottomRight => 10,
        }
    }

    /// Pick the edge closest to a point relative to a rectangle, given an
    /// activation distance from the border. Used for edge resize handles.
    pub fn from_border_distance(rel_x: i32, rel_y: i32, w: u32, h: u32, dist: i32) -> Option<ResizeEdge> {
        let near_left = rel_x < dist;
        let near_right = rel_x >= w as i32 - dist;
        let near_top = rel_y < dist;
        let near_bottom = rel_y >= h as i32 - dist;
        match (near_left, near_right, near_top, near_bottom) {
            (true, _, true, _) => Some(ResizeEdge::TopLeft),
            (true, _, _, true) => Some(ResizeEdge::BottomLeft),
            (_, true, true, _) => Some(ResizeEdge::TopRight),
            (_, true, _, true) => Some(ResizeEdge::BottomRight),
            (true, false, false, false) => Some(ResizeEdge::Left),
            (false, true, false, false) => Some(ResizeEdge::Right),
            (false, false, true, false) => Some(ResizeEdge::Top),
            (false, false, false, true) => Some(ResizeEdge::Bottom),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_basics() {
        let a = Rect::new(0, 0, 100, 100);
        let b = Rect::new(50, 50, 100, 100);
        assert!(a.intersects(b));
        assert_eq!(a.intersection(b), Rect::new(50, 50, 50, 50));
        assert!(a.contains(Point::new(99, 99)));
        assert!(!a.contains(Point::new(100, 100)));
    }

    #[test]
    fn clamp_moves_back_on_screen() {
        let area = Rect::new(0, 0, 1920, 1080);
        let win = Rect::new(1800, 1000, 300, 200);
        let clamped = win.clamp_to(area);
        assert!(area.contains_rect(clamped));
        assert_eq!(clamped, Rect::new(1620, 880, 300, 200));
    }

    #[test]
    fn intersection_disjoint_is_zero() {
        let a = Rect::new(0, 0, 10, 10);
        let b = Rect::new(20, 20, 5, 5);
        assert_eq!(a.intersection(b), Rect::ZERO);
    }

    #[test]
    fn edge_detection_corners_and_sides() {
        let (w, h, d) = (500, 400, 8);
        assert_eq!(ResizeEdge::from_border_distance(3, 3, w, h, d), Some(ResizeEdge::TopLeft));
        assert_eq!(ResizeEdge::from_border_distance(495, 395, w, h, d), Some(ResizeEdge::BottomRight));
        assert_eq!(ResizeEdge::from_border_distance(3, 200, w, h, d), Some(ResizeEdge::Left));
        assert_eq!(ResizeEdge::from_border_distance(250, 395, w, h, d), Some(ResizeEdge::Bottom));
        assert_eq!(ResizeEdge::from_border_distance(250, 200, w, h, d), None);
    }

    #[test]
    fn xdg_edge_values_match_protocol() {
        assert_eq!(ResizeEdge::Top.to_xdg(), 0);
        assert_eq!(ResizeEdge::BottomLeft.to_xdg(), 6);
        assert_eq!(ResizeEdge::BottomRight.to_xdg(), 10);
    }
}
