//! The selection window behind one small API.
//!
//! A [`Picker`] owns everything the window needs (state, decoded sprites,
//! fonts). Create it when the window is shown and drop it when the window is
//! hidden: that gives the memory back.

use std::time::Duration;

use super::canvas::Canvas;
use super::paint::paint;
use super::state::{Action, PickerState};
use super::text::TextRenderer;
use crate::assets::{load_sprites, CatSprites};
use crate::cats::catalog;

/// The cat selection window, without the actual window.
///
/// # Examples
///
/// ```
/// use bineka::ui::{Action, Picker};
///
/// let mut picker = Picker::new(520, 640);
///
/// // Paint into any pixel buffer of the right size.
/// let mut pixels = vec![0u32; 520 * 640];
/// picker.paint(&mut pixels);
///
/// // A click on the empty top-left corner does nothing.
/// assert_eq!(picker.on_click(2.0, 2.0), Action::None);
/// ```
#[derive(Debug)]
pub struct Picker {
    state: PickerState,
    sprites: Vec<CatSprites>,
    text: TextRenderer,
    width: usize,
    height: usize,
}

impl Picker {
    /// Loads everything needed for a window of `width` x `height` pixels.
    pub fn new(width: u32, height: u32) -> Self {
        let sprites: Vec<CatSprites> = catalog()
            .iter()
            .map(|cat| load_sprites(cat.id).expect("every catalog cat has sprites"))
            .collect();
        let preview_frames: Vec<usize> = catalog()
            .iter()
            .zip(&sprites)
            .map(|(cat, sprites)| sprites.frames(cat.preview_activity()).len())
            .collect();
        let react_frames: Vec<usize> = sprites.iter().map(|cat| cat.react.len()).collect();
        Self {
            state: PickerState::new(
                catalog(),
                &preview_frames,
                &react_frames,
                width as f32,
                height as f32,
            ),
            sprites,
            text: TextRenderer::new(),
            width: width as usize,
            height: height as usize,
        }
    }

    /// The current state, for inspection.
    pub fn state(&self) -> &PickerState {
        &self.state
    }

    /// The mouse moved. Returns `true` if the window needs a redraw.
    pub fn on_cursor_moved(&mut self, x: f32, y: f32) -> bool {
        self.state.on_move(x, y)
    }

    /// Whether a click at this position would do something (used to show a
    /// pointer cursor).
    pub fn is_clickable_at(&self, x: f32, y: f32) -> bool {
        self.state.is_clickable_at(x, y)
    }

    /// The left mouse button was pressed at `(x, y)`.
    pub fn on_click(&mut self, x: f32, y: f32) -> Action {
        self.state.on_click(x, y)
    }

    /// Time passed. Returns `true` if the window needs a redraw.
    pub fn tick(&mut self, dt: Duration) -> bool {
        self.state.tick(dt)
    }

    /// Draws the window into `pixels` (`0x00RRGGBB`, `width * height` of them).
    ///
    /// # Panics
    ///
    /// Panics if the buffer has the wrong size.
    pub fn paint(&mut self, pixels: &mut [u32]) {
        let mut canvas = Canvas::new(pixels, self.width, self.height);
        paint(&mut canvas, &self.state, &self.sprites, &self.text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_picker_paints_and_reports_no_pending_redraw_for_zero_time() {
        let mut picker = Picker::new(520, 640);
        let mut pixels = vec![0u32; 520 * 640];
        picker.paint(&mut pixels);
        assert!(pixels.iter().any(|&p| p != 0));
        assert!(!picker.tick(Duration::ZERO));
    }

    #[test]
    fn every_card_plays_its_own_cats_preview() {
        let mut picker = Picker::new(520, 640);
        let mut pixels = vec![0u32; 520 * 640];
        for _ in 0..200 {
            picker.tick(Duration::from_millis(80));
            picker.paint(&mut pixels);
        }
        for (index, sprites) in picker.sprites.iter().enumerate() {
            let preview = sprites.frames(catalog()[index].preview_activity());
            assert!(picker.state().preview_frame(index) < preview.len());
        }
    }

    #[test]
    #[should_panic(expected = "does not match")]
    fn painting_into_a_wrong_sized_buffer_is_rejected() {
        let mut picker = Picker::new(520, 640);
        picker.paint(&mut [0u32; 10]);
    }
}
