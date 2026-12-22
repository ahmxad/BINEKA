//! Draws the selection window.
//!
//! Painting only reads the state and writes pixels; it decides nothing.

use super::canvas::Canvas;
use super::layout::Target;
use super::state::PickerState;
use super::text::{TextRenderer, TextStyle};
use super::theme::{
    ACCENT, ACCENT_HOVER, ACCENT_TEXT, BACKGROUND, BUTTON, BUTTON_HOVER, FLOOR, FLOOR_HEIGHT,
    MARGIN, OUTLINE, RADIUS, ROOM_WINDOW, ROOM_WINDOW_FRAME, RUG, RUG_BELOW_CAT, RUG_HOVER,
    RUG_SELECTED, RUG_SIZE, SKIRTING_HEIGHT, SKY, TEXT, TEXT_MUTED, TRIM, WALL,
};
use crate::assets::CatSprites;
use crate::config::SPRITE_SIZE;
use crate::sim::{Activity, Rect};

const TITLE: &str = "Pick your cat";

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

    paint_room(canvas, layout.room, text);
    for (index, spot) in layout.spots.iter().enumerate() {
        paint_cat(canvas, state, index, *spot, &sprites[index], text);
    }
    paint_about(canvas, state, layout.about, text);

    let label = format!("Choose {}", state.profiles()[state.selected()].name);
    let hovered = |target| state.hover() == Some(target);
    paint_button(
        canvas,
        text,
        layout.choose,
        &label,
        hovered(Target::Choose),
        true,
    );
    paint_button(
        canvas,
        text,
        layout.hide,
        "Hide",
        hovered(Target::Hide),
        false,
    );
    paint_button(
        canvas,
        text,
        layout.quit,
        "Quit",
        hovered(Target::Quit),
        false,
    );
}

/// The room without the cats.
fn paint_room(canvas: &mut Canvas<'_>, room: Rect, text: &TextRenderer) {
    canvas.fill_rect(room, WALL);
    let floor_y = room.bottom() - FLOOR_HEIGHT;
    canvas.fill_rect(Rect::new(room.x, floor_y, room.width, FLOOR_HEIGHT), FLOOR);
    canvas.fill_rect(
        Rect::new(
            room.x,
            floor_y - SKIRTING_HEIGHT,
            room.width,
            SKIRTING_HEIGHT,
        ),
        TRIM,
    );

    // A window with four panes
    let (width, height) = ROOM_WINDOW;
    let frame = Rect::new(room.right() - MARGIN - width, MARGIN, width, height);
    canvas.fill_rounded_rect(frame, RADIUS / 2.0, TRIM);
    let pane_width = (width - 3.0 * ROOM_WINDOW_FRAME) / 2.0;
    let pane_height = (height - 3.0 * ROOM_WINDOW_FRAME) / 2.0;
    for (column, row) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        let pane = Rect::new(
            frame.x + ROOM_WINDOW_FRAME + column * (pane_width + ROOM_WINDOW_FRAME),
            frame.y + ROOM_WINDOW_FRAME + row * (pane_height + ROOM_WINDOW_FRAME),
            pane_width,
            pane_height,
        );
        canvas.fill_rect(pane, SKY);
    }

    text.draw(canvas, MARGIN, MARGIN, TITLE, TextStyle::bold(26), TEXT);
}

/// Name, character and habits of the selected cat.
fn paint_about(canvas: &mut Canvas<'_>, state: &PickerState, area: Rect, text: &TextRenderer) {
    let profile = &state.profiles()[state.selected()];
    let name = TextStyle::bold(24);
    let body = TextStyle::regular(16);

    text.draw(canvas, area.x, area.y, profile.name, name, TEXT);
    let tagline_x = area.x + text.measure(profile.name, name) + 12.0;
    text.draw(
        canvas,
        tagline_x,
        area.y + 7.0,
        profile.tagline,
        body,
        TEXT_MUTED,
    );
    let description = profile.description.join(" ");
    text.draw(canvas, area.x, area.y + 38.0, &description, body, TEXT);
    let naps = profile.personality.tendency(Activity::Sleep).label();
    text.draw(
        canvas,
        area.x,
        area.y + 64.0,
        &format!("Naps: {naps}"),
        body,
        TEXT_MUTED,
    );
}

/// One cat on its rug, with its name below.
fn paint_cat(
    canvas: &mut Canvas<'_>,
    state: &PickerState,
    index: usize,
    spot: Rect,
    sprites: &CatSprites,
    text: &TextRenderer,
) {
    let selected = index == state.selected();
    let hovered = state.hover() == Some(Target::Cat(index));
    let size = SPRITE_SIZE as f32;
    let center_x = spot.x + spot.width / 2.0;

    let (rug_width, rug_height) = RUG_SIZE;
    let rug = Rect::new(
        center_x - rug_width / 2.0,
        spot.y + size + RUG_BELOW_CAT - rug_height,
        rug_width,
        rug_height,
    );
    let fill = match (selected, hovered) {
        (true, _) => RUG_SELECTED,
        (false, true) => RUG_HOVER,
        (false, false) => RUG,
    };
    canvas.fill_rounded_rect(rug, rug_height / 2.0, if selected { ACCENT } else { fill });
    canvas.fill_rounded_rect(shrink(rug, OUTLINE), rug_height / 2.0, fill);

    let frame = match state.reaction_frame() {
        Some(frame) if selected => &sprites.carry[frame],
        _ => &sprites.idle[state.preview_frame(index)],
    };
    canvas.blit_over(
        (center_x - size / 2.0) as i32,
        spot.y as i32,
        frame,
        SPRITE_SIZE as usize,
        1,
    );

    let label = Rect::new(
        spot.x,
        rug.bottom(),
        spot.width,
        spot.bottom() - rug.bottom(),
    );
    let style = if selected {
        TextStyle::bold(16)
    } else {
        TextStyle::regular(16)
    };
    text.draw_centered(canvas, label, state.profiles()[index].name, style, TEXT);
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

/// `rect` made smaller by `by` on every side.
fn shrink(rect: Rect, by: f32) -> Rect {
    Rect::new(
        rect.x + by,
        rect.y + by,
        rect.width - 2.0 * by,
        rect.height - 2.0 * by,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::load_sprites;
    use crate::cats::catalog;
    use crate::config::PICKER_SIZE;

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
    fn the_room_the_title_and_the_background_are_drawn() {
        let pixels = render(&fresh());
        assert_eq!(pixels[0], WALL);
        assert_eq!(pixels[W * H - 1], BACKGROUND);
        assert!(pixels[24 * W..50 * W].contains(&TEXT), "no title pixels");
    }

    #[test]
    fn every_pixel_is_opaque_rgb_with_a_zero_high_byte() {
        let pixels = render(&fresh());
        assert!(pixels.iter().all(|p| p >> 24 == 0));
    }

    #[test]
    fn only_the_rug_of_the_selected_cat_is_outlined() {
        let mut state = fresh();
        let spots = state.layout().spots;
        let outlined = |pixels: &[u32], cat: usize| {
            let spot = spots[cat];
            let x = (spot.x + spot.width / 2.0) as usize;
            (spot.y as usize..spot.bottom() as usize).any(|y| pixels[y * W + x] == ACCENT)
        };
        let before = render(&state);
        assert_eq!(
            [0, 1, 2].map(|cat| outlined(&before, cat)),
            [true, false, false]
        );

        state.on_click(spots[1].x + 3.0, spots[1].y + 3.0);
        let after = render(&state);
        assert_eq!(
            [0, 1, 2].map(|cat| outlined(&after, cat)),
            [false, true, false]
        );
    }

    #[test]
    fn the_text_about_every_cat_fits_the_window() {
        let text = TextRenderer::new();
        let width = fresh().layout().about.width;
        for cat in catalog() {
            let heading = text.measure(cat.name, TextStyle::bold(24))
                + 12.0
                + text.measure(cat.tagline, TextStyle::regular(16));
            let description = text.measure(&cat.description.join(" "), TextStyle::regular(16));
            assert!(heading <= width && description <= width, "{}", cat.id);
        }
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
        let cat = state.layout().spots[0];
        state.on_click(cat.x + 3.0, cat.y + 3.0);
        state.tick(std::time::Duration::from_millis(250));
        assert_ne!(preview, render(&state));
    }
}
