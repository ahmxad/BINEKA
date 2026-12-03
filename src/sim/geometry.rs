/// An axis-aligned rectangle in screen pixels.
///
/// # Examples
///
/// ```
/// use bineka::sim::Rect;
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

    /// Returns `true` if the point lies inside the rectangle.
    ///
    /// The left and top edges are inside, the right and bottom edges are not,
    /// so adjacent rectangles never both contain the same point.
    ///
    /// ```
    /// use bineka::sim::Rect;
    ///
    /// let button = Rect::new(10.0, 10.0, 100.0, 40.0);
    /// assert!(button.contains(10.0, 10.0));
    /// assert!(button.contains(60.0, 30.0));
    /// assert!(!button.contains(110.0, 30.0)); // right edge is outside
    /// ```
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn edges_follow_the_half_open_convention() {
        let r = Rect::new(0.0, 0.0, 10.0, 10.0);
        assert!(r.contains(0.0, 0.0));
        assert!(r.contains(9.99, 9.99));
        assert!(!r.contains(10.0, 5.0));
        assert!(!r.contains(5.0, 10.0));
        assert!(!r.contains(-0.01, 5.0));
    }

    proptest! {
        #[test]
        fn contains_matches_the_coordinate_ranges(
            x in -500.0f32..500.0, y in -500.0f32..500.0,
            w in 0.0f32..500.0, h in 0.0f32..500.0,
            px in -1000.0f32..1000.0, py in -1000.0f32..1000.0,
        ) {
            let r = Rect::new(x, y, w, h);
            let expected = px >= x && px < x + w && py >= y && py < y + h;
            prop_assert_eq!(r.contains(px, py), expected);
        }
    }
}
