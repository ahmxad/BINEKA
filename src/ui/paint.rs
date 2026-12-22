//! Draws the selection window.
//!
//! Painting only reads the state and writes pixels; it decides nothing.

use super::canvas::Canvas;
use super::layout::{CardLayout, Target};
use super::state::PickerState;
use super::text::{TextRenderer, TextStyle};
use super::theme::{
    ACCENT, ACCENT_HOVER, ACCENT_TEXT, BACKGROUND, BUTTON, BUTTON_HOVER, CARD, CARD_BORDER,
    CARD_HOVER, PADDING, RADIUS, TEXT, TEXT_MUTED,
};
use crate::assets::CatSprites;
use crate::cats::CatProfile;
use crate::config::SPRITE_SIZE;
use crate::sim::{Activity, Rect};

const TITLE: &str = "Select your pet cat";
const SUBTITLE: &str = "Click a cat to meet it";

/// Everything needed to draw one card.
struct CardView<'a> {
    profile: &'a CatProfile,
    layout: &'a CardLayout,
    sprites: &'a CatSprites,
    index: usize,
    expanded: bool,
    hovered: bool,
}

/// Draws the whole window for the given state.
///
/// `sprites` must contain one entry per cat in `state.profiles()`, in the same
/// order.
///
/// # Panics
///
/// Panics if `sprites` has fewer entries than there are cats.
pub fn paint(
    canvas: &mut Canvas<'_>,
    state: &PickerState,
    sprites: &[CatSprites],
    text: &TextRenderer,
) {
    assert!(sprites.len() >= state.profiles().len(), "missing sprites");
    let layout = state.layout();
    canvas.fill(BACKGROUND);

    // Title
    let title = layout.title;
    text.draw_centered(
        canvas,
        Rect::new(title.x, 20.0, title.width, 34.0),
        TITLE,
        TextStyle::bold(28),
        TEXT,
    );
    text.draw_centered(
        canvas,
        Rect::new(title.x, 56.0, title.width, 20.0),
        SUBTITLE,
        TextStyle::regular(15),
        TEXT_MUTED,
    );

    // Cards
    for (index, (profile, card)) in state.profiles().iter().zip(&layout.cards).enumerate() {
        let view = CardView {
            profile,
            layout: card,
            sprites: &sprites[index],
            index,
            expanded: state.expanded() == Some(index),
            hovered: matches!(state.hover(), Some(Target::Cat(i) | Target::Card(i)) if i == index),
        };
        paint_card(canvas, state, &view, text);
    }

    // Footer
    let hide_hovered = state.hover() == Some(Target::Hide);
    let quit_hovered = state.hover() == Some(Target::Quit);
    paint_button(canvas, text, layout.hide, "Hide", hide_hovered, false);
    paint_button(canvas, text, layout.quit, "Quit", quit_hovered, false);
}

fn paint_card(
    canvas: &mut Canvas<'_>,
    state: &PickerState,
    view: &CardView<'_>,
    text: &TextRenderer,
) {
    let card = view.layout;
    let profile = view.profile;

    // Border and body
    let border = if view.expanded { ACCENT } else { CARD_BORDER };
    let border_width = if view.expanded { 2.0 } else { 1.0 };
    canvas.fill_rounded_rect(card.outer, RADIUS, border);
    let inner = Rect::new(
        card.outer.x + border_width,
        card.outer.y + border_width,
        card.outer.width - 2.0 * border_width,
        card.outer.height - 2.0 * border_width,
    );
    let body = if view.hovered { CARD_HOVER } else { CARD };
    canvas.fill_rounded_rect(inner, RADIUS - border_width, body);

    // The cat: its reaction while reacting, otherwise its preview.
    let frame = match state.reaction_frame(view.index) {
        Some(frame) => &view.sprites.react[frame],
        None => &view.sprites.frames(profile.preview_activity())[state.preview_frame(view.index)],
    };
    canvas.blit_over(
        card.sprite.x as i32,
        card.sprite.y as i32,
        frame,
        SPRITE_SIZE as usize,
        1,
    );

    // Name and one line summary
    let text_x = card.sprite.right() + 20.0;
    let name_y = card.header.y + 24.0;
    let tagline_y = card.header.y + 54.0;
    text.draw(
        canvas,
        text_x,
        name_y,
        profile.name,
        TextStyle::bold(22),
        TEXT,
    );
    text.draw(
        canvas,
        text_x,
        tagline_y,
        profile.tagline,
        TextStyle::regular(15),
        TEXT_MUTED,
    );

    // Details
    if let (Some(info), Some(choose)) = (card.info, card.choose) {
        let divider = Rect::new(info.x + PADDING, info.y, info.width - 2.0 * PADDING, 1.0);
        canvas.fill_rect(divider, CARD_BORDER);

        let x = info.x + PADDING + 4.0;
        let naps = profile.personality.tendency(Activity::Sleep).label();
        let (heading, habits) = if profile.walks() {
            let walks = profile.personality.tendency(Activity::Walk).label();
            (
                format!("Speed: {}", profile.speed_class().label()),
                format!("Walks: {walks}   Naps: {naps}"),
            )
        } else {
            ("Stays put".to_string(), format!("Naps: {naps}"))
        };
        text.draw(
            canvas,
            x,
            info.y + 14.0,
            &heading,
            TextStyle::bold(16),
            TEXT,
        );
        for (i, line) in profile.description.iter().enumerate() {
            let y = info.y + 38.0 + 20.0 * i as f32;
            text.draw(canvas, x, y, line, TextStyle::regular(15), TEXT);
        }
        text.draw(
            canvas,
            x,
            info.y + 84.0,
            &habits,
            TextStyle::regular(15),
            TEXT,
        );
        let reaction = format!("When clicked: {}", profile.reaction.description());
        text.draw(
            canvas,
            x,
            info.y + 106.0,
            &reaction,
            TextStyle::regular(15),
            TEXT_MUTED,
        );

        let label = format!("Choose {}", profile.name);
        let hovered = state.hover() == Some(Target::Choose(view.index));
        paint_button(canvas, text, choose, &label, hovered, true);
    }
}

fn paint_button(
    canvas: &mut Canvas<'_>,
    text: &TextRenderer,
    rect: Rect,
    label: &str,
    hovered: bool,
    primary: bool,
) {
    let (fill, color) = match (primary, hovered) {
        (true, true) => (ACCENT_HOVER, ACCENT_TEXT),
        (true, false) => (ACCENT, ACCENT_TEXT),
        (false, true) => (BUTTON_HOVER, TEXT),
        (false, false) => (BUTTON, TEXT),
    };
    canvas.fill_rounded_rect(rect, RADIUS, fill);
    text.draw_centered(canvas, rect, label, TextStyle::bold(16), color);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::load_sprites;
    use crate::cats::catalog;
    use crate::config::PICKER_SIZE;
    use crate::ui::layout::Layout;

    const W: usize = PICKER_SIZE.0 as usize;
    const H: usize = PICKER_SIZE.1 as usize;

    fn render(state: &PickerState) -> Vec<u32> {
        let sprites: Vec<_> = catalog()
            .iter()
            .map(|c| load_sprites(c.id).unwrap())
            .collect();
        let text = TextRenderer::new();
        let mut pixels = vec![0u32; W * H];
        paint(&mut Canvas::new(&mut pixels, W, H), state, &sprites, &text);
        pixels
    }

    fn fresh() -> PickerState {
        PickerState::new(catalog(), &[4, 4, 4], &[4, 4, 4], W as f32, H as f32)
    }

    #[test]
    fn the_window_background_and_title_are_drawn() {
        let pixels = render(&fresh());
        assert_eq!(pixels[0], BACKGROUND);
        let title_rows = 20 * W..60 * W;
        assert!(
            pixels[title_rows].iter().any(|&p| p != BACKGROUND),
            "no title pixels"
        );
    }

    #[test]
    fn every_pixel_is_opaque_rgb_with_a_zero_high_byte() {
        let pixels = render(&fresh());
        assert!(pixels.iter().all(|p| p >> 24 == 0));
    }

    #[test]
    fn expanding_a_card_draws_the_accent_choose_button() {
        let mut state = fresh();
        let before = render(&state);
        let s = state.layout().cards[0].sprite;
        state.on_click(s.x + 3.0, s.y + 3.0);
        let after = render(&state);
        assert_ne!(before, after);

        let choose = Layout::compute(W as f32, H as f32, 3, Some(0)).cards[0]
            .choose
            .unwrap();
        let (x, y) = (choose.x as usize + 6, choose.y as usize + 6);
        assert_eq!(after[y * W + x], ACCENT);
        assert_ne!(before[y * W + x], ACCENT);
    }

    #[test]
    fn rendering_is_deterministic() {
        let state = fresh();
        assert_eq!(render(&state), render(&state));
    }

    #[test]
    fn the_reaction_frames_look_different_from_the_preview() {
        let mut state = fresh();
        let preview = render(&state);
        let s = state.layout().cards[0].sprite;
        state.on_click(s.x + 3.0, s.y + 3.0);
        state.tick(std::time::Duration::from_millis(250));
        let reacting = render(&state);
        assert_ne!(preview, reacting);
    }
}
