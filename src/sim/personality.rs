use super::activity::Activity;

/// Shares (in percent) below which an activity counts as rare.
const RARELY_BELOW_PERCENT: u32 = 15;
/// Shares (in percent) from which an activity counts as frequent.
const OFTEN_FROM_PERCENT: u32 = 35;

/// How often a cat does something, in words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tendency {
    /// Almost never.
    Rarely,
    /// Now and then.
    Sometimes,
    /// A lot.
    Often,
}

impl Tendency {
    /// A short human readable label.
    pub const fn label(self) -> &'static str {
        match self {
            Tendency::Rarely => "Rarely",
            Tendency::Sometimes => "Sometimes",
            Tendency::Often => "Often",
        }
    }
}

/// What a cat likes to do: one weight per activity.
///
/// When a cat has to decide what to do next, it chooses among the activities
/// allowed by [`Activity::successors`] with a probability proportional to
/// these weights. A cat with a high `sleep` weight naps a lot; a cat with a
/// high `walk` weight is always on the move. Only the proportions matter.
///
/// # Examples
///
/// ```
/// use bineka::sim::{Activity, Personality, Tendency};
///
/// let lazy = Personality { walk: 2, idle: 2, sit: 5, sleep: 8, play: 0, stretch: 0 };
/// assert_eq!(lazy.tendency(Activity::Sleep), Tendency::Often);
/// assert_eq!(lazy.tendency(Activity::Walk), Tendency::Rarely);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Personality {
    /// How much the cat likes to walk.
    pub walk: u16,
    /// How much the cat likes to stand around.
    pub idle: u16,
    /// How much the cat likes to sit.
    pub sit: u16,
    /// How much the cat likes to sleep.
    pub sleep: u16,
    /// How much the cat likes to play.
    pub play: u16,
    /// How much the cat likes to stretch.
    pub stretch: u16,
}

impl Personality {
    /// The weight of one activity.
    pub const fn weight(&self, activity: Activity) -> u16 {
        match activity {
            Activity::Walk => self.walk,
            Activity::Idle => self.idle,
            Activity::Sit => self.sit,
            Activity::Sleep => self.sleep,
            Activity::Play => self.play,
            Activity::Stretch => self.stretch,
        }
    }

    /// How much of its weight budget the cat spends on an activity, as a
    /// word. A personality with only zero weights counts as `Sometimes`.
    pub fn tendency(&self, activity: Activity) -> Tendency {
        let total: u32 = Activity::ALL
            .iter()
            .map(|a| u32::from(self.weight(*a)))
            .sum();
        if total == 0 {
            return Tendency::Sometimes;
        }
        let percent = u32::from(self.weight(activity)) * 100 / total;
        if percent < RARELY_BELOW_PERCENT {
            Tendency::Rarely
        } else if percent < OFTEN_FROM_PERCENT {
            Tendency::Sometimes
        } else {
            Tendency::Often
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn weights_are_looked_up_per_activity() {
        let p = Personality {
            walk: 1,
            idle: 2,
            sit: 3,
            sleep: 4,
            play: 0,
            stretch: 0,
        };
        assert_eq!(p.weight(Activity::Walk), 1);
        assert_eq!(p.weight(Activity::Idle), 2);
        assert_eq!(p.weight(Activity::Sit), 3);
        assert_eq!(p.weight(Activity::Sleep), 4);
    }

    #[test]
    fn a_personality_with_no_weights_is_neutral() {
        let p = Personality {
            walk: 0,
            idle: 0,
            sit: 0,
            sleep: 0,
            play: 0,
            stretch: 0,
        };
        for a in Activity::ALL {
            assert_eq!(p.tendency(a), Tendency::Sometimes);
        }
    }

    #[test]
    fn the_dominant_activity_is_often_and_a_tiny_one_is_rare() {
        let p = Personality {
            walk: 90,
            idle: 1,
            sit: 1,
            sleep: 1,
            play: 0,
            stretch: 0,
        };
        assert_eq!(p.tendency(Activity::Walk), Tendency::Often);
        assert_eq!(p.tendency(Activity::Sleep), Tendency::Rarely);
    }

    proptest! {
        #[test]
        fn a_bigger_weight_never_gives_a_lower_tendency(
            walk in 0u16..1000, idle in 0u16..1000, sit in 0u16..1000,
            sleep_a in 0u16..1000, sleep_b in 0u16..1000,
        ) {
            let (low, high) = if sleep_a <= sleep_b { (sleep_a, sleep_b) } else { (sleep_b, sleep_a) };
            let a = Personality { walk, idle, sit, sleep: low, play: 0, stretch: 0 };
            let b = Personality { walk, idle, sit, sleep: high, play: 0, stretch: 0 };
            prop_assert!(a.tendency(Activity::Sleep) <= b.tendency(Activity::Sleep));
        }
    }
}
