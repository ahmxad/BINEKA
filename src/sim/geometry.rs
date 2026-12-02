/// An axis-aligned rectangle in screen pixels.
///
/// # Examples
///
/// ```
/// use desktop_cat::sim::Rect;
///
/// let screen = Rect::new(0.0, 0.0, 1366.0, 768.0);
/// assert_eq!(screen.right(), 1366.0);
/// assert_eq!(screen.bottom(), 768.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    /// Left edge.
    pub x: f32,
    /// Top edge.
    pub y: f32,
    /// Horizontal extent.
    pub width: f32,
    /// Vertical extent.
    pub height: f32,
}

impl Rect {
    /// Creates a rectangle from its top-left corner and its size.
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// X coordinate of the right edge.
    pub fn right(&self) -> f32 {
        self.x + self.width
    }

    /// Y coordinate of the bottom edge.
    pub fn bottom(&self) -> f32 {
        self.y + self.height
    }
}
