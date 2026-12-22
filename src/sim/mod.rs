//! Pure simulation logic.
//!
//! Nothing in this module knows about windows, pixels or the operating
//! system, which makes it cheap to test (including property-based tests).

mod activity;
mod animation;
mod behavior;
mod carry;
mod cat;
mod geometry;
mod interval;
mod personality;
mod pet;
mod playback;
mod rng;

pub use activity::Activity;
pub use animation::Animation;
pub use behavior::{Behavior, DurationRange, Timings};
pub use carry::Carry;
pub use cat::Cat;
pub use geometry::Rect;
pub use interval::Interval;
pub use personality::{Personality, Tendency};
pub use pet::{Pet, PetUpdate};
pub use playback::Playback;
pub use rng::Rng;
