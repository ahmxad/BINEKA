use super::geometry::Rect;

/// The cat's body: where it stands and which way it faces.
///
/// A `Cat` knows how to walk and how to stand still, but not when to do
/// either: that is decided by [`Behavior`](super::Behavior), and
/// [`Pet`](super::Pet) puts the two together.
///
/// # Examples
///
/// ```
/// use bineka::sim::{Cat, Rect};
///
/// let screen = Rect::new(0.0, 0.0, 200.0, 100.0);
/// let mut cat = Cat::new(20.0, 10.0); // 20 px sprite, 10 px per second
///
/// cat.walk(1.0, screen, 0.0);
///
/// assert_eq!(cat.x, 10.0);
/// assert_eq!(cat.y, 80.0); // standing on the floor
/// assert!(cat.facing_right());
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
    speed: f32,
    /// `+1.0` faces right, `-1.0` faces left.
    direction: f32,
}

impl Cat {
    /// Creates a cat with a square bounding box of `size` pixels that walks
    /// `speed` pixels per second. It starts at the origin, facing right.
    pub fn new(size: f32, speed: f32) -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            placed_y: None,
            size,
            speed,
            direction: 1.0,
        }
    }

    /// Walks for `dt` seconds inside `area`, keeping the feet `floor_margin`
    /// pixels above the bottom edge, and turns around at either side.
    /// If `area` is narrower than the cat, the cat stays at the left edge.
    pub fn walk(&mut self, dt: f32, area: Rect, floor_margin: f32) {
        self.stand(area, floor_margin);

        let (min_x, max_x) = self.horizontal_range(area);
        if max_x <= min_x {
            return;
        }

        self.x += self.direction * self.speed * dt;

        if self.x <= min_x {
            self.x = min_x;
            self.direction = 1.0;
        } else if self.x >= max_x {
            self.x = max_x;
            self.direction = -1.0;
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
        let (min_x, max_x) = self.horizontal_range(area);
        self.x = self.x.clamp(min_x, max_x);
    }

    /// Makes the cat face the other way.
    pub fn turn_around(&mut self) {
        self.direction = -self.direction;
    }

    /// Returns `true` while the cat faces right.
    ///
    /// Sprites are drawn facing right and mirrored when this is `false`.
    pub fn facing_right(&self) -> bool {
        self.direction > 0.0
    }

    fn horizontal_range(&self, area: Rect) -> (f32, f32) {
        let min_x = area.x;
        (min_x, (area.right() - self.size).max(min_x))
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
    fn walks_right_at_speed() {
        let mut cat = Cat::new(20.0, 10.0);
        cat.walk(1.0, AREA, 0.0);
        assert_eq!(cat.x, 10.0);
    }

    #[test]
    fn turns_around_at_right_edge() {
        let mut cat = Cat::new(20.0, 100.0);
        cat.x = 170.0;
        cat.walk(1.0, AREA, 0.0);
        assert_eq!(cat.x, 180.0); // area width minus sprite size
        assert!(!cat.facing_right());
    }

    #[test]
    fn turns_around_at_left_edge() {
        let mut cat = Cat::new(20.0, 100.0);
        cat.x = 180.0;
        cat.walk(1.0, AREA, 0.0); // hits the right edge, now walks left
        cat.walk(5.0, AREA, 0.0); // overshoots the left edge
        assert_eq!(cat.x, 0.0);
        assert!(cat.facing_right());
    }

    #[test]
    fn stays_on_floor() {
        let mut cat = Cat::new(20.0, 10.0);
        cat.walk(0.1, AREA, 5.0);
        assert_eq!(cat.y, 75.0); // 100 - 20 - 5
    }

    #[test]
    fn standing_does_not_move_the_cat_sideways() {
        let mut cat = Cat::new(20.0, 50.0);
        cat.x = 60.0;
        cat.stand(AREA, 0.0);
        assert_eq!(cat.x, 60.0);
        assert_eq!(cat.y, 80.0);
    }

    #[test]
    fn standing_pulls_a_cat_back_into_a_smaller_area() {
        let mut cat = Cat::new(20.0, 50.0);
        cat.x = 180.0;
        cat.stand(Rect::new(0.0, 0.0, 100.0, 100.0), 0.0);
        assert_eq!(cat.x, 80.0); // area width minus sprite size
    }

    #[test]
    fn a_placed_cat_stays_where_it_was_put() {
        let mut cat = Cat::new(20.0, 50.0);
        cat.place(60.0, 30.0);
        cat.stand(AREA, 5.0);
        assert_eq!((cat.x, cat.y), (60.0, 30.0));
    }

    #[test]
    fn turning_around_flips_the_direction_and_back() {
        let mut cat = Cat::new(20.0, 50.0);
        assert!(cat.facing_right());
        cat.turn_around();
        assert!(!cat.facing_right());
        cat.turn_around();
        assert!(cat.facing_right());
    }

    #[test]
    fn stays_put_when_area_is_narrower_than_the_cat() {
        let narrow = Rect::new(10.0, 0.0, 15.0, 100.0);
        let mut cat = Cat::new(20.0, 50.0);
        for _ in 0..10 {
            cat.walk(0.5, narrow, 0.0);
            assert_eq!(cat.x, 10.0);
            assert!(cat.facing_right(), "must not flicker between directions");
        }
    }

    proptest! {
        #[test]
        fn a_placed_cat_always_ends_up_inside_the_area(
            x in -5000.0f32..5000.0, y in -5000.0f32..5000.0,
            area_x in -2000.0f32..2000.0, area_y in -2000.0f32..2000.0,
            width in 64.0f32..4000.0, height in 64.0f32..3000.0,
        ) {
            let area = Rect::new(area_x, area_y, width, height);
            let mut cat = Cat::new(64.0, 0.0);
            cat.place(x, y);
            cat.stand(area, 48.0);
            prop_assert!(cat.x >= area.x && cat.x <= (area.right() - 64.0).max(area.x));
            prop_assert!(cat.y >= area.y && cat.y <= (area.bottom() - 64.0).max(area.y));
        }

        #[test]
        fn never_leaves_the_walk_area_whatever_it_does(
            area_x in -2000.0f32..2000.0,
            width in 1.0f32..4000.0,
            height in 100.0f32..3000.0,
            size in 8.0f32..256.0,
            speed in 0.0f32..2000.0,
            margin in 0.0f32..200.0,
            actions in prop::collection::vec((0.0f32..60.0, 0u8..3), 1..200),
        ) {
            let area = Rect::new(area_x, 0.0, width, height);
            let min_x = area.x;
            let max_x = (area.right() - size).max(min_x);
            let mut cat = Cat::new(size, speed);

            for (dt, action) in actions {
                match action {
                    0 => cat.walk(dt, area, margin),
                    1 => cat.stand(area, margin),
                    _ => cat.turn_around(),
                }
                prop_assert!(cat.x >= min_x && cat.x <= max_x || action == 2);
                if action != 2 {
                    prop_assert_eq!(cat.y, area.bottom() - size - margin);
                }
            }
        }
    }
}
