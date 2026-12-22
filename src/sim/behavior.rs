use std::time::Duration;

use super::activity::Activity;
use super::personality::Personality;
use super::rng::Rng;
use crate::config::STRETCH_TIME;

/// A span of time with a positive lower bound.
///
/// # Examples
///
/// ```
/// use std::time::Duration;
/// use bineka::sim::{DurationRange, Rng};
///
/// let range = DurationRange::new(Duration::from_secs(2), Duration::from_secs(5));
/// let d = range.sample(&mut Rng::new(1));
/// assert!(d >= range.min() && d <= range.max());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DurationRange {
    min: Duration,
    max: Duration,
}

impl DurationRange {
    /// Creates a range.
    ///
    /// # Panics
    ///
    /// Panics if `min` is zero or greater than `max`. A zero minimum would
    /// let an activity end instantly, forever.
    pub const fn new(min: Duration, max: Duration) -> Self {
        assert!(min.as_nanos() > 0, "the minimum duration must be positive");
        assert!(min.as_nanos() <= max.as_nanos(), "min must not exceed max");
        Self { min, max }
    }

    /// The shortest duration.
    pub const fn min(&self) -> Duration {
        self.min
    }

    /// The longest duration.
    pub const fn max(&self) -> Duration {
        self.max
    }

    /// Picks a random duration from the range.
    pub fn sample(&self, rng: &mut Rng) -> Duration {
        rng.duration_between(self.min, self.max)
    }
}

/// How long each activity lasts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timings {
    /// Duration of a walk.
    pub walk: DurationRange,
    /// Duration of standing around.
    pub idle: DurationRange,
    /// Duration of sitting.
    pub sit: DurationRange,
    /// Duration of a sleep.
    pub sleep: DurationRange,
    /// Duration of playing.
    pub play: DurationRange,
    /// Duration of a stretch.
    pub stretch: DurationRange,
}

impl Timings {
    /// The durations used by the application.
    pub const STANDARD: Timings = Timings {
        walk: DurationRange::new(Duration::from_secs(6), Duration::from_secs(16)),
        idle: DurationRange::new(Duration::from_secs(2), Duration::from_secs(6)),
        sit: DurationRange::new(Duration::from_secs(5), Duration::from_secs(14)),
        sleep: DurationRange::new(Duration::from_secs(20), Duration::from_secs(60)),
        play: DurationRange::new(Duration::from_secs(3), Duration::from_secs(7)),
        // Exactly one pass: a second stretch right away looks odd.
        stretch: DurationRange::new(STRETCH_TIME, STRETCH_TIME),
    };

    /// The range for one activity.
    pub const fn range(&self, activity: Activity) -> DurationRange {
        match activity {
            Activity::Walk => self.walk,
            Activity::Idle => self.idle,
            Activity::Sit => self.sit,
            Activity::Sleep => self.sleep,
            Activity::Play => self.play,
            Activity::Stretch => self.stretch,
        }
    }
}

/// Decides what the cat does and for how long.
///
/// The cat starts walking, or standing if it never walks. When an activity runs out, the next one is chosen
/// at random among [`Activity::successors`], weighted by the cat's
/// [`Personality`]. The randomness comes from an [`Rng`] that the caller
/// passes in, so the whole sequence is reproducible.
///
/// # Examples
///
/// ```
/// use std::time::Duration;
/// use bineka::sim::{Activity, Behavior, Personality, Rng};
///
/// let mut rng = Rng::new(1);
/// let personality = Personality { walk: 5, idle: 2, sit: 3, sleep: 1, play: 0, stretch: 0 };
/// let mut behavior = Behavior::new(personality, &mut rng);
/// assert_eq!(behavior.activity(), Activity::Walk);
///
/// // After a long time something else has happened.
/// behavior.advance(Duration::from_secs(60), &mut rng);
/// assert!(Activity::ALL.contains(&behavior.activity()));
/// ```
#[derive(Debug, Clone)]
pub struct Behavior {
    activity: Activity,
    remaining: Duration,
    personality: Personality,
    timings: Timings,
}

impl Behavior {
    /// Creates a behavior with the standard timings.
    pub fn new(personality: Personality, rng: &mut Rng) -> Self {
        Self::with_timings(personality, Timings::STANDARD, rng)
    }

    /// Creates a behavior with custom timings.
    pub fn with_timings(personality: Personality, timings: Timings, rng: &mut Rng) -> Self {
        let activity = if personality.walk > 0 {
            Activity::Walk
        } else {
            Activity::Idle
        };
        Self {
            activity,
            remaining: timings.range(activity).sample(rng),
            personality,
            timings,
        }
    }

    /// What the cat is doing now.
    pub fn activity(&self) -> Activity {
        self.activity
    }

    /// How much longer the current activity lasts.
    pub fn remaining(&self) -> Duration {
        self.remaining
    }

    /// Moves time forward by `dt`, switching activities as often as needed.
    /// Returns `true` if the activity is different afterwards.
    pub fn advance(&mut self, dt: Duration, rng: &mut Rng) -> bool {
        let before = self.activity;
        let mut left = dt;

        while left >= self.remaining {
            left -= self.remaining;
            let next = self.choose_next(rng);
            self.switch_to(next, rng);
        }
        self.remaining -= left;

        self.activity != before
    }

    /// Wakes the cat up if it is asleep: it sits up. Returns `true` if the
    /// activity changed.
    pub fn wake_up(&mut self, rng: &mut Rng) -> bool {
        if self.activity == Activity::Sleep {
            self.switch_to(Activity::Sit, rng);
            true
        } else {
            false
        }
    }

    /// Makes the cat sit, whatever it was doing.
    pub fn sit_down(&mut self, rng: &mut Rng) {
        self.switch_to(Activity::Sit, rng);
    }

    fn switch_to(&mut self, activity: Activity, rng: &mut Rng) {
        self.activity = activity;
        self.remaining = self.timings.range(activity).sample(rng);
    }

    fn choose_next(&self, rng: &mut Rng) -> Activity {
        let options = self.activity.successors();
        let total: u32 = options
            .iter()
            .map(|a| u32::from(self.personality.weight(*a)))
            .sum();

        if total == 0 {
            return options[rng.below(options.len() as u32) as usize];
        }

        let mut roll = rng.below(total);
        for option in options {
            let weight = u32::from(self.personality.weight(*option));
            if roll < weight {
                return *option;
            }
            roll -= weight;
        }
        options[options.len() - 1]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    // `proptest::prelude` also exports a `Rng`; use ours explicitly.
    use crate::sim::Rng;

    const BALANCED: Personality = Personality {
        walk: 3,
        idle: 3,
        sit: 3,
        sleep: 3,
        play: 0,
        stretch: 0,
    };

    fn behavior(personality: Personality, seed: u64) -> (Behavior, Rng) {
        let mut rng = Rng::new(seed);
        (Behavior::new(personality, &mut rng), rng)
    }

    #[test]
    fn starts_with_a_walk_within_the_walk_timing() {
        let (b, _) = behavior(BALANCED, 1);
        assert_eq!(b.activity(), Activity::Walk);
        let walk = Timings::STANDARD.walk;
        assert!(b.remaining() >= walk.min() && b.remaining() <= walk.max());
    }

    #[test]
    fn a_cat_without_a_walk_weight_never_walks() {
        let homebody = Personality {
            walk: 0,
            ..BALANCED
        };
        let (mut b, mut rng) = behavior(homebody, 1);
        for _ in 0..1_000 {
            assert_ne!(b.activity(), Activity::Walk);
            b.advance(b.remaining(), &mut rng);
        }
    }

    #[test]
    fn nothing_changes_while_time_remains() {
        let (mut b, mut rng) = behavior(BALANCED, 1);
        let before = b.remaining();
        assert!(!b.advance(Duration::from_millis(100), &mut rng));
        assert_eq!(b.activity(), Activity::Walk);
        assert_eq!(b.remaining(), before - Duration::from_millis(100));
    }

    #[test]
    fn the_activity_changes_once_the_time_is_up() {
        let (mut b, mut rng) = behavior(BALANCED, 1);
        let walk_time = b.remaining();
        assert!(b.advance(walk_time, &mut rng));
        assert_ne!(b.activity(), Activity::Walk);
        assert!(Activity::Walk.successors().contains(&b.activity()));
    }

    #[test]
    fn waking_up_turns_sleep_into_sitting_and_ignores_other_activities() {
        let (mut b, mut rng) = behavior(BALANCED, 1);
        assert!(!b.wake_up(&mut rng));
        assert_eq!(b.activity(), Activity::Walk);

        b.activity = Activity::Sleep;
        assert!(b.wake_up(&mut rng));
        assert_eq!(b.activity(), Activity::Sit);
    }

    #[test]
    fn a_cat_that_only_likes_one_option_always_picks_it() {
        let only_sleep = Personality {
            walk: 0,
            idle: 0,
            sit: 1,
            sleep: 1000,
            play: 0,
            stretch: 0,
        };
        let mut sleeps = 0;
        for seed in 0..200 {
            let (mut b, mut rng) = behavior(only_sleep, seed);
            b.activity = Activity::Sit;
            b.remaining = Duration::from_millis(1);
            b.advance(Duration::from_millis(1), &mut rng);
            sleeps += usize::from(b.activity() == Activity::Sleep);
        }
        assert!(sleeps > 190, "slept {sleeps} of 200 times");
    }

    #[test]
    fn all_zero_weights_fall_back_to_a_uniform_choice() {
        let nothing = Personality {
            walk: 0,
            idle: 0,
            sit: 0,
            sleep: 0,
            play: 0,
            stretch: 0,
        };
        let mut seen = Vec::new();
        for seed in 0..100 {
            let (mut b, mut rng) = behavior(nothing, seed);
            b.activity = Activity::Sit;
            b.remaining = Duration::from_millis(1);
            b.advance(Duration::from_millis(1), &mut rng);
            if !seen.contains(&b.activity()) {
                seen.push(b.activity());
            }
        }
        assert_eq!(seen.len(), Activity::Sit.successors().len());
    }

    #[test]
    #[should_panic(expected = "must be positive")]
    fn a_zero_minimum_duration_is_rejected() {
        let _ = DurationRange::new(Duration::ZERO, Duration::from_secs(1));
    }

    #[test]
    #[should_panic(expected = "must not exceed")]
    fn an_inverted_range_is_rejected() {
        let _ = DurationRange::new(Duration::from_secs(2), Duration::from_secs(1));
    }

    proptest! {
        #[test]
        fn any_sequence_of_time_steps_keeps_the_behavior_valid(
            seed in any::<u64>(),
            weights in (0u16..50, 0u16..50, 0u16..50, 0u16..50),
            steps_ms in prop::collection::vec(0u64..400_000, 0..30),
        ) {
            let personality = Personality { walk: weights.0, idle: weights.1, sit: weights.2, sleep: weights.3, play: 0, stretch: 0 };
            let (mut b, mut rng) = behavior(personality, seed);
            for ms in steps_ms {
                b.advance(Duration::from_millis(ms), &mut rng);
                let range = Timings::STANDARD.range(b.activity());
                prop_assert!(b.remaining() > Duration::ZERO && b.remaining() <= range.max());
            }
        }

        #[test]
        fn one_small_step_follows_the_successor_graph(
            seed in any::<u64>(), weights in (0u16..50, 0u16..50, 0u16..50, 0u16..50),
        ) {
            let personality = Personality { walk: weights.0, idle: weights.1, sit: weights.2, sleep: weights.3, play: 0, stretch: 0 };
            let (mut b, mut rng) = behavior(personality, seed);
            for _ in 0..200 {
                let before = b.activity();
                let step = b.remaining();           // exactly one activity ends
                b.advance(step, &mut rng);
                prop_assert!(before.successors().contains(&b.activity()));
            }
        }
    }
}
