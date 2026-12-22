//! The built-in cats and their personalities.
//!
//! Every cat is plain data: the engine is the same for all of them, only the
//! numbers and the artwork differ. Adding a cat means adding one entry to
//! [`CATALOG`] and its two sprite sheets.

use std::time::Duration;

use crate::config::{IDLE_FRAME, PLAY_FRAME, SIT_FRAME, SLEEP_FRAME, STRETCH_FRAME};
use crate::sim::{Activity, Personality};

/// Walking speed (pixels per second) below which a cat counts as slow.
const SLOW_BELOW: f32 = 45.0;
/// Walking speed (pixels per second) from which a cat counts as fast.
const FAST_FROM: f32 = 90.0;

/// How a cat reacts when it is clicked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reaction {
    /// Jumps up and down with excitement.
    Hop,
    /// Puffs up its fur, annoyed.
    Puff,
    /// Purrs, with hearts floating up.
    Purr,
}

impl Reaction {
    /// A short human readable description, shown in the selection window.
    pub const fn description(self) -> &'static str {
        match self {
            Reaction::Hop => "Hops with joy",
            Reaction::Puff => "Puffs up, annoyed",
            Reaction::Purr => "Purrs with hearts",
        }
    }
}

/// A coarse speed category derived from a walking speed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SpeedClass {
    /// Strolls slowly.
    Slow,
    /// Walks at a normal pace.
    Medium,
    /// Runs around.
    Fast,
}

impl SpeedClass {
    /// Classifies a walking speed in pixels per second.
    ///
    /// ```
    /// use bineka::cats::SpeedClass;
    ///
    /// assert_eq!(SpeedClass::from_speed(20.0), SpeedClass::Slow);
    /// assert_eq!(SpeedClass::from_speed(60.0), SpeedClass::Medium);
    /// assert_eq!(SpeedClass::from_speed(120.0), SpeedClass::Fast);
    /// ```
    pub fn from_speed(pixels_per_second: f32) -> Self {
        if pixels_per_second < SLOW_BELOW {
            SpeedClass::Slow
        } else if pixels_per_second < FAST_FROM {
            SpeedClass::Medium
        } else {
            SpeedClass::Fast
        }
    }

    /// A short human readable label.
    pub const fn label(self) -> &'static str {
        match self {
            SpeedClass::Slow => "Slow",
            SpeedClass::Medium => "Medium",
            SpeedClass::Fast => "Fast",
        }
    }
}

/// Everything that makes one cat different from another.
#[derive(Debug, PartialEq)]
pub struct CatProfile {
    /// Stable identifier, also used to find the sprite sheets.
    pub id: &'static str,
    /// Display name.
    pub name: &'static str,
    /// One line summary of the cat's character.
    pub tagline: &'static str,
    /// Longer description, pre-split into short lines for the selection window.
    pub description: &'static [&'static str],
    /// Walking speed in pixels per second.
    pub speed: f32,
    /// How long one frame of the walk animation is shown. Fast cats animate
    /// faster.
    pub walk_frame: Duration,
    /// What the cat likes to do: how often it walks, sits or sleeps.
    pub personality: Personality,
    /// How the cat reacts to a click.
    pub reaction: Reaction,
}

impl CatProfile {
    /// The speed category of this cat.
    pub fn speed_class(&self) -> SpeedClass {
        SpeedClass::from_speed(self.speed)
    }

    /// How long one frame of the animation for `activity` stays on screen.
    ///
    /// ```
    /// use bineka::cats;
    /// use bineka::sim::Activity;
    ///
    /// let mango = cats::find("mango").unwrap();
    /// assert_eq!(mango.frame_duration(Activity::Walk), mango.walk_frame);
    /// assert!(mango.frame_duration(Activity::Sleep) > mango.frame_duration(Activity::Walk));
    /// ```
    pub fn frame_duration(&self, activity: Activity) -> Duration {
        match activity {
            Activity::Walk => self.walk_frame,
            Activity::Idle => IDLE_FRAME,
            Activity::Sit => SIT_FRAME,
            Activity::Sleep => SLEEP_FRAME,
            Activity::Play => PLAY_FRAME,
            Activity::Stretch => STRETCH_FRAME,
        }
    }
}

/// All built-in cats, in the order they appear in the selection window.
pub static CATALOG: [CatProfile; 3] = [
    CatProfile {
        id: "mango",
        name: "Mango",
        tagline: "Fast and playful",
        description: &["Never sits still and always", "has somewhere to be."],
        speed: 110.0,
        walk_frame: Duration::from_millis(64),
        personality: Personality {
            walk: 10,
            idle: 3,
            sit: 2,
            sleep: 1,
            play: 0,
            stretch: 0,
        },
        reaction: Reaction::Hop,
    },
    CatProfile {
        id: "shadow",
        name: "Shadow",
        tagline: "Calm and lazy",
        description: &["Takes life slowly and hates", "being startled."],
        speed: 30.0,
        walk_frame: Duration::from_millis(240),
        personality: Personality {
            walk: 2,
            idle: 2,
            sit: 5,
            sleep: 8,
            play: 0,
            stretch: 0,
        },
        reaction: Reaction::Puff,
    },
    CatProfile {
        id: "snow",
        name: "Snow",
        tagline: "Gentle and affectionate",
        description: &["A quiet companion who", "loves attention."],
        speed: 65.0,
        walk_frame: Duration::from_millis(160),
        personality: Personality {
            walk: 5,
            idle: 3,
            sit: 4,
            sleep: 3,
            play: 0,
            stretch: 0,
        },
        reaction: Reaction::Purr,
    },
];

/// Returns all built-in cats.
///
/// ```
/// let cats = bineka::cats::catalog();
/// assert_eq!(cats.len(), 3);
/// assert_eq!(cats[0].name, "Mango");
/// ```
pub fn catalog() -> &'static [CatProfile] {
    &CATALOG
}

/// Looks a cat up by its identifier.
///
/// ```
/// use bineka::cats;
///
/// assert!(cats::find("snow").is_some());
/// assert!(cats::find("unknown").is_none());
/// ```
pub fn find(id: &str) -> Option<&'static CatProfile> {
    CATALOG.iter().find(|cat| cat.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn ids_are_unique_and_names_are_filled_in() {
        for (i, cat) in CATALOG.iter().enumerate() {
            assert!(!cat.id.is_empty() && !cat.name.is_empty() && !cat.tagline.is_empty());
            assert!(!cat.description.is_empty());
            for other in &CATALOG[i + 1..] {
                assert_ne!(cat.id, other.id);
            }
        }
    }

    #[test]
    fn speeds_and_frame_times_are_positive() {
        for cat in &CATALOG {
            assert!(cat.speed > 0.0);
            assert!(!cat.walk_frame.is_zero());
        }
    }

    #[test]
    fn no_walk_frame_is_shorter_than_the_walk_tick() {
        for cat in &CATALOG {
            assert!(cat.walk_frame >= crate::config::WALK_TICK, "{}", cat.id);
        }
    }

    #[test]
    fn the_cats_really_differ_in_speed_and_reaction() {
        let mango = find("mango").unwrap();
        let shadow = find("shadow").unwrap();
        let snow = find("snow").unwrap();

        assert_eq!(mango.speed_class(), SpeedClass::Fast);
        assert_eq!(shadow.speed_class(), SpeedClass::Slow);
        assert_eq!(snow.speed_class(), SpeedClass::Medium);

        assert_ne!(mango.reaction, shadow.reaction);
        assert_ne!(shadow.reaction, snow.reaction);
        assert_ne!(mango.reaction, snow.reaction);

        // Faster cats animate their legs faster.
        assert!(mango.walk_frame < snow.walk_frame && snow.walk_frame < shadow.walk_frame);
    }

    #[test]
    fn the_personalities_match_the_descriptions() {
        use crate::sim::Tendency;

        let mango = find("mango").unwrap().personality;
        let shadow = find("shadow").unwrap().personality;
        let snow = find("snow").unwrap().personality;

        assert_eq!(mango.tendency(Activity::Walk), Tendency::Often);
        assert_eq!(mango.tendency(Activity::Sleep), Tendency::Rarely);
        assert_eq!(shadow.tendency(Activity::Sleep), Tendency::Often);
        assert_eq!(shadow.tendency(Activity::Walk), Tendency::Rarely);
        assert_eq!(snow.tendency(Activity::Walk), Tendency::Sometimes);
        assert_eq!(snow.tendency(Activity::Sleep), Tendency::Sometimes);
    }

    #[test]
    fn every_cat_likes_at_least_one_activity() {
        for cat in &CATALOG {
            assert!(Activity::ALL.iter().any(|a| cat.personality.weight(*a) > 0));
        }
    }

    #[test]
    fn every_activity_has_a_positive_frame_duration() {
        for cat in &CATALOG {
            for activity in Activity::ALL {
                assert!(!cat.frame_duration(activity).is_zero());
            }
        }
    }

    #[test]
    fn find_returns_the_matching_cat() {
        for cat in &CATALOG {
            assert_eq!(find(cat.id), Some(cat));
        }
        assert_eq!(find(""), None);
    }

    proptest! {
        #[test]
        fn a_faster_speed_never_gives_a_slower_class(a in 0.0f32..500.0, b in 0.0f32..500.0) {
            let (slow, fast) = if a <= b { (a, b) } else { (b, a) };
            prop_assert!(SpeedClass::from_speed(slow) <= SpeedClass::from_speed(fast));
        }
    }
}
