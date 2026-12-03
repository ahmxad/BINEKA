//! Software drawing primitives on an opaque pixel buffer.
//!
//! Pixels are `0x00RRGGBB`. The canvas is meant for the selection window,
//! which is fully opaque; transparent sprites are blended on top of it.

use crate::sim::Rect;

const RGB_MASK: u32 = 0x00FF_FFFF;

/// A mutable view of a pixel buffer with drawing operations.
///
/// All operations clip against the canvas edges, so drawing partly (or
/// completely) outside is safe.
///
/// # Examples
///
/// ```
/// use bineka::sim::Rect;
/// use bineka::ui::canvas::Canvas;
///
/// let mut pixels = vec![0u32; 8 * 8];
/// let mut canvas = Canvas::new(&mut pixels, 8, 8);
///
/// canvas.fill(0x00FF_FFFF);
/// canvas.fill_rect(Rect::new(2.0, 2.0, 4.0, 4.0), 0x00FF_0000);
///
/// assert_eq!(canvas.pixel(0, 0), 0x00FF_FFFF);
/// assert_eq!(canvas.pixel(3, 3), 0x00FF_0000);
/// ```
#[derive(Debug)]
pub struct Canvas<'a> {
    pixels: &'a mut [u32],
    width: usize,
    height: usize,
}

impl<'a> Canvas<'a> {
    /// Wraps a pixel buffer of exactly `width * height` pixels.
    ///
    /// # Panics
    ///
    /// Panics if the buffer length does not match the size.
    pub fn new(pixels: &'a mut [u32], width: usize, height: usize) -> Self {
        assert_eq!(
            pixels.len(),
            width * height,
            "pixel buffer does not match the canvas size"
        );
        Self {
            pixels,
            width,
            height,
        }
    }

    /// Canvas width in pixels.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Canvas height in pixels.
    pub fn height(&self) -> usize {
        self.height
    }

    /// Returns the pixel at `(x, y)`.
    ///
    /// # Panics
    ///
    /// Panics if the position is outside the canvas.
    pub fn pixel(&self, x: usize, y: usize) -> u32 {
        assert!(x < self.width && y < self.height, "pixel out of bounds");
        self.pixels[y * self.width + x]
    }

    /// Fills the whole canvas with one color.
    pub fn fill(&mut self, color: u32) {
        self.pixels.fill(color & RGB_MASK);
    }

    /// Fills a rectangle with sharp edges (coordinates are rounded to whole
    /// pixels).
    pub fn fill_rect(&mut self, rect: Rect, color: u32) {
        let x0 = self.clamp_x(rect.x.round());
        let x1 = self.clamp_x(rect.right().round()).max(x0);
        let y0 = self.clamp_y(rect.y.round());
        let y1 = self.clamp_y(rect.bottom().round()).max(y0);

        for y in y0..y1 {
            let row = y * self.width;
            self.pixels[row + x0..row + x1].fill(color & RGB_MASK);
        }
    }

    /// Fills a rectangle with anti-aliased rounded corners.
    pub fn fill_rounded_rect(&mut self, rect: Rect, radius: f32, color: u32) {
        let radius = radius.min(rect.width / 2.0).min(rect.height / 2.0).max(0.0);
        let x0 = self.clamp_x((rect.x - 1.0).floor());
        let x1 = self.clamp_x((rect.right() + 1.0).ceil());
        let y0 = self.clamp_y((rect.y - 1.0).floor());
        let y1 = self.clamp_y((rect.bottom() + 1.0).ceil());

        let center_x = rect.x + rect.width / 2.0;
        let center_y = rect.y + rect.height / 2.0;
        let half_x = rect.width / 2.0 - radius;
        let half_y = rect.height / 2.0 - radius;

        for y in y0..y1 {
            for x in x0..x1 {
                // Signed distance from the pixel center to the rounded shape.
                let dx = (x as f32 + 0.5 - center_x).abs() - half_x;
                let dy = (y as f32 + 0.5 - center_y).abs() - half_y;
                let outside = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt();
                let inside = dx.max(dy).min(0.0);
                let distance = outside + inside - radius;

                let coverage = (0.5 - distance).clamp(0.0, 1.0);
                if coverage > 0.0 {
                    let index = y * self.width + x;
                    self.pixels[index] =
                        blend(self.pixels[index], color, (coverage * 255.0).round() as u8);
                }
            }
        }
    }

    /// Blends `color` into one pixel. `coverage` is 0 (nothing) to 255 (fully
    /// replaced). Positions outside the canvas are ignored.
    pub fn blend_pixel(&mut self, x: i32, y: i32, color: u32, coverage: u8) {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            return;
        }
        let index = y as usize * self.width + x as usize;
        self.pixels[index] = blend(self.pixels[index], color, coverage);
    }

    /// Draws a premultiplied `0xAARRGGBB` sprite with its top-left corner at
    /// `(x, y)`, enlarged by an integer `scale` (nearest neighbor).
    ///
    /// # Panics
    ///
    /// Panics if `sprite` is not `sprite_size * sprite_size` pixels or `scale`
    /// is zero.
    pub fn blit_over(&mut self, x: i32, y: i32, sprite: &[u32], sprite_size: usize, scale: usize) {
        assert_eq!(
            sprite.len(),
            sprite_size * sprite_size,
            "sprite has the wrong size"
        );
        assert!(scale > 0, "scale must be at least 1");

        for sy in 0..sprite_size {
            for sx in 0..sprite_size {
                let source = sprite[sy * sprite_size + sx];
                if source >> 24 == 0 {
                    continue;
                }
                for dy in 0..scale {
                    for dx in 0..scale {
                        let px = x + (sx * scale + dx) as i32;
                        let py = y + (sy * scale + dy) as i32;
                        if px < 0
                            || py < 0
                            || px as usize >= self.width
                            || py as usize >= self.height
                        {
                            continue;
                        }
                        let index = py as usize * self.width + px as usize;
                        self.pixels[index] = over(self.pixels[index], source);
                    }
                }
            }
        }
    }

    fn clamp_x(&self, value: f32) -> usize {
        value.clamp(0.0, self.width as f32) as usize
    }

    fn clamp_y(&self, value: f32) -> usize {
        value.clamp(0.0, self.height as f32) as usize
    }
}

/// Mixes `src` into `dst`: `coverage` 0 keeps `dst`, 255 gives `src`.
fn blend(dst: u32, src: u32, coverage: u8) -> u32 {
    let mix = |shift: u32| -> u32 {
        let d = ((dst >> shift) & 0xFF) as i32;
        let s = ((src >> shift) & 0xFF) as i32;
        (d + (s - d) * i32::from(coverage) / 255) as u32
    };
    mix(16) << 16 | mix(8) << 8 | mix(0)
}

/// Draws a premultiplied `0xAARRGGBB` pixel over an opaque `0x00RRGGBB` one.
fn over(dst: u32, src: u32) -> u32 {
    let inverse = 255 - (src >> 24);
    let mix = |shift: u32| -> u32 {
        let d = (dst >> shift) & 0xFF;
        let s = (src >> shift) & 0xFF;
        (s + (d * inverse + 127) / 255).min(255)
    };
    mix(16) << 16 | mix(8) << 8 | mix(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    const WHITE: u32 = 0x00FF_FFFF;
    const RED: u32 = 0x00FF_0000;

    fn canvas_of(pixels: &mut Vec<u32>, w: usize, h: usize) -> Canvas<'_> {
        *pixels = vec![WHITE; w * h];
        Canvas::new(pixels, w, h)
    }

    #[test]
    fn fill_rect_paints_only_the_requested_area() {
        let mut buf = Vec::new();
        let mut c = canvas_of(&mut buf, 10, 10);
        c.fill_rect(Rect::new(2.0, 3.0, 4.0, 2.0), RED);
        assert_eq!(c.pixel(2, 3), RED);
        assert_eq!(c.pixel(5, 4), RED);
        assert_eq!(c.pixel(6, 4), WHITE);
        assert_eq!(c.pixel(2, 5), WHITE);
        assert_eq!(c.pixel(1, 3), WHITE);
    }

    #[test]
    fn drawing_outside_the_canvas_is_clipped_not_a_crash() {
        let mut buf = Vec::new();
        let mut c = canvas_of(&mut buf, 6, 6);
        c.fill_rect(Rect::new(-50.0, -50.0, 200.0, 200.0), RED);
        assert_eq!(c.pixel(0, 0), RED);
        assert_eq!(c.pixel(5, 5), RED);
        c.fill_rect(Rect::new(100.0, 100.0, 5.0, 5.0), WHITE);
        c.fill_rounded_rect(Rect::new(-10.0, -10.0, 4.0, 4.0), 2.0, WHITE);
        c.blend_pixel(-1, 3, WHITE, 255);
        c.blend_pixel(3, 99, WHITE, 255);
    }

    #[test]
    fn rounded_rect_cuts_the_corners_but_fills_the_middle() {
        let mut buf = Vec::new();
        let mut c = canvas_of(&mut buf, 40, 40);
        c.fill_rounded_rect(Rect::new(4.0, 4.0, 32.0, 32.0), 10.0, RED);
        assert_eq!(c.pixel(20, 20), RED);
        assert_eq!(c.pixel(20, 4), RED); // middle of the top edge
        assert_eq!(c.pixel(4, 4), WHITE); // the corner itself is cut away
    }

    #[test]
    fn blit_skips_transparent_pixels_and_covers_with_opaque_ones() {
        let mut buf = Vec::new();
        let mut c = canvas_of(&mut buf, 4, 4);
        let sprite = [0x0000_0000, 0xFF00_00FF, 0xFF00_00FF, 0x0000_0000]; // 2x2
        c.blit_over(1, 1, &sprite, 2, 1);
        assert_eq!(c.pixel(1, 1), WHITE); // transparent, background stays
        assert_eq!(c.pixel(2, 1), 0x0000_00FF);
        assert_eq!(c.pixel(1, 2), 0x0000_00FF);
    }

    #[test]
    fn blit_scales_by_whole_numbers() {
        let mut buf = Vec::new();
        let mut c = canvas_of(&mut buf, 6, 6);
        c.blit_over(0, 0, &[0xFFFF_0000], 1, 3);
        for y in 0..3 {
            for x in 0..3 {
                assert_eq!(c.pixel(x, y), RED);
            }
        }
        assert_eq!(c.pixel(3, 0), WHITE);
    }

    #[test]
    fn half_transparent_sprite_pixels_blend_with_the_background() {
        // Premultiplied 50% black over white gives mid grey.
        let blended = over(WHITE, 0x8000_0000);
        let grey = (blended >> 8) & 0xFF;
        assert!((126..=129).contains(&grey), "got {grey}");
    }

    #[test]
    #[should_panic(expected = "does not match")]
    fn rejects_a_wrong_sized_buffer() {
        let mut buf = vec![0u32; 5];
        let _ = Canvas::new(&mut buf, 2, 2);
    }

    proptest! {
        #[test]
        fn any_rectangle_can_be_drawn_without_panicking(
            x in -1.0e6f32..1.0e6, y in -1.0e6f32..1.0e6,
            w in -1.0e3f32..1.0e6, h in -1.0e3f32..1.0e6,
            radius in -10.0f32..1.0e3,
        ) {
            let mut buf = vec![WHITE; 16 * 16];
            let mut c = Canvas::new(&mut buf, 16, 16);
            c.fill_rect(Rect::new(x, y, w, h), RED);
            c.fill_rounded_rect(Rect::new(x, y, w, h), radius, RED);
        }

        #[test]
        fn blend_stays_between_the_two_colors(dst in 0u32..=0xFF_FFFF, src in 0u32..=0xFF_FFFF, cov in any::<u8>()) {
            let out = blend(dst, src, cov);
            for shift in [0, 8, 16] {
                let (d, s, o) = ((dst >> shift) & 0xFF, (src >> shift) & 0xFF, (out >> shift) & 0xFF);
                prop_assert!(o >= d.min(s) && o <= d.max(s));
            }
            prop_assert_eq!(blend(dst, src, 0), dst);
            prop_assert_eq!(blend(dst, src, 255), src);
        }
    }
}
