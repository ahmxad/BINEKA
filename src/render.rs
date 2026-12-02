//! Pixel drawing. Knows nothing about windows or cat behaviour.
//!
//! Pixel format: premultiplied `0xAARRGGBB`.

/// Copies a `size` x `size` sprite `frame` into `pixels`, optionally mirrored
/// left to right.
///
/// # Panics
///
/// Panics if `pixels` or `frame` does not hold exactly `size * size` pixels.
///
/// # Examples
///
/// ```
/// use desktop_cat::render::draw_frame;
///
/// let frame = [1u32, 2, 3, 4]; // a 2x2 sprite, row by row
/// let mut out = [0u32; 4];
///
/// draw_frame(&mut out, 2, &frame, true);
/// assert_eq!(out, [2, 1, 4, 3]);
/// ```
pub fn draw_frame(pixels: &mut [u32], size: usize, frame: &[u32], flip: bool) {
    assert_eq!(
        pixels.len(),
        size * size,
        "target buffer has the wrong size"
    );
    assert_eq!(frame.len(), size * size, "frame has the wrong size");

    for y in 0..size {
        let row = y * size;
        for x in 0..size {
            let source_x = if flip { size - 1 - x } else { x };
            pixels[row + x] = frame[row + source_x];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn flip_mirrors_each_row() {
        let frame = [1, 2, 3, 4];
        let mut out = [0u32; 4];
        draw_frame(&mut out, 2, &frame, true);
        assert_eq!(out, [2, 1, 4, 3]);
    }

    #[test]
    fn no_flip_copies_as_is() {
        let frame = [1, 2, 3, 4];
        let mut out = [0u32; 4];
        draw_frame(&mut out, 2, &frame, false);
        assert_eq!(out, frame);
    }

    #[test]
    #[should_panic(expected = "wrong size")]
    fn rejects_a_mismatched_buffer() {
        let frame = [1, 2, 3, 4];
        let mut out = [0u32; 3];
        draw_frame(&mut out, 2, &frame, false);
    }

    proptest! {
        #[test]
        fn flipping_twice_restores_the_original(
            size in 1usize..24,
            data in prop::collection::vec(any::<u32>(), 24 * 24),
        ) {
            let original = &data[..size * size];
            let mut once = vec![0u32; size * size];
            let mut twice = vec![0u32; size * size];

            draw_frame(&mut once, size, original, true);
            draw_frame(&mut twice, size, &once, true);

            prop_assert_eq!(&twice[..], original);
        }
    }
}
