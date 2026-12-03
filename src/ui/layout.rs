//! Geometry of the selection window: where every element is and what a click
//! at a given point hits.
//!
//! The layout is a pure function of the window size and which card is
//! expanded, so it can be tested without drawing anything.

use super::theme::{
    BUTTON_HEIGHT, CARD_GAP, CARD_HEIGHT, CHOOSE_WIDTH, FOOTER_BUTTON_WIDTH, FOOTER_HEIGHT,
    HEADER_HEIGHT, INFO_HEIGHT, MARGIN, PADDING,
};
use crate::config::SPRITE_SIZE;
use crate::sim::Rect;

/// Something a click can hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// The cat sprite of a card: expands the card and makes the cat react.
    Cat(usize),
    /// The rest of a card's header: expands or collapses the card.
    Card(usize),
    /// The "Choose" button inside an expanded card.
    Choose(usize),
    /// The "Hide" button in the footer.
    Hide,
    /// The "Quit" button in the footer.
    Quit,
}

/// Where the parts of one card are.
#[derive(Debug, Clone, PartialEq)]
pub struct CardLayout {
    /// The whole card, including the info area when expanded.
    pub outer: Rect,
    /// The always visible top part of the card.
    pub header: Rect,
    /// Where the cat sprite is drawn.
    pub sprite: Rect,
    /// The info area, only for the expanded card.
    pub info: Option<Rect>,
    /// The "Choose" button, only for the expanded card.
    pub choose: Option<Rect>,
}

/// Where everything in the window is.
///
/// # Examples
///
/// ```
/// use bineka::ui::layout::{Layout, Target};
///
/// // A 520x640 window with three cards, the second one expanded.
/// let layout = Layout::compute(520.0, 640.0, 3, Some(1));
///
/// let sprite = layout.cards[0].sprite;
/// assert_eq!(layout.hit_test(sprite.x + 5.0, sprite.y + 5.0), Some(Target::Cat(0)));
/// assert!(layout.cards[1].info.is_some());
/// assert!(layout.cards[0].info.is_none());
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    /// The title area at the top.
    pub title: Rect,
    /// One entry per card, top to bottom.
    pub cards: Vec<CardLayout>,
    /// The "Hide" button.
    pub hide: Rect,
    /// The "Quit" button.
    pub quit: Rect,
}

impl Layout {
    /// Computes the layout for a window of `width` x `height` pixels showing
    /// `card_count` cards, with the card at index `expanded` (if any) opened.
    pub fn compute(width: f32, height: f32, card_count: usize, expanded: Option<usize>) -> Self {
        let content_width = width - 2.0 * MARGIN;
        let sprite_size = SPRITE_SIZE as f32;

        let mut cards = Vec::with_capacity(card_count);
        let mut y = HEADER_HEIGHT;
        for index in 0..card_count {
            let open = expanded == Some(index);
            let total_height = if open {
                CARD_HEIGHT + INFO_HEIGHT
            } else {
                CARD_HEIGHT
            };

            let info = open.then(|| Rect::new(MARGIN, y + CARD_HEIGHT, content_width, INFO_HEIGHT));
            let choose = info.map(|info| {
                Rect::new(
                    info.right() - PADDING - CHOOSE_WIDTH,
                    info.bottom() - PADDING - BUTTON_HEIGHT,
                    CHOOSE_WIDTH,
                    BUTTON_HEIGHT,
                )
            });
            cards.push(CardLayout {
                outer: Rect::new(MARGIN, y, content_width, total_height),
                header: Rect::new(MARGIN, y, content_width, CARD_HEIGHT),
                sprite: Rect::new(
                    MARGIN + PADDING,
                    y + (CARD_HEIGHT - sprite_size) / 2.0,
                    sprite_size,
                    sprite_size,
                ),
                info,
                choose,
            });
            y += total_height + CARD_GAP;
        }

        let footer_y = height - FOOTER_HEIGHT + (FOOTER_HEIGHT - BUTTON_HEIGHT) / 2.0;
        let quit = Rect::new(
            width - MARGIN - FOOTER_BUTTON_WIDTH,
            footer_y,
            FOOTER_BUTTON_WIDTH,
            BUTTON_HEIGHT,
        );
        let hide = Rect::new(
            quit.x - 12.0 - FOOTER_BUTTON_WIDTH,
            footer_y,
            FOOTER_BUTTON_WIDTH,
            BUTTON_HEIGHT,
        );

        Self {
            title: Rect::new(MARGIN, 0.0, content_width, HEADER_HEIGHT),
            cards,
            hide,
            quit,
        }
    }

    /// Returns what a click at `(x, y)` hits, if anything.
    pub fn hit_test(&self, x: f32, y: f32) -> Option<Target> {
        for (index, card) in self.cards.iter().enumerate() {
            if card.choose.is_some_and(|rect| rect.contains(x, y)) {
                return Some(Target::Choose(index));
            }
            if card.sprite.contains(x, y) {
                return Some(Target::Cat(index));
            }
            if card.header.contains(x, y) {
                return Some(Target::Card(index));
            }
        }
        if self.hide.contains(x, y) {
            return Some(Target::Hide);
        }
        if self.quit.contains(x, y) {
            return Some(Target::Quit);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::PICKER_SIZE;
    use proptest::prelude::*;

    fn default_layout(expanded: Option<usize>) -> Layout {
        Layout::compute(PICKER_SIZE.0 as f32, PICKER_SIZE.1 as f32, 3, expanded)
    }

    fn overlap(a: Rect, b: Rect) -> bool {
        a.x < b.right() && b.x < a.right() && a.y < b.bottom() && b.y < a.bottom()
    }

    #[test]
    fn collapsed_cards_have_no_info_or_choose_button() {
        let layout = default_layout(None);
        assert!(layout
            .cards
            .iter()
            .all(|c| c.info.is_none() && c.choose.is_none()));
    }

    #[test]
    fn only_the_expanded_card_has_info_and_pushes_the_cards_below_down() {
        let closed = default_layout(None);
        let open = default_layout(Some(0));
        assert!(open.cards[0].info.is_some() && open.cards[1].info.is_none());
        assert!(open.cards[0].outer.height > closed.cards[0].outer.height);
        assert!(open.cards[1].outer.y > closed.cards[1].outer.y);
        assert_eq!(open.cards[0].outer.y, closed.cards[0].outer.y);
    }

    #[test]
    fn the_default_window_fits_everything_even_with_a_card_expanded() {
        for expanded in [None, Some(0), Some(1), Some(2)] {
            let layout = default_layout(expanded);
            let last = layout.cards.last().unwrap().outer;
            assert!(last.bottom() <= layout.hide.y, "cards run into the footer");
            assert!(layout.quit.right() <= PICKER_SIZE.0 as f32);
        }
    }

    #[test]
    fn clicks_hit_the_expected_targets() {
        let layout = default_layout(Some(1));
        let sprite = layout.cards[0].sprite;
        let header = layout.cards[0].header;
        let choose = layout.cards[1].choose.unwrap();
        let info = layout.cards[1].info.unwrap();

        assert_eq!(
            layout.hit_test(sprite.x + 1.0, sprite.y + 1.0),
            Some(Target::Cat(0))
        );
        assert_eq!(
            layout.hit_test(header.right() - 5.0, header.y + 5.0),
            Some(Target::Card(0))
        );
        assert_eq!(
            layout.hit_test(choose.x + 5.0, choose.y + 5.0),
            Some(Target::Choose(1))
        );
        assert_eq!(layout.hit_test(info.x + 2.0, info.y + 2.0), None); // info text area
        assert_eq!(
            layout.hit_test(layout.hide.x + 1.0, layout.hide.y + 1.0),
            Some(Target::Hide)
        );
        assert_eq!(
            layout.hit_test(layout.quit.x + 1.0, layout.quit.y + 1.0),
            Some(Target::Quit)
        );
        assert_eq!(layout.hit_test(1.0, 1.0), None);
    }

    proptest! {
        #[test]
        fn nothing_overlaps_in_any_window_at_least_as_big_as_the_default(
            extra_w in 0.0f32..800.0, extra_h in 0.0f32..800.0,
            expanded in prop::option::of(0usize..3),
        ) {
            let w = PICKER_SIZE.0 as f32 + extra_w;
            let h = PICKER_SIZE.1 as f32 + extra_h;
            let layout = Layout::compute(w, h, 3, expanded);

            for (i, a) in layout.cards.iter().enumerate() {
                prop_assert!(a.outer.x >= 0.0 && a.outer.right() <= w);
                prop_assert!(!overlap(a.outer, layout.hide) && !overlap(a.outer, layout.quit));
                for b in &layout.cards[i + 1..] {
                    prop_assert!(!overlap(a.outer, b.outer));
                }
            }
            prop_assert!(!overlap(layout.hide, layout.quit));
        }

        #[test]
        fn a_click_inside_a_cards_sprite_always_hits_that_cat(
            expanded in prop::option::of(0usize..3), card in 0usize..3,
            fx in 0.0f32..1.0, fy in 0.0f32..1.0,
        ) {
            let layout = default_layout(expanded);
            let s = layout.cards[card].sprite;
            let hit = layout.hit_test(s.x + fx * (s.width - 0.01), s.y + fy * (s.height - 0.01));
            prop_assert_eq!(hit, Some(Target::Cat(card)));
        }

        #[test]
        fn clicks_outside_the_window_content_hit_nothing(
            expanded in prop::option::of(0usize..3), x in -500.0f32..-0.1, y in -500.0f32..1500.0,
        ) {
            prop_assert_eq!(default_layout(expanded).hit_test(x, y), None);
        }
    }
}
