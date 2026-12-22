use std::time::Duration;

use super::animation::Animation;
use super::playback::Playback;
use crate::config::{HELD_FRAME, HELD_FRAMES, LANDING_FRAMES, LIFT_FRAMES, REACTION_FRAME};

#[derive(Debug, Clone)]
enum Phase {
    Lift(Playback),
    Held(Animation),
    Landing(Playback),
}

/// The animation of a cat that is picked up, held and put down again.
///
/// Its frames form one strip: the lift plays once, the held frames repeat for
/// as long as the cat is held, and the landing plays once.
///
/// # Examples
///
/// ```
/// use std::time::Duration;
/// use bineka::sim::Carry;
///
/// let mut carry = Carry::new();
/// carry.advance(Duration::from_secs(60));
/// assert!(!carry.is_finished()); // still held
///
/// carry.put_down();
/// carry.advance(Duration::from_secs(60));
/// assert!(carry.is_finished());
/// ```
#[derive(Debug, Clone)]
pub struct Carry {
    phase: Phase,
}

impl Carry {
    /// Number of frames in the strip.
    pub const FRAMES: usize = LIFT_FRAMES + HELD_FRAMES + LANDING_FRAMES;

    /// Starts with the cat being lifted.
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            phase: Phase::Lift(Playback::new(LIFT_FRAMES, REACTION_FRAME)),
        }
    }

    /// Lets go of the cat: it lands.
    pub fn put_down(&mut self) {
        if !matches!(self.phase, Phase::Landing(_)) {
            self.phase = Phase::Landing(Playback::new(LANDING_FRAMES, REACTION_FRAME));
        }
    }

    /// Index of the frame to show, counted from the start of the strip.
    pub fn current_frame(&self) -> usize {
        match &self.phase {
            Phase::Lift(lift) => lift.current_frame(),
            Phase::Held(held) => LIFT_FRAMES + held.current_frame(),
            Phase::Landing(landing) => LIFT_FRAMES + HELD_FRAMES + landing.current_frame(),
        }
    }

    /// Whether the cat has landed.
    pub fn is_finished(&self) -> bool {
        matches!(&self.phase, Phase::Landing(landing) if landing.is_finished())
    }

    /// Moves time forward by `dt`. Returns `true` if the frame changed.
    pub fn advance(&mut self, dt: Duration) -> bool {
        let before = self.current_frame();
        match &mut self.phase {
            Phase::Lift(lift) => {
                lift.advance(dt);
                if lift.is_finished() {
                    self.phase = Phase::Held(Animation::new(HELD_FRAMES, HELD_FRAME));
                }
            }
            Phase::Held(held) => {
                held.advance(dt);
            }
            Phase::Landing(landing) => {
                landing.advance(dt);
            }
        }
        self.current_frame() != before
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn plays_the_lift_then_repeats_the_held_frames() {
        let mut carry = Carry::new();
        assert_eq!(carry.current_frame(), 0);
        carry.advance(REACTION_FRAME * LIFT_FRAMES as u32);

        let mut seen = Vec::new();
        for _ in 0..HELD_FRAMES * 2 {
            seen.push(carry.current_frame());
            carry.advance(HELD_FRAME);
        }
        let held: Vec<usize> = (LIFT_FRAMES..LIFT_FRAMES + HELD_FRAMES).collect();
        assert_eq!(seen, [held.clone(), held].concat());
    }

    #[test]
    fn a_quick_click_skips_straight_to_the_landing() {
        let mut carry = Carry::new();
        carry.put_down();
        assert_eq!(carry.current_frame(), LIFT_FRAMES + HELD_FRAMES);
    }

    #[test]
    fn putting_down_twice_does_not_restart_the_landing() {
        let mut carry = Carry::new();
        carry.put_down();
        carry.advance(REACTION_FRAME);
        let frame = carry.current_frame();
        carry.put_down();
        assert_eq!(carry.current_frame(), frame);
    }

    proptest! {
        #[test]
        fn the_frame_is_valid_and_only_a_landed_cat_is_finished(
            steps_ms in prop::collection::vec(0u64..2_000, 0..30), put_down_at in 0usize..30,
        ) {
            let mut carry = Carry::new();
            for (step, ms) in steps_ms.into_iter().enumerate() {
                if step == put_down_at {
                    carry.put_down();
                }
                carry.advance(Duration::from_millis(ms));
                prop_assert!(carry.current_frame() < Carry::FRAMES);
                prop_assert!(!carry.is_finished() || step >= put_down_at);
            }
        }
    }
}
