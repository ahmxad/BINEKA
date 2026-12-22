use super::geometry::Rect;

/// The cat's body: where it is.
///
/// A `Cat` knows nothing about what the cat does: that is decided by
/// [`Behavior`](super::Behavior), and [`Pet`](super::Pet) puts the two together.
///
/// # Examples
///
/// ```
/// use bineka::sim::{Cat, Rect};
///
/// let screen = Rect::new(0.0, 0.0, 200.0, 100.0);
/// let mut cat = Cat::new(20.0);
///
/// cat.stand(screen, 0.0);
/// assert_eq!((cat.x, cat.y), (0.0, 80.0)); // on the floor
///
/// cat.place(50.0, 30.0);
/// cat.stand(screen, 0.0);
/// assert_eq!((cat.x, cat.y), (50.0, 30.0)); // where it was put
/// ```
#[derive(Debug, Clone)]
pub struct Cat {
    /// Left edge of the cat's bounding box.
    pub x: f32,
    /// Top edge of the cat's bounding box.
    pub y: f32,
    /// Where the cat was put down. `None` keeps it on the floor.
    placed_y: Option<f32>,
    size: f32,
}

impl Cat {
    /// Creates a cat with a square bounding box of `size` pixels at the
    /// origin.
    pub fn new(size: f32) -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            placed_y: None,
            size,
        }
    }

    /// Puts the cat at `(x, y)`, where it stays instead of on the floor.
    pub fn place(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
        self.placed_y = Some(y);
    }

    /// Stands still on the floor of `area`, or at the height where the cat was
    /// [placed](Self::place). The cat is only moved if it
    /// would otherwise be outside the area (for example after the screen
    /// became smaller).
    pub fn stand(&mut self, area: Rect, floor_margin: f32) {
        self.y = match self.placed_y {
            Some(y) => y.clamp(area.y, (area.bottom() - self.size).max(area.y)),
            None => area.bottom() - self.size - floor_margin,
        };
        self.x = self.x.clamp(area.x, (area.right() - self.size).max(area.x));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    const AREA: Rect = Rect {
        x: 0.0,
        y: 0.0,
        width: 200.0,
        height: 100.0,
    };

    #[test]
    fn stands_on_the_floor() {
        let mut cat = Cat::new(20.0);
        cat.stand(AREA, 5.0);
        assert_eq!(cat.y, 75.0); // 100 - 20 - 5
    }

    #[test]
    fn standing_does_not_move_the_cat_sideways() {
        let mut cat = Cat::new(20.0);
        cat.x = 60.0;
        cat.stand(AREA, 0.0);
        assert_eq!(cat.x, 60.0);
        assert_eq!(cat.y, 80.0);
    }

    #[test]
    fn standing_pulls_a_cat_back_into_a_smaller_area() {
        let mut cat = Cat::new(20.0);
        cat.x = 180.0;
        cat.stand(Rect::new(0.0, 0.0, 100.0, 100.0), 0.0);
        assert_eq!(cat.x, 80.0); // area width minus sprite size
    }

    #[test]
    fn a_placed_cat_stays_where_it_was_put() {
        let mut cat = Cat::new(20.0);
        cat.place(60.0, 30.0);
        cat.stand(AREA, 5.0);
        assert_eq!((cat.x, cat.y), (60.0, 30.0));
    }

    #[test]
    fn stays_at_the_left_edge_of_an_area_narrower_than_the_cat() {
        let mut cat = Cat::new(20.0);
        cat.stand(Rect::new(10.0, 0.0, 15.0, 100.0), 0.0);
        assert_eq!(cat.x, 10.0);
    }

    proptest! {
        #[test]
        fn a_placed_cat_always_ends_up_inside_the_area(
            x in -5000.0f32..5000.0, y in -5000.0f32..5000.0,
            area_x in -2000.0f32..2000.0, area_y in -2000.0f32..2000.0,
            width in 64.0f32..4000.0, height in 64.0f32..3000.0,
        ) {
            let area = Rect::new(area_x, area_y, width, height);
            let mut cat = Cat::new(64.0);
            cat.place(x, y);
            cat.stand(area, 48.0);
            prop_assert!(cat.x >= area.x && cat.x <= (area.right() - 64.0).max(area.x));
            prop_assert!(cat.y >= area.y && cat.y <= (area.bottom() - 64.0).max(area.y));
        }
    }
}
