//! The built-in cats and their personalities.
//!
//! Every cat is plain data: the engine is the same for all of them, only the
//! numbers and the artwork differ. Adding a cat means adding one entry to
//! [`CATALOG`] and its sprite sheets.

use std::time::Duration;

use crate::config::{IDLE_FRAME, PLAY_FRAME, SIT_FRAME, SLEEP_FRAME, STRETCH_FRAME};
use crate::sim::{Activity, Personality};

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
    /// What the cat likes to do: how often it sits, sleeps or plays.
    pub personality: Personality,
}

/// How long one frame of the animation for `activity` stays on screen.
///
/// ```
/// use bineka::cats::frame_duration;
/// use bineka::sim::Activity;
///
/// assert!(frame_duration(Activity::Sleep) > frame_duration(Activity::Play));
/// ```
pub const fn frame_duration(activity: Activity) -> Duration {
    match activity {
        Activity::Idle => IDLE_FRAME,
        Activity::Sit => SIT_FRAME,
        Activity::Sleep => SLEEP_FRAME,
        Activity::Play => PLAY_FRAME,
        Activity::Stretch => STRETCH_FRAME,
    }
}

/// All built-in cats, in the order they appear in the selection window.
pub static CATALOG: [CatProfile; 3] = [
    CatProfile {
        id: "mango",
        name: "Mango",
        tagline: "Loves to be carried",
        description: &["Pick it up and put it down", "wherever you like."],
        personality: Personality {
            idle: 8,
            sit: 3,
            sleep: 1,
            play: 0,
            stretch: 0,
        },
    },
    CatProfile {
        id: "shadow",
        name: "Shadow",
        tagline: "Calm and lazy",
        description: &["Takes life slowly and hates", "being startled."],
        personality: Personality {
            idle: 2,
            sit: 5,
            sleep: 8,
            play: 1,
            stretch: 1,
        },
    },
    CatProfile {
        id: "snow",
        name: "Snow",
        tagline: "Gentle and affectionate",
        description: &["A quiet companion who", "loves attention."],
        personality: Personality {
            idle: 5,
            sit: 4,
            sleep: 4,
            play: 3,
            stretch: 1,
        },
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
    fn the_personalities_match_the_descriptions() {
        use crate::sim::Tendency;

        let mango = find("mango").unwrap().personality;
        let shadow = find("shadow").unwrap().personality;
        let snow = find("snow").unwrap().personality;

        assert_eq!(mango.tendency(Activity::Sleep), Tendency::Rarely);
        assert_eq!(shadow.tendency(Activity::Sleep), Tendency::Often);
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
        for activity in Activity::ALL {
            assert!(!frame_duration(activity).is_zero());
        }
    }

    #[test]
    fn find_returns_the_matching_cat() {
        for cat in &CATALOG {
            assert_eq!(find(cat.id), Some(cat));
        }
        assert_eq!(find(""), None);
    }
}
