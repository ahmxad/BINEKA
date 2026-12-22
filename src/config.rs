//! Tunable constants. Magic numbers live here, nowhere else.

use std::time::Duration;

/// Side length of the (square) cat window and of every sprite frame, in pixels.
pub const SPRITE_SIZE: u32 = 64;

/// Walking speed in pixels per second.
pub const WALK_SPEED: f32 = 60.0;

/// Distance in pixels between the cat's feet and the bottom of the screen.
///
/// Leaves room for a taskbar or panel.
pub const FLOOR_MARGIN: f32 = 48.0;

/// Interval between simulation ticks (about 12 frames per second).
///
/// A low tick rate keeps CPU usage close to zero.
pub const TICK: Duration = Duration::from_millis(80);

/// Interval between simulation ticks while the cat is walking, reacting or
/// carried, or the picker is open (about 60 frames per second).
///
/// Moving the window more often makes the walk look smooth. The slower
/// `TICK` is used for everything else.
pub const WALK_TICK: Duration = Duration::from_millis(16);

/// How long one frame of the walk animation stays on screen.
pub const WALK_FRAME: Duration = Duration::from_millis(160);

/// How long one frame of the idle animation stays on screen.
pub const IDLE_FRAME: Duration = Duration::from_millis(300);

/// How long one frame of the sitting animation stays on screen.
pub const SIT_FRAME: Duration = Duration::from_millis(350);

/// How long one frame of the sleeping animation stays on screen (slow, like
/// breathing).
pub const SLEEP_FRAME: Duration = Duration::from_millis(600);

/// Screen size `(width, height)` assumed when no monitor can be detected.
pub const FALLBACK_SCREEN: (f32, f32) = (1280.0, 720.0);

/// Size `(width, height)` in pixels of the cat selection window.
pub const PICKER_SIZE: (u32, u32) = (520, 640);

/// How long one frame of a click reaction animation stays on screen.
pub const REACTION_FRAME: Duration = Duration::from_millis(110);

/// Number of frames that show a cat being picked up.
pub const LIFT_FRAMES: usize = 2;

/// Number of frames that repeat while a cat is held.
pub const HELD_FRAMES: usize = 3;

/// Number of frames that show a cat being put down.
pub const LANDING_FRAMES: usize = 4;

/// How long one frame stays on screen while a cat is held.
pub const HELD_FRAME: Duration = Duration::from_millis(300);

/// How long one frame of the playing animation stays on screen.
pub const PLAY_FRAME: Duration = Duration::from_millis(200);

/// Number of frames that show a stretch.
pub const STRETCH_FRAMES: usize = 6;

/// How long one frame of the stretching animation stays on screen.
pub const STRETCH_FRAME: Duration = Duration::from_millis(300);

/// How long a stretch takes from beginning to end.
pub const STRETCH_TIME: Duration = STRETCH_FRAME.saturating_mul(STRETCH_FRAMES as u32);
