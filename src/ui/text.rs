//! Text rendering with the embedded Liberation Sans font (SIL OFL 1.1).
//!
//! Glyph outlines are read from the font file on demand, so only the glyphs
//! that are actually drawn cost any memory.

use ab_glyph::{point, Font, FontRef, PxScale, PxScaleFont, ScaleFont};

use super::canvas::Canvas;
use crate::sim::Rect;

static REGULAR_FONT: &[u8] = include_bytes!("../../assets/fonts/LiberationSans-Regular.ttf");
static BOLD_FONT: &[u8] = include_bytes!("../../assets/fonts/LiberationSans-Bold.ttf");

/// Which face of the font to use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Weight {
    /// Normal text.
    Regular,
    /// Headings and buttons.
    Bold,
}

/// Size and weight of a piece of text.
///
/// ```
/// use bineka::ui::text::{TextStyle, Weight};
///
/// let heading = TextStyle::bold(28);
/// assert_eq!(heading.weight, Weight::Bold);
/// assert_eq!(heading.size, 28);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextStyle {
    /// Font size in pixels.
    pub size: u16,
    /// Which face of the font to use.
    pub weight: Weight,
}

impl TextStyle {
    /// Normal text of the given size.
    pub const fn regular(size: u16) -> Self {
        Self {
            size,
            weight: Weight::Regular,
        }
    }

    /// Bold text of the given size.
    pub const fn bold(size: u16) -> Self {
        Self {
            size,
            weight: Weight::Bold,
        }
    }
}

/// Measures and draws text.
///
/// # Examples
///
/// ```
/// use bineka::ui::canvas::Canvas;
/// use bineka::ui::text::{TextRenderer, TextStyle};
///
/// let text = TextRenderer::new();
/// let mut pixels = vec![0x00FF_FFFFu32; 200 * 40];
/// let mut canvas = Canvas::new(&mut pixels, 200, 40);
///
/// let style = TextStyle::regular(20);
/// assert!(text.measure("Hello", style) > 20.0);
///
/// text.draw(&mut canvas, 4.0, 4.0, "Hello", style, 0x0000_0000);
/// // Some pixels are no longer white.
/// assert!((0..200).any(|x| canvas.pixel(x, 15) != 0x00FF_FFFF));
/// ```
#[derive(Debug, Clone)]
pub struct TextRenderer {
    regular: FontRef<'static>,
    bold: FontRef<'static>,
}

impl Default for TextRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl TextRenderer {
    /// Reads the embedded fonts.
    ///
    /// # Panics
    ///
    /// Panics if an embedded font is invalid, which is a build-time mistake.
    pub fn new() -> Self {
        Self {
            regular: FontRef::try_from_slice(REGULAR_FONT).expect("embedded font is valid"),
            bold: FontRef::try_from_slice(BOLD_FONT).expect("embedded font is valid"),
        }
    }

    /// Width in pixels of `text` at the given size.
    pub fn measure(&self, text: &str, style: TextStyle) -> f32 {
        let font = self.scaled(style);
        text.chars()
            .map(|ch| font.h_advance(font.glyph_id(ch)))
            .sum()
    }

    /// Height in pixels of one line of text at the given size.
    pub fn line_height(&self, style: TextStyle) -> f32 {
        let font = self.scaled(style);
        font.ascent() - font.descent()
    }

    /// Draws `text` with its top-left corner at `(x, y)`.
    pub fn draw(
        &self,
        canvas: &mut Canvas<'_>,
        x: f32,
        y: f32,
        text: &str,
        style: TextStyle,
        color: u32,
    ) {
        let font = self.scaled(style);
        let baseline = (y + font.ascent()).round();
        let mut pen_x = x.round();

        for ch in text.chars() {
            let id = font.glyph_id(ch);
            let glyph = id.with_scale_and_position(font.scale(), point(pen_x, baseline));
            pen_x += font.h_advance(id);

            if let Some(outline) = self.font(style.weight).outline_glyph(glyph) {
                let bounds = outline.px_bounds();
                let (left, top) = (bounds.min.x.floor() as i32, bounds.min.y.floor() as i32);
                outline.draw(|gx, gy, coverage| {
                    let alpha = (coverage * 255.0).round() as u8;
                    if alpha > 0 {
                        canvas.blend_pixel(left + gx as i32, top + gy as i32, color, alpha);
                    }
                });
            }
        }
    }

    /// Draws `text` centered inside `area`, both horizontally and vertically.
    pub fn draw_centered(
        &self,
        canvas: &mut Canvas<'_>,
        area: Rect,
        text: &str,
        style: TextStyle,
        color: u32,
    ) {
        let width = self.measure(text, style);
        let height = self.line_height(style);
        let x = area.x + (area.width - width) / 2.0;
        let y = area.y + (area.height - height) / 2.0;
        self.draw(canvas, x, y, text, style, color);
    }

    fn scaled(&self, style: TextStyle) -> PxScaleFont<&FontRef<'static>> {
        self.font(style.weight)
            .as_scaled(PxScale::from(f32::from(style.size)))
    }

    fn font(&self, weight: Weight) -> &FontRef<'static> {
        match weight {
            Weight::Regular => &self.regular,
            Weight::Bold => &self.bold,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn longer_text_is_wider() {
        let t = TextRenderer::new();
        let short = t.measure("Cat", TextStyle::regular(20));
        let long = t.measure("Cat and dog", TextStyle::regular(20));
        assert!(long > short && short > 0.0);
    }

    #[test]
    fn bigger_text_is_wider_and_taller() {
        let t = TextRenderer::new();
        assert!(
            t.measure("Mango", TextStyle::regular(30)) > t.measure("Mango", TextStyle::regular(15))
        );
        assert!(t.line_height(TextStyle::regular(30)) > t.line_height(TextStyle::regular(15)));
    }

    #[test]
    fn bold_text_is_not_narrower_than_regular() {
        let t = TextRenderer::new();
        assert!(
            t.measure("Select your pet cat", TextStyle::bold(24))
                >= t.measure("Select your pet cat", TextStyle::regular(24))
        );
    }

    #[test]
    fn drawing_changes_pixels_only_near_the_text() {
        let t = TextRenderer::new();
        let mut buf = vec![0x00FF_FFFFu32; 120 * 40];
        let mut c = Canvas::new(&mut buf, 120, 40);
        t.draw(&mut c, 10.0, 8.0, "Hi", TextStyle::bold(20), 0);
        assert_eq!(c.pixel(110, 35), 0x00FF_FFFF); // far corner untouched
        let changed = (0..120)
            .flat_map(|x| (0..40).map(move |y| (x, y)))
            .filter(|&(x, y)| c.pixel(x, y) != 0x00FF_FFFF)
            .count();
        assert!(changed > 20);
    }

    #[test]
    fn drawing_the_empty_string_and_offscreen_text_is_harmless() {
        let t = TextRenderer::new();
        let mut buf = vec![0x00FF_FFFFu32; 20 * 20];
        let mut c = Canvas::new(&mut buf, 20, 20);
        t.draw(&mut c, 0.0, 0.0, "", TextStyle::regular(20), 0);
        t.draw(
            &mut c,
            -500.0,
            -500.0,
            "offscreen",
            TextStyle::regular(20),
            0,
        );
        t.draw(&mut c, 500.0, 500.0, "offscreen", TextStyle::regular(20), 0);
    }

    #[test]
    fn centered_text_stays_inside_the_area() {
        let t = TextRenderer::new();
        let mut buf = vec![0x00FF_FFFFu32; 200 * 60];
        let mut c = Canvas::new(&mut buf, 200, 60);
        let area = Rect::new(50.0, 10.0, 100.0, 40.0);
        t.draw_centered(&mut c, area, "OK", TextStyle::bold(20), 0);
        for x in (0..200).filter(|x| *x < 50 || *x >= 150) {
            for y in 0..60 {
                assert_eq!(
                    c.pixel(x, y),
                    0x00FF_FFFF,
                    "pixel ({x},{y}) outside the area changed"
                );
            }
        }
    }

    proptest! {
        #[test]
        fn measuring_is_additive_over_concatenation(
            a in "[a-zA-Z ]{0,12}", b in "[a-zA-Z ]{0,12}", size in 8u16..40,
        ) {
            let t = TextRenderer::new();
            let style = TextStyle::regular(size);
            let whole = t.measure(&format!("{a}{b}"), style);
            let parts = t.measure(&a, style) + t.measure(&b, style);
            prop_assert!((whole - parts).abs() < 0.01);
        }
    }
}
