//! Pure simulation logic.
//!
//! Nothing in this module knows about windows, pixels or the operating
//! system, which makes it cheap to test (including property-based tests).

mod animation;
mod cat;
mod geometry;
mod playback;

pub use animation::Animation;
pub use cat::Cat;
pub use geometry::Rect;
pub use playback::Playback;
