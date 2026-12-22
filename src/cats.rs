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
    /// Lets the user carry it around while the mouse button is held.
    PickUp,
    /// Puffs up its fur, annoyed.
    Puff,
}

impl Reaction {
    /// A short human readable description, shown in the selection window.
    pub const fn description(self) -> &'static str {
        match self {
            Reaction::PickUp => "Can be carried",
            Reaction::Puff => "Puffs up, annoyed",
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
    /// Walking speed in pixels per second, zero if the cat never walks.
    pub speed: f32,
    /// How long one frame of the walk animation is shown. Fast cats animate
    /// faster. Zero if the cat never walks.
    pub walk_frame: Duration,
    /// What the cat likes to do: how often it walks, sits or sleeps.
    pub personality: Personality,
    /// How the cat reacts to a click.
    pub reaction: Reaction,
}

impl CatProfile {
    /// Whether this cat ever walks.
    pub fn walks(&self) -> bool {
        self.personality.walk > 0
    }

    /// The activity shown in the selection window.
    pub fn preview_activity(&self) -> Activity {
        if self.walks() {
            Activity::Walk
        } else {
            Activity::Idle
        }
    }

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
    /// let shadow = cats::find("shadow").unwrap();
    /// assert!(shadow.frame_duration(Activity::Sleep) > shadow.frame_duration(Activity::Play));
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
        tagline: "Loves to be carried",
        description: &["Pick it up and put it down", "wherever you like."],
        speed: 0.0,
        walk_frame: Duration::ZERO,
        personality: Personality {
            walk: 0,
            idle: 8,
            sit: 3,
            sleep: 1,
            play: 0,
            stretch: 0,
        },
        reaction: Reaction::PickUp,
    },
    CatProfile {
        id: "shadow",
        name: "Shadow",
        tagline: "Calm and lazy",
        description: &["Takes life slowly and hates", "being startled."],
        speed: 0.0,
        walk_frame: Duration::ZERO,
        personality: Personality {
            walk: 0,
            idle: 2,
            sit: 5,
            sleep: 8,
            play: 1,
            stretch: 1,
        },
        reaction: Reaction::PickUp,
    },
    CatProfile {
        id: "snow",
        name: "Snow",
        tagline: "Gentle and affectionate",
        description: &["A quiet companion who", "loves attention."],
        speed: 0.0,
        walk_frame: Duration::ZERO,
        personality: Personality {
            walk: 0,
            idle: 5,
            sit: 4,
            sleep: 4,
            play: 3,
            stretch: 1,
        },
        reaction: Reaction::PickUp,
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
    fn exactly_the_walking_cats_have_a_speed_and_a_walk_frame_time() {
        for cat in &CATALOG {
            assert_eq!(cat.speed > 0.0, cat.walks(), "{}", cat.id);
            assert_eq!(!cat.walk_frame.is_zero(), cat.walks(), "{}", cat.id);
        }
    }

    #[test]
    fn no_walk_frame_is_shorter_than_the_walk_tick() {
        for cat in CATALOG.iter().filter(|cat| cat.walks()) {
            assert!(cat.walk_frame >= crate::config::WALK_TICK, "{}", cat.id);
        }
    }

    #[test]
    fn every_cat_can_be_carried_and_none_walks() {
        for cat in &CATALOG {
            assert_eq!(cat.reaction, Reaction::PickUp, "{}", cat.id);
            assert!(!cat.walks(), "{}", cat.id);
        }
    }

    #[test]
    fn the_personalities_match_the_descriptions() {
        use crate::sim::Tendency;

        let mango = find("mango").unwrap().personality;
        let shadow = find("shadow").unwrap().personality;
        let snow = find("snow").unwrap().personality;

        assert_eq!(mango.tendency(Activity::Sleep), Tendency::Rarely);
        assert_eq!(shadow.tendency(Activity::Sleep), Tendency::Often);
        assert_eq!(shadow.tendency(Activity::Walk), Tendency::Rarely);
        assert_eq!(snow.tendency(Activity::Walk), Tendency::Rarely);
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
                if activity != Activity::Walk || cat.walks() {
                    assert!(!cat.frame_duration(activity).is_zero());
                }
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
