//! What the user has done in the selection window: which card is open, what
//! the mouse is over, and which animations are playing.
//!
//! This is pure logic. It never draws and never touches a window, so every
//! behaviour can be tested by feeding it clicks.

use std::time::Duration;

use super::layout::{Layout, Target};
use crate::cats::CatProfile;
use crate::config::REACTION_FRAME;
use crate::sim::{Animation, Playback};

/// What the window should do after a click.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    /// Nothing outside the selection window changes.
    None,
    /// The user picked this cat: start it on the desktop.
    Choose(&'static CatProfile),
    /// Hide the selection window and keep the cat running.
    Hide,
    /// Quit the whole program.
    Quit,
}

#[derive(Debug, Clone)]
struct CardAnimation {
    preview: Animation,
    reaction: Option<Playback>,
}

/// The state of the selection window.
///
/// # Examples
///
/// ```
/// use bineka::cats::catalog;
/// use bineka::ui::layout::Layout;
/// use bineka::ui::state::{Action, PickerState};
///
/// let mut state = PickerState::new(catalog(), &[4, 4, 4], &[4, 4, 4], 520.0, 640.0);
/// assert_eq!(state.expanded(), None);
///
/// // Click the first cat: its card opens.
/// let sprite = Layout::compute(520.0, 640.0, 3, None).cards[0].sprite;
/// assert_eq!(state.on_click(sprite.x + 4.0, sprite.y + 4.0), Action::None);
/// assert_eq!(state.expanded(), Some(0));
///
/// // Click "Choose" inside the open card.
/// let choose = Layout::compute(520.0, 640.0, 3, Some(0)).cards[0].choose.unwrap();
/// let action = state.on_click(choose.x + 4.0, choose.y + 4.0);
/// assert_eq!(action, Action::Choose(&catalog()[0]));
/// ```
#[derive(Debug, Clone)]
pub struct PickerState {
    profiles: &'static [CatProfile],
    react_frames: Vec<usize>,
    width: f32,
    height: f32,
    expanded: Option<usize>,
    hover: Option<Target>,
    cards: Vec<CardAnimation>,
}

impl PickerState {
    /// Creates the state for a window of `width` x `height` pixels showing
    /// `profiles`. `preview_frames` and `react_frames` hold the number of preview
    /// and reaction frames of each cat, in the same order as `profiles`.
    ///
    /// # Panics
    ///
    /// Panics if `preview_frames` or `react_frames` does not have one entry per cat.
    pub fn new(
        profiles: &'static [CatProfile],
        preview_frames: &[usize],
        react_frames: &[usize],
        width: f32,
        height: f32,
    ) -> Self {
        assert_eq!(
            preview_frames.len(),
            profiles.len(),
            "one preview frame count per cat"
        );
        assert_eq!(
            react_frames.len(),
            profiles.len(),
            "one reaction frame count per cat"
        );
        let cards = profiles
            .iter()
            .zip(preview_frames)
            .map(|(profile, &frames)| CardAnimation {
                preview: Animation::new(frames, profile.frame_duration(profile.preview_activity())),
                reaction: None,
            })
            .collect();
        Self {
            profiles,
            react_frames: react_frames.to_vec(),
            width,
            height,
            expanded: None,
            hover: None,
            cards,
        }
    }

    /// The cats shown in the window.
    pub fn profiles(&self) -> &'static [CatProfile] {
        self.profiles
    }

    /// Index of the open card, if any.
    pub fn expanded(&self) -> Option<usize> {
        self.expanded
    }

    /// What the mouse is currently over, if anything.
    pub fn hover(&self) -> Option<Target> {
        self.hover
    }

    /// The current layout (it changes when a card opens or closes).
    pub fn layout(&self) -> Layout {
        Layout::compute(self.width, self.height, self.profiles.len(), self.expanded)
    }

    /// Index of the preview frame to show for a card.
    pub fn preview_frame(&self, card: usize) -> usize {
        self.cards[card].preview.current_frame()
    }

    /// Index of the reaction frame to show for a card, while it is reacting.
    pub fn reaction_frame(&self, card: usize) -> Option<usize> {
        self.cards[card]
            .reaction
            .as_ref()
            .map(Playback::current_frame)
    }

    /// Whether a click at `(x, y)` would do something.
    pub fn is_clickable_at(&self, x: f32, y: f32) -> bool {
        self.layout().hit_test(x, y).is_some()
    }

    /// Tells the state where the mouse is. Returns `true` if the window needs
    /// to be redrawn because the highlighted element changed.
    pub fn on_move(&mut self, x: f32, y: f32) -> bool {
        let hover = self.layout().hit_test(x, y);
        let changed = hover != self.hover;
        self.hover = hover;
        changed
    }

    /// Handles a left click at `(x, y)`.
    ///
    /// Clicking a cat opens its card and makes it react. Clicking elsewhere on
    /// a card's header opens or closes the card.
    pub fn on_click(&mut self, x: f32, y: f32) -> Action {
        match self.layout().hit_test(x, y) {
            Some(Target::Cat(index)) => {
                self.expanded = Some(index);
                self.cards[index].reaction =
                    Some(Playback::new(self.react_frames[index], REACTION_FRAME));
                Action::None
            }
            Some(Target::Card(index)) => {
                self.expanded = if self.expanded == Some(index) {
                    None
                } else {
                    Some(index)
                };
                Action::None
            }
            Some(Target::Choose(index)) => {
                let profiles: &'static [CatProfile] = self.profiles;
                Action::Choose(&profiles[index])
            }
            Some(Target::Hide) => Action::Hide,
            Some(Target::Quit) => Action::Quit,
            None => Action::None,
        }
    }

    /// Moves all animations forward by `dt`. Returns `true` if something
    /// visible changed and the window needs to be redrawn.
    pub fn tick(&mut self, dt: Duration) -> bool {
        let mut changed = false;
        for card in &mut self.cards {
            changed |= card.preview.advance(dt);
            if let Some(reaction) = &mut card.reaction {
                changed |= reaction.advance(dt);
                if reaction.is_finished() {
                    card.reaction = None;
                    changed = true;
                }
            }
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cats::catalog;
    use crate::config::IDLE_FRAME;
    use proptest::prelude::*;

    const W: f32 = 520.0;
    const H: f32 = 640.0;

    fn state() -> PickerState {
        PickerState::new(catalog(), &[4, 4, 4], &[4, 4, 4], W, H)
    }

    fn click_cat(state: &mut PickerState, card: usize) -> Action {
        let s = state.layout().cards[card].sprite;
        state.on_click(s.x + 3.0, s.y + 3.0)
    }

    fn click_header(state: &mut PickerState, card: usize) -> Action {
        let h = state.layout().cards[card].header;
        state.on_click(h.right() - 4.0, h.y + 4.0)
    }

    #[test]
    fn starts_collapsed_and_idle() {
        let s = state();
        assert_eq!(s.expanded(), None);
        assert_eq!(s.hover(), None);
        assert_eq!(s.reaction_frame(0), None);
    }

    #[test]
    fn clicking_a_cat_opens_its_card_and_starts_a_reaction() {
        let mut s = state();
        assert_eq!(click_cat(&mut s, 1), Action::None);
        assert_eq!(s.expanded(), Some(1));
        assert_eq!(s.reaction_frame(1), Some(0));
        assert_eq!(s.reaction_frame(0), None);
    }

    #[test]
    fn clicking_another_cat_moves_the_open_card() {
        let mut s = state();
        click_cat(&mut s, 0);
        click_cat(&mut s, 2);
        assert_eq!(s.expanded(), Some(2));
    }

    #[test]
    fn clicking_a_header_toggles_the_card_without_a_reaction() {
        let mut s = state();
        click_header(&mut s, 0);
        assert_eq!(s.expanded(), Some(0));
        assert_eq!(s.reaction_frame(0), None);
        click_header(&mut s, 0);
        assert_eq!(s.expanded(), None);
    }

    #[test]
    fn clicking_the_cat_again_restarts_the_reaction_and_keeps_the_card_open() {
        let mut s = state();
        click_cat(&mut s, 0);
        s.tick(Duration::from_millis(200));
        let progressed = s.reaction_frame(0).unwrap();
        assert!(progressed > 0);
        click_cat(&mut s, 0);
        assert_eq!(s.expanded(), Some(0));
        assert_eq!(s.reaction_frame(0), Some(0));
    }

    #[test]
    fn choose_returns_the_cat_of_the_open_card() {
        let mut s = state();
        click_cat(&mut s, 2);
        let choose = s.layout().cards[2].choose.unwrap();
        assert_eq!(
            s.on_click(choose.x + 2.0, choose.y + 2.0),
            Action::Choose(&catalog()[2])
        );
    }

    #[test]
    fn footer_buttons_return_their_actions() {
        let mut s = state();
        let layout = s.layout();
        assert_eq!(
            s.on_click(layout.hide.x + 2.0, layout.hide.y + 2.0),
            Action::Hide
        );
        assert_eq!(
            s.on_click(layout.quit.x + 2.0, layout.quit.y + 2.0),
            Action::Quit
        );
        assert_eq!(s.on_click(1.0, 1.0), Action::None);
    }

    #[test]
    fn a_reaction_ends_by_itself_and_asks_for_redraws_until_then() {
        let mut s = state();
        click_cat(&mut s, 0);
        assert!(s.tick(Duration::from_millis(120)));
        for _ in 0..10 {
            s.tick(Duration::from_millis(100));
        }
        assert_eq!(s.reaction_frame(0), None);
        assert_eq!(s.expanded(), Some(0)); // the card stays open
    }

    #[test]
    fn preview_animations_run_on_their_own() {
        let mut s = state();
        s.tick(IDLE_FRAME - Duration::from_millis(1));
        assert_eq!(s.preview_frame(0), 0);
        s.tick(Duration::from_millis(1));
        assert_eq!(s.preview_frame(0), 1);
    }

    #[test]
    fn hover_changes_are_reported_once() {
        let mut s = state();
        let sprite = s.layout().cards[0].sprite;
        assert!(s.on_move(sprite.x + 2.0, sprite.y + 2.0));
        assert!(!s.on_move(sprite.x + 3.0, sprite.y + 3.0));
        assert_eq!(s.hover(), Some(Target::Cat(0)));
        assert!(s.on_move(1.0, 1.0));
        assert_eq!(s.hover(), None);
    }

    #[test]
    fn each_card_wraps_at_its_own_frame_count() {
        let mut s = PickerState::new(catalog(), &[8, 4, 2], &[4, 4, 4], W, H);
        for _ in 0..100 {
            s.tick(Duration::from_millis(80));
            assert!(s.preview_frame(0) < 8);
            assert!(s.preview_frame(1) < 4);
            assert!(s.preview_frame(2) < 2);
        }
    }

    #[test]
    fn each_card_reacts_with_its_own_frame_count() {
        let mut s = PickerState::new(catalog(), &[4, 4, 4], &[6, 2, 4], W, H);
        click_cat(&mut s, 1);
        let mut seen = 0;
        while let Some(frame) = s.reaction_frame(1) {
            seen = seen.max(frame + 1);
            s.tick(REACTION_FRAME);
        }
        assert_eq!(seen, 2);
    }

    #[test]
    #[should_panic(expected = "one preview frame count per cat")]
    fn rejects_a_wrong_number_of_preview_frame_counts() {
        let _ = PickerState::new(catalog(), &[4, 4], &[4, 4, 4], W, H);
    }

    proptest! {
        #[test]
        fn at_most_one_card_is_open_and_it_is_always_a_real_card(
            clicks in prop::collection::vec((0.0f32..520.0, 0.0f32..640.0), 0..60),
        ) {
            let mut s = state();
            for (x, y) in clicks {
                s.on_click(x, y);
                if let Some(open) = s.expanded() {
                    prop_assert!(open < catalog().len());
                    prop_assert!(s.layout().cards[open].info.is_some());
                }
                let open_cards = s.layout().cards.iter().filter(|c| c.info.is_some()).count();
                prop_assert!(open_cards <= 1);
            }
        }

        #[test]
        fn ticking_never_breaks_the_animations(
            steps_ms in prop::collection::vec(0u64..3_000, 0..30),
        ) {
            let mut s = state();
            click_cat(&mut s, 1);
            for ms in steps_ms {
                s.tick(Duration::from_millis(ms));
                for card in 0..catalog().len() {
                    prop_assert!(s.preview_frame(card) < 4);
                    if let Some(frame) = s.reaction_frame(card) {
                        prop_assert!(frame < 4);
                    }
                }
            }
        }
    }
}
