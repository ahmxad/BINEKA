use std::time::Duration;

use super::activity::Activity;
use super::behavior::Behavior;
use super::cat::Cat;
use super::geometry::Rect;
use super::personality::Personality;
use super::rng::Rng;

/// What changed during one [`Pet::tick`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PetUpdate {
    /// The cat's position changed: the window has to be moved.
    pub moved: bool,
    /// The activity or the walking direction changed: the picture has to be
    /// redrawn.
    pub redraw: bool,
}

/// A cat with a mind of its own: a body that can walk (see [`Cat`]) and a
/// [`Behavior`] that decides when to walk, stand, sit or sleep.
///
/// # Examples
///
/// ```
/// use std::time::Duration;
/// use bineka::sim::{Activity, Personality, Pet, Rect, Rng};
///
/// let screen = Rect::new(0.0, 0.0, 1366.0, 768.0);
/// let personality = Personality { walk: 5, idle: 2, sit: 3, sleep: 1, play: 0, stretch: 0 };
/// let mut pet = Pet::new(64.0, 60.0, personality, Rng::new(1));
/// assert_eq!(pet.activity(), Activity::Walk);
///
/// let update = pet.tick(Duration::from_millis(500), screen, 48.0);
/// assert!(update.moved); // it started walking right away
/// ```
#[derive(Debug, Clone)]
pub struct Pet {
    body: Cat,
    behavior: Behavior,
    rng: Rng,
}

impl Pet {
    /// Creates a pet whose body is a square of `size` pixels that walks
    /// `speed` pixels per second. The `rng` drives all its decisions.
    pub fn new(size: f32, speed: f32, personality: Personality, mut rng: Rng) -> Self {
        let behavior = Behavior::new(personality, &mut rng);
        Self {
            body: Cat::new(size, speed),
            behavior,
            rng,
        }
    }

    /// Left edge of the pet's bounding box.
    pub fn x(&self) -> f32 {
        self.body.x
    }

    /// Top edge of the pet's bounding box.
    pub fn y(&self) -> f32 {
        self.body.y
    }

    /// What the pet is doing now.
    pub fn activity(&self) -> Activity {
        self.behavior.activity()
    }

    /// Whether the pet is facing right (sprites are mirrored when it is not).
    pub fn facing_right(&self) -> bool {
        self.body.facing_right()
    }

    /// Wakes the pet up if it is asleep. Returns `true` if the activity
    /// changed.
    pub fn wake_up(&mut self) -> bool {
        self.behavior.wake_up(&mut self.rng)
    }

    /// The user picks the pet up: whatever it was doing, it sits afterwards.
    pub fn pick_up(&mut self) {
        self.behavior.sit_down(&mut self.rng);
    }

    /// Puts the pet at `(x, y)`. It stays there; the next [`tick`](Self::tick)
    /// pulls it back if that is outside the area.
    pub fn place(&mut self, x: f32, y: f32) {
        self.body.place(x, y);
    }

    /// Moves the pet forward by `dt`: decides what it does, and walks it
    /// along the floor of `area` when it is walking.
    pub fn tick(&mut self, dt: Duration, area: Rect, floor_margin: f32) -> PetUpdate {
        let activity_before = self.behavior.activity();
        let facing_before = self.body.facing_right();
        let position_before = (self.body.x, self.body.y);

        let changed = self.behavior.advance(dt, &mut self.rng);
        if changed && self.behavior.activity() == Activity::Walk && self.rng.coin_flip() {
            // Starting a new walk, sometimes in the other direction.
            self.body.turn_around();
        }

        match self.behavior.activity() {
            Activity::Walk => self.body.walk(dt.as_secs_f32(), area, floor_margin),
            _ => self.body.stand(area, floor_margin),
        }

        PetUpdate {
            moved: (self.body.x, self.body.y) != position_before,
            redraw: self.behavior.activity() != activity_before
                || self.body.facing_right() != facing_before,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    // `proptest::prelude` also exports a `Rng`; use ours explicitly.
    use crate::sim::Rng;

    const SCREEN: Rect = Rect {
        x: 0.0,
        y: 0.0,
        width: 1366.0,
        height: 768.0,
    };
    const TICK: Duration = Duration::from_millis(80);
    const BALANCED: Personality = Personality {
        walk: 3,
        idle: 3,
        sit: 3,
        sleep: 3,
        play: 0,
        stretch: 0,
    };

    fn pet(seed: u64) -> Pet {
        Pet::new(64.0, 60.0, BALANCED, Rng::new(seed))
    }

    #[test]
    fn a_new_pet_walks_right_away() {
        let mut p = pet(1);
        assert_eq!(p.activity(), Activity::Walk);
        let update = p.tick(TICK, SCREEN, 48.0);
        assert!(update.moved);
    }

    #[test]
    fn a_pet_that_is_not_walking_stands_still() {
        let mut p = pet(3);
        let mut standing_ticks = 0;
        for _ in 0..20_000 {
            let x = p.x();
            let update = p.tick(TICK, SCREEN, 48.0);
            if p.activity() != Activity::Walk && !update.redraw {
                assert_eq!(p.x(), x);
                assert!(!update.moved);
                standing_ticks += 1;
            }
        }
        assert!(standing_ticks > 100, "the pet never stood still");
    }

    #[test]
    fn a_change_of_activity_asks_for_a_redraw() {
        let mut p = pet(5);
        let mut last = p.activity();
        let mut changes = 0;
        for _ in 0..5_000 {
            let update = p.tick(TICK, SCREEN, 48.0);
            if p.activity() != last {
                assert!(update.redraw);
                last = p.activity();
                changes += 1;
            }
        }
        assert!(changes > 5);
    }

    #[test]
    fn waking_a_sleeping_pet_makes_it_sit_up() {
        let mut p = pet(11);
        while p.activity() != Activity::Sleep {
            p.tick(TICK, SCREEN, 48.0);
        }
        assert!(p.wake_up());
        assert_eq!(p.activity(), Activity::Sit);
        assert!(!p.wake_up());
    }

    #[test]
    fn a_pet_that_was_carried_sits_where_it_was_put() {
        let mut p = pet(11);
        while p.activity() != Activity::Sleep {
            p.tick(TICK, SCREEN, 48.0);
        }
        p.pick_up();
        p.place(300.0, 200.0);
        let update = p.tick(Duration::ZERO, SCREEN, 48.0);
        assert!(!update.moved);
        assert_eq!((p.x(), p.y()), (300.0, 200.0));
        assert_eq!(p.activity(), Activity::Sit);
    }

    #[test]
    fn a_pet_is_pulled_back_inside_a_smaller_area() {
        let mut p = pet(7);

        // Walk until the pet is far to the right on the big screen.
        let mut far_right = false;
        for _ in 0..200_000 {
            p.tick(TICK, SCREEN, 48.0);
            if p.x() > 1100.0 {
                far_right = true;
                break;
            }
        }
        assert!(far_right, "the pet never reached the right side");

        // The monitor shrinks: the pet is now outside the new area.
        let small = Rect::new(0.0, 0.0, 1024.0, 600.0);
        let update = p.tick(TICK, small, 48.0);

        assert!(update.moved, "the window has to be moved back");
        assert!(p.x() >= small.x && p.x() <= small.right() - 64.0);
        assert_eq!(p.y(), small.bottom() - 64.0 - 48.0);
    }

    proptest! {
        #[test]
        fn the_pet_always_stays_on_the_floor_inside_the_area(
            seed in any::<u64>(),
            area_x in -2000.0f32..2000.0, width in 1.0f32..4000.0, height in 100.0f32..3000.0,
            margin in 0.0f32..200.0,
            steps_ms in prop::collection::vec(1u64..30_000, 1..80),
        ) {
            let area = Rect::new(area_x, 0.0, width, height);
            let mut p = Pet::new(64.0, 80.0, BALANCED, Rng::new(seed));
            let min_x = area.x;
            let max_x = (area.right() - 64.0).max(min_x);

            for ms in steps_ms {
                p.tick(Duration::from_millis(ms), area, margin);
                prop_assert!(p.x() >= min_x && p.x() <= max_x);
                prop_assert_eq!(p.y(), area.bottom() - 64.0 - margin);
            }
        }
                #[test]
        fn the_pet_stays_inside_the_area_after_the_area_changes(
            seed in any::<u64>(),
            first_width in 200.0f32..4000.0, first_height in 100.0f32..3000.0,
            second_width in 200.0f32..4000.0, second_height in 100.0f32..3000.0,
            margin in 0.0f32..100.0,
            steps_before in prop::collection::vec(1u64..30_000, 1..40),
            steps_after in prop::collection::vec(1u64..30_000, 1..40),
        ) {
            let first = Rect::new(0.0, 0.0, first_width, first_height);
            let second = Rect::new(0.0, 0.0, second_width, second_height);
            let mut p = Pet::new(64.0, 80.0, BALANCED, Rng::new(seed));

            for ms in steps_before {
                p.tick(Duration::from_millis(ms), first, margin);
            }

            let max_x = (second.right() - 64.0).max(second.x);
            for ms in steps_after {
                p.tick(Duration::from_millis(ms), second, margin);
                prop_assert!(p.x() >= second.x && p.x() <= max_x);
                prop_assert_eq!(p.y(), second.bottom() - 64.0 - margin);
            }
        }
    }
}
