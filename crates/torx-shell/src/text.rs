//! Text and icon specs. Shaping/rasterizing happens in the compositor
//! (cosmic-text); the shell only describes intent.

/// Horizontal text alignment inside its box.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

/// Font weights the shell uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weight {
    Regular = 400,
    Medium = 500,
    Semibold = 600,
    Bold = 700,
}

/// A single-line text run.
#[derive(Debug, Clone, PartialEq)]
pub struct TextSpec {
    pub content: String,
    /// Logical pixel size of the font.
    pub size: f32,
    /// Font family hint; the compositor falls back to the default.
    pub family: Option<String>,
    pub weight: u32,
    pub color: torx_style::Color,
    pub align: Align,
    /// Alignment box width in logical px (set by paint_tree from the
    /// node's rect). 0.0 = align relative to the whole surface.
    pub max_width: f32,
}

impl TextSpec {
    pub fn new(content: impl Into<String>, size: f32) -> Self {
        TextSpec {
            content: content.into(),
            size,
            family: None,
            weight: 400,
            color: torx_style::Color::rgb(232, 232, 238),
            align: Align::Left,
            max_width: 0.0,
        }
    }

    pub fn color(mut self, color: torx_style::Color) -> Self {
        self.color = color;
        self
    }

    pub fn weight(mut self, weight: u32) -> Self {
        self.weight = weight;
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }
}

/// An icon request. `name` is a freedesktop icon name; resolution against
/// the icon theme happens in torx-services.
#[derive(Debug, Clone, PartialEq)]
pub struct IconSpec {
    pub name: String,
    /// Desired square size in logical pixels.
    pub size: u32,
    /// Tint applied over the icon (alpha blend); None = draw as-is.
    pub tint: Option<torx_style::Color>,
    /// A real bitmap (embedded brand asset or themed PNG) will be
    /// composited over this box, the rasterizer skips the letter tile.
    pub bitmap: bool,
    /// Brand marks: never tinted, never faked with a tile.
    pub no_tint: bool,
    /// Explicit box height when the bitmap is not square (wallpaper
    /// images); None = square `size` × `size`.
    pub size_h: Option<u32>,
}

impl IconSpec {
    pub fn new(name: impl Into<String>, size: u32) -> Self {
        IconSpec { name: name.into(), size, tint: None, bitmap: false, no_tint: false, size_h: None }
    }

    /// Mark as a brand bitmap: no tint, no letter-tile fallback.
    pub fn no_tint(mut self) -> Self {
        self.no_tint = true;
        self
    }

    /// Mark that a real PNG will overlay this box (skips the tile).
    pub fn bitmap(mut self, on: bool) -> Self {
        self.bitmap = on;
        self
    }

    /// Set a non-square box height (width stays `size`).
    pub fn box_h(mut self, h: u32) -> Self {
        self.size_h = Some(h);
        self
    }
}
