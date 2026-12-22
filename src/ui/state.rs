//! What the user has done in the selection window: which cat is selected, what
//! the mouse is over, and which animations are playing.
//!
//! This is pure logic. It never draws and never touches a window, so every
//! behaviour can be tested by feeding it clicks.

use std::time::Duration;

use super::layout::{Layout, Target};
use crate::cats::{frame_duration, CatProfile};
use crate::config::CARRY_FRAME;
use crate::sim::{Activity, Animation, Playback};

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

/// The state of the selection window. One cat is always selected.
///
/// # Examples
///
/// ```
/// use bineka::cats::catalog;
/// use bineka::ui::state::{Action, PickerState};
///
/// let mut state = PickerState::new(catalog(), &[4, 4, 4], &[4, 4, 4], 720.0, 410.0);
/// assert_eq!(state.selected(), 0);
///
/// // Click the second cat, then "Choose".
/// let layout = state.layout();
/// let spot = layout.spots[1];
/// assert_eq!(state.on_click(spot.x + 4.0, spot.y + 4.0), Action::None);
/// assert_eq!(state.selected(), 1);
///
/// let action = state.on_click(layout.choose.x + 4.0, layout.choose.y + 4.0);
/// assert_eq!(action, Action::Choose(&catalog()[1]));
/// ```
#[derive(Debug, Clone)]
pub struct PickerState {
    profiles: &'static [CatProfile],
    react_frames: Vec<usize>,
    width: f32,
    height: f32,
    selected: usize,
    hover: Option<Target>,
    previews: Vec<Animation>,
    /// Of the selected cat.
    reaction: Option<Playback>,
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
        Self {
            profiles,
            react_frames: react_frames.to_vec(),
            width,
            height,
            selected: 0,
            hover: None,
            previews: preview_frames
                .iter()
                .map(|&frames| Animation::new(frames, frame_duration(Activity::Idle)))
                .collect(),
            reaction: None,
        }
    }

    /// The cats shown in the window.
    pub fn profiles(&self) -> &'static [CatProfile] {
        self.profiles
    }

    /// Index of the selected cat.
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// What the mouse is currently over, if anything.
    pub fn hover(&self) -> Option<Target> {
        self.hover
    }

    /// The layout of the window.
    pub fn layout(&self) -> Layout {
        Layout::compute(self.width, self.height, self.profiles.len())
    }

    /// Index of the preview frame of a cat.
    pub fn preview_frame(&self, cat: usize) -> usize {
        self.previews[cat].current_frame()
    }

    /// Index of the reaction frame of the selected cat, while it is reacting.
    pub fn reaction_frame(&self) -> Option<usize> {
        self.reaction.as_ref().map(Playback::current_frame)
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
    /// Clicking a cat selects it and makes it react.
    pub fn on_click(&mut self, x: f32, y: f32) -> Action {
        match self.layout().hit_test(x, y) {
            Some(Target::Cat(index)) => {
                self.selected = index;
                self.reaction = Some(Playback::new(self.react_frames[index], CARRY_FRAME));
                Action::None
            }
            Some(Target::Choose) => {
                let profiles: &'static [CatProfile] = self.profiles;
                Action::Choose(&profiles[self.selected])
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
        for preview in &mut self.previews {
            changed |= preview.advance(dt);
        }
        if let Some(reaction) = &mut self.reaction {
            changed |= reaction.advance(dt);
            if reaction.is_finished() {
                self.reaction = None;
                changed = true;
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

    const W: f32 = 720.0;
    const H: f32 = 410.0;

    fn state() -> PickerState {
        PickerState::new(catalog(), &[4, 4, 4], &[4, 4, 4], W, H)
    }

    fn click_cat(state: &mut PickerState, cat: usize) -> Action {
        let spot = state.layout().spots[cat];
        state.on_click(spot.x + 3.0, spot.y + 3.0)
    }

    #[test]
    fn starts_with_the_first_cat_and_idle() {
        let s = state();
        assert_eq!(s.selected(), 0);
        assert_eq!(s.hover(), None);
        assert_eq!(s.reaction_frame(), None);
    }

    #[test]
    fn clicking_a_cat_selects_it_and_starts_a_reaction() {
        let mut s = state();
        assert_eq!(click_cat(&mut s, 1), Action::None);
        assert_eq!(s.selected(), 1);
        assert_eq!(s.reaction_frame(), Some(0));
    }

    #[test]
    fn clicking_the_selected_cat_restarts_the_reaction_and_keeps_the_selection() {
        let mut s = state();
        click_cat(&mut s, 2);
        s.tick(Duration::from_millis(200));
        assert!(s.reaction_frame().unwrap() > 0);
        assert_eq!(click_cat(&mut s, 2), Action::None);
        assert_eq!(s.selected(), 2);
        assert_eq!(s.reaction_frame(), Some(0));
    }

    #[test]
    fn choose_returns_the_selected_cat() {
        let mut s = state();
        let choose = s.layout().choose;
        for cat in [0, 2] {
            click_cat(&mut s, cat);
            assert_eq!(
                s.on_click(choose.x + 2.0, choose.y + 2.0),
                Action::Choose(&catalog()[cat])
            );
        }
    }

    #[test]
    fn secondary_buttons_return_their_actions() {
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
        assert_eq!(s.reaction_frame(), None);
    }

    #[test]
    fn the_previews_run_on_their_own() {
        let mut s = state();
        s.tick(IDLE_FRAME - Duration::from_millis(1));
        assert_eq!(s.preview_frame(0), 0);
        s.tick(Duration::from_millis(1));
        assert_eq!(s.preview_frame(0), 1);
    }

    #[test]
    fn hover_changes_are_reported_once() {
        let mut s = state();
        let spot = s.layout().spots[0];
        assert!(s.on_move(spot.x + 2.0, spot.y + 2.0));
        assert!(!s.on_move(spot.x + 3.0, spot.y + 3.0));
        assert_eq!(s.hover(), Some(Target::Cat(0)));
        assert!(s.on_move(1.0, 1.0));
        assert_eq!(s.hover(), None);
    }

    #[test]
    fn each_cat_reacts_with_its_own_frame_count() {
        let mut s = PickerState::new(catalog(), &[4, 4, 4], &[6, 2, 4], W, H);
        click_cat(&mut s, 1);
        let mut seen = 0;
        while let Some(frame) = s.reaction_frame() {
            seen = seen.max(frame + 1);
            s.tick(CARRY_FRAME);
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
        fn frames_always_belong_to_their_cat(
            steps in prop::collection::vec(
                (0.0f32..W, 0.0f32..H, 0u64..3_000), 0..60),
        ) {
            let (preview, react) = ([8, 4, 2], [6, 2, 4]);
            let mut s = PickerState::new(catalog(), &preview, &react, W, H);
            for (x, y, ms) in steps {
                s.on_click(x, y);
                s.tick(Duration::from_millis(ms));
                prop_assert!(s.selected() < catalog().len());
                for (cat, &frames) in preview.iter().enumerate() {
                    prop_assert!(s.preview_frame(cat) < frames);
                }
                if let Some(frame) = s.reaction_frame() {
                    prop_assert!(frame < react[s.selected()]);
                }
            }
        }
    }
}
