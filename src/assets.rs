//! Sprite assets.
//!
//! The PNG files are embedded into the executable with `include_bytes!`,
//! so the program needs no external files at run time.

use crate::config::SPRITE_SIZE;

static WALK_PNG: &[u8] = include_bytes!("../assets/cat_walk.png");

/// One sprite frame: `SPRITE_SIZE * SPRITE_SIZE` pixels in premultiplied
/// `0xAARRGGBB` format, stored row by row.
pub type Frame = Vec<u32>;

/// Decodes the frames of the walk animation.
///
/// The embedded sheet is a horizontal strip of square frames.
///
/// # Panics
///
/// Panics if the embedded PNG is malformed. That is a build-time mistake,
/// not a run-time condition, so it is not reported as an error.
///
/// # Examples
///
/// ```
/// use desktop_cat::{assets, config::SPRITE_SIZE};
///
/// let frames = assets::walk_frames();
/// let side = SPRITE_SIZE as usize;
///
/// assert!(!frames.is_empty());
/// assert!(frames.iter().all(|frame| frame.len() == side * side));
/// ```
pub fn walk_frames() -> Vec<Frame> {
    decode_strip(WALK_PNG, SPRITE_SIZE as usize)
}

fn decode_strip(bytes: &[u8], frame_size: usize) -> Vec<Frame> {
    let mut decoder = png::Decoder::new(bytes);
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().expect("invalid PNG header");
    let mut raw = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut raw).expect("PNG decoding failed");

    assert_eq!(info.color_type, png::ColorType::Rgba, "PNG must be RGBA");
    assert_eq!(info.bit_depth, png::BitDepth::Eight, "PNG must be 8-bit");

    let (width, height) = (info.width as usize, info.height as usize);
    assert_eq!(height, frame_size, "sheet height must equal the frame size");
    assert_eq!(
        width % frame_size,
        0,
        "sheet width must be a multiple of the frame size"
    );

    (0..width / frame_size)
        .map(|index| {
            let mut frame = Vec::with_capacity(frame_size * frame_size);
            for y in 0..frame_size {
                for x in 0..frame_size {
                    let at = (y * width + index * frame_size + x) * 4;
                    frame.push(premultiply(raw[at], raw[at + 1], raw[at + 2], raw[at + 3]));
                }
            }
            frame
        })
        .collect()
}

/// Converts straight-alpha PNG colors to the premultiplied alpha format that
/// softbuffer and desktop compositors expect.
fn premultiply(r: u8, g: u8, b: u8, a: u8) -> u32 {
    let scale = |channel: u8| (channel as u32 * a as u32 + 127) / 255;
    (a as u32) << 24 | scale(r) << 16 | scale(g) << 8 | scale(b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn walk_sheet_has_four_full_frames() {
        let frames = walk_frames();
        assert_eq!(frames.len(), 4);
        for frame in &frames {
            assert_eq!(frame.len(), (SPRITE_SIZE * SPRITE_SIZE) as usize);
        }
    }

    #[test]
    fn frames_have_both_transparent_and_solid_pixels() {
        let frame = &walk_frames()[0];
        assert!(frame.iter().any(|p| p >> 24 == 0));
        assert!(frame.iter().any(|p| p >> 24 == 0xFF));
    }

    #[test]
    fn premultiply_scales_colors_by_alpha() {
        assert_eq!(premultiply(255, 255, 255, 0), 0x0000_0000);
        assert_eq!(premultiply(200, 100, 50, 255), 0xFFC8_6432);
        assert_eq!(premultiply(255, 0, 0, 128), 0x8080_0000);
    }

    #[test]
    #[should_panic(expected = "sheet height")]
    fn rejects_a_sheet_with_the_wrong_height() {
        let _ = decode_strip(WALK_PNG, 32);
    }

    proptest! {
        #[test]
        fn premultiplied_channels_never_exceed_alpha(
            r in any::<u8>(), g in any::<u8>(), b in any::<u8>(), a in any::<u8>(),
        ) {
            let p = premultiply(r, g, b, a);
            let (pa, pr, pg, pb) = (p >> 24, (p >> 16) & 0xFF, (p >> 8) & 0xFF, p & 0xFF);

            prop_assert_eq!(pa, a as u32);
            prop_assert!(pr <= pa && pg <= pa && pb <= pa);
            if a == 255 {
                prop_assert_eq!((pr, pg, pb), (r as u32, g as u32, b as u32));
            }
        }
    }
}
