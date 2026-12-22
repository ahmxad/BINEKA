//! Geometry of the selection window: where every element is and what a click
//! at a given point hits.
//!
//! The layout is a pure function of the window size and the number of cats, so
//! it can be tested without drawing anything.

use super::theme::{
    BUTTONS_WIDTH, BUTTON_HEIGHT, GAP, MARGIN, ROOM_HEIGHT, SPOT_BOTTOM, SPOT_SIZE,
};
use crate::sim::Rect;

/// Something a click can hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// A cat in the room: selects it and makes it react.
    Cat(usize),
    /// The "Choose" button.
    Choose,
    /// The "Hide" button.
    Hide,
    /// The "Quit" button.
    Quit,
}

/// Where every element of the window is.
///
/// ```
/// use bineka::ui::layout::{Layout, Target};
///
/// let layout = Layout::compute(720.0, 410.0, 3);
/// assert_eq!(layout.spots.len(), 3);
///
/// let spot = layout.spots[1];
/// assert_eq!(layout.hit_test(spot.x + 1.0, spot.y + 1.0), Some(Target::Cat(1)));
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    /// The room at the top.
    pub room: Rect,
    /// The place of each cat in the room: the cat, its rug and its name.
    pub spots: Vec<Rect>,
    /// The text about the selected cat.
    pub about: Rect,
    /// The "Choose" button.
    pub choose: Rect,
    /// The "Hide" button.
    pub hide: Rect,
    /// The "Quit" button.
    pub quit: Rect,
}

impl Layout {
    /// Computes the layout for a window of `width` x `height` pixels.
    pub fn compute(width: f32, height: f32, cat_count: usize) -> Self {
        let room = Rect::new(0.0, 0.0, width, ROOM_HEIGHT);
        let (spot_width, spot_height) = SPOT_SIZE;
        let column = (width - 2.0 * MARGIN) / cat_count as f32;
        let spots = (0..cat_count)
            .map(|index| {
                let x = MARGIN + column * index as f32 + (column - spot_width) / 2.0;
                let y = room.bottom() - SPOT_BOTTOM - spot_height;
                Rect::new(x.round(), y, spot_width, spot_height)
            })
            .collect();

        let buttons_x = width - MARGIN - BUTTONS_WIDTH;
        let lower_y = height - MARGIN - BUTTON_HEIGHT;
        let choose_y = lower_y - GAP - BUTTON_HEIGHT;
        let half = (BUTTONS_WIDTH - GAP) / 2.0;
        let about = Rect::new(
            MARGIN,
            choose_y,
            buttons_x - 2.0 * MARGIN,
            height - MARGIN - choose_y,
        );

        Self {
            room,
            spots,
            about,
            choose: Rect::new(buttons_x, choose_y, BUTTONS_WIDTH, BUTTON_HEIGHT),
            hide: Rect::new(buttons_x, lower_y, half, BUTTON_HEIGHT),
            quit: Rect::new(buttons_x + half + GAP, lower_y, half, BUTTON_HEIGHT),
        }
    }

    /// Returns what a click at `(x, y)` hits, if anything.
    pub fn hit_test(&self, x: f32, y: f32) -> Option<Target> {
        if let Some(index) = self.spots.iter().position(|spot| spot.contains(x, y)) {
            return Some(Target::Cat(index));
        }
        [
            (self.choose, Target::Choose),
            (self.hide, Target::Hide),
            (self.quit, Target::Quit),
        ]
        .into_iter()
        .find_map(|(rect, target)| rect.contains(x, y).then_some(target))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::PICKER_SIZE;
    use proptest::prelude::*;

    fn default_layout() -> Layout {
        Layout::compute(PICKER_SIZE.0 as f32, PICKER_SIZE.1 as f32, 3)
    }

    fn overlap(a: Rect, b: Rect) -> bool {
        a.x < b.right() && b.x < a.right() && a.y < b.bottom() && b.y < a.bottom()
    }

    #[test]
    fn clicks_hit_the_expected_targets() {
        let layout = default_layout();
        for (rect, target) in [
            (layout.spots[0], Target::Cat(0)),
            (layout.spots[2], Target::Cat(2)),
            (layout.choose, Target::Choose),
            (layout.hide, Target::Hide),
            (layout.quit, Target::Quit),
        ] {
            assert_eq!(layout.hit_test(rect.x + 1.0, rect.y + 1.0), Some(target));
        }
        assert_eq!(layout.hit_test(1.0, 1.0), None);
        assert_eq!(
            layout.hit_test(layout.about.x + 1.0, layout.about.y + 1.0),
            None
        );
    }

    proptest! {
        #[test]
        fn nothing_overlaps_or_leaves_a_window_at_least_as_big_as_the_default(
            extra_w in 0.0f32..800.0, extra_h in 0.0f32..800.0, cats in 1usize..5,
        ) {
            let w = PICKER_SIZE.0 as f32 + extra_w;
            let h = PICKER_SIZE.1 as f32 + extra_h;
            let layout = Layout::compute(w, h, cats);

            let elements = [layout.room, layout.about, layout.choose, layout.hide, layout.quit];
            for group in [&elements[..], &layout.spots] {
                for (i, a) in group.iter().enumerate() {
                    prop_assert!(a.x >= 0.0 && a.right() <= w && a.bottom() <= h);
                    for b in &group[i + 1..] {
                        prop_assert!(!overlap(*a, *b), "{a:?} {b:?}");
                    }
                }
            }
            prop_assert!(layout.spots.iter().all(|spot| spot.bottom() <= layout.room.bottom()));
        }

        #[test]
        fn clicks_outside_the_window_content_hit_nothing(
            x in -500.0f32..-0.1, y in -500.0f32..1500.0,
        ) {
            prop_assert_eq!(default_layout().hit_test(x, y), None);
        }
    }
}
