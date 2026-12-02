use super::geometry::Rect;

/// The cat's physical state: where it stands and which way it walks.
///
/// Behaviour states such as sitting or sleeping will be added later;
/// for now the cat only patrols the floor from edge to edge.
///
/// # Examples
///
/// ```
/// use desktop_cat::sim::{Cat, Rect};
///
/// let screen = Rect::new(0.0, 0.0, 200.0, 100.0);
/// let mut cat = Cat::new(20.0, 10.0); // 20 px sprite, 10 px per second
///
/// cat.update(1.0, screen, 0.0);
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
    size: f32,
    speed: f32,
    /// `+1.0` walks right, `-1.0` walks left.
    direction: f32,
}

impl Cat {
    /// Creates a cat with a square bounding box of `size` pixels that walks
    /// `speed` pixels per second. It starts at the origin, walking right.
    pub fn new(size: f32, speed: f32) -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            size,
            speed,
            direction: 1.0,
        }
    }

    /// Advances the simulation by `dt` seconds.
    ///
    /// The cat walks inside `area`, keeping its feet `floor_margin` pixels
    /// above the bottom edge, and turns around when it reaches either side.
    /// If `area` is narrower than the cat, the cat stays at the left edge.
    pub fn update(&mut self, dt: f32, area: Rect, floor_margin: f32) {
        self.y = area.bottom() - self.size - floor_margin;

        let min_x = area.x;
        let max_x = (area.right() - self.size).max(min_x);
        if max_x <= min_x {
            self.x = min_x;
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

    /// Returns `true` while the cat walks to the right.
    ///
    /// Sprites are drawn facing right and mirrored when this is `false`.
    pub fn facing_right(&self) -> bool {
        self.direction > 0.0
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
        cat.update(1.0, AREA, 0.0);
        assert_eq!(cat.x, 10.0);
    }

    #[test]
    fn turns_around_at_right_edge() {
        let mut cat = Cat::new(20.0, 100.0);
        cat.x = 170.0;
        cat.update(1.0, AREA, 0.0);
        assert_eq!(cat.x, 180.0); // area width minus sprite size
        assert!(!cat.facing_right());
    }

    #[test]
    fn turns_around_at_left_edge() {
        let mut cat = Cat::new(20.0, 100.0);
        cat.x = 180.0;
        cat.update(1.0, AREA, 0.0); // hits the right edge, now walks left
        cat.update(5.0, AREA, 0.0); // overshoots the left edge
        assert_eq!(cat.x, 0.0);
        assert!(cat.facing_right());
    }

    #[test]
    fn stays_on_floor() {
        let mut cat = Cat::new(20.0, 10.0);
        cat.update(0.1, AREA, 5.0);
        assert_eq!(cat.y, 75.0); // 100 - 20 - 5
    }

    #[test]
    fn stays_put_when_area_is_narrower_than_the_cat() {
        let narrow = Rect::new(10.0, 0.0, 15.0, 100.0);
        let mut cat = Cat::new(20.0, 50.0);
        for _ in 0..10 {
            cat.update(0.5, narrow, 0.0);
            assert_eq!(cat.x, 10.0);
            assert!(cat.facing_right(), "must not flicker between directions");
        }
    }

    proptest! {
        #[test]
        fn never_leaves_the_walk_area(
            area_x in -2000.0f32..2000.0,
            width in 1.0f32..4000.0,
            height in 100.0f32..3000.0,
            size in 8.0f32..256.0,
            speed in 0.0f32..2000.0,
            margin in 0.0f32..200.0,
            dts in prop::collection::vec(0.0f32..60.0, 1..200),
        ) {
            let area = Rect::new(area_x, 0.0, width, height);
            let min_x = area.x;
            let max_x = (area.right() - size).max(min_x);
            let mut cat = Cat::new(size, speed);

            for dt in dts {
                cat.update(dt, area, margin);
                prop_assert!(cat.x >= min_x && cat.x <= max_x);
                prop_assert_eq!(cat.y, area.bottom() - size - margin);
            }
        }
    }
}
