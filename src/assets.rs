//! Sprite assets.
//!
//! The PNG files are embedded into the executable with `include_bytes!`,
//! so the program needs no external files at run time.

use crate::config::SPRITE_SIZE;
use crate::sim::Activity;

/// The sprite sheets of one cat, as embedded PNG files.
struct Sheets {
    walk: &'static [u8],
    idle: &'static [u8],
    sit: &'static [u8],
    sleep: &'static [u8],
    react: &'static [u8],
}

macro_rules! sheets {
    ($id:literal) => {
        Sheets {
            walk: include_bytes!(concat!("../assets/cats/", $id, "_walk.png")),
            idle: include_bytes!(concat!("../assets/cats/", $id, "_idle.png")),
            sit: include_bytes!(concat!("../assets/cats/", $id, "_sit.png")),
            sleep: include_bytes!(concat!("../assets/cats/", $id, "_sleep.png")),
            react: include_bytes!(concat!("../assets/cats/", $id, "_react.png")),
        }
    };
}

static MANGO: Sheets = sheets!("mango");
static SHADOW: Sheets = sheets!("shadow");
static SNOW: Sheets = sheets!("snow");

/// One sprite frame: `SPRITE_SIZE * SPRITE_SIZE` pixels in premultiplied
/// `0xAARRGGBB` format, stored row by row.
pub type Frame = Vec<u32>;

/// The decoded animations of one cat.
#[derive(Debug, Clone)]
pub struct CatSprites {
    /// Frames of the walk cycle.
    pub walk: Vec<Frame>,
    /// Frames of standing still.
    pub idle: Vec<Frame>,
    /// Frames of sitting.
    pub sit: Vec<Frame>,
    /// Frames of sleeping.
    pub sleep: Vec<Frame>,
    /// Frames of the reaction played when the cat is clicked.
    pub react: Vec<Frame>,
}

impl CatSprites {
    /// The frames that show the given activity.
    ///
    /// ```
    /// use bineka::assets::load_sprites;
    /// use bineka::sim::Activity;
    ///
    /// let sprites = load_sprites("snow").unwrap();
    /// assert_eq!(sprites.frames(Activity::Sleep).len(), sprites.sleep.len());
    /// ```
    pub fn frames(&self, activity: Activity) -> &[Frame] {
        match activity {
            Activity::Walk => &self.walk,
            Activity::Idle => &self.idle,
            Activity::Sit => &self.sit,
            Activity::Sleep => &self.sleep,
        }
    }
}

/// Decodes the sprite sheets of the cat with the given identifier.
///
/// Returns `None` for an unknown identifier. Each sheet is a horizontal strip
/// of square frames.
///
/// # Panics
///
/// Panics if an embedded PNG is malformed. That is a build-time mistake, not
/// a run-time condition, so it is not reported as an error.
///
/// # Examples
///
/// ```
/// use bineka::{assets, config::SPRITE_SIZE};
///
/// let sprites = assets::load_sprites("mango").expect("mango is built in");
/// let side = SPRITE_SIZE as usize;
///
/// assert!(!sprites.walk.is_empty() && !sprites.react.is_empty());
/// assert!(sprites.walk.iter().all(|frame| frame.len() == side * side));
/// assert!(assets::load_sprites("no-such-cat").is_none());
/// ```
pub fn load_sprites(cat_id: &str) -> Option<CatSprites> {
    let sheets = match cat_id {
        "mango" => &MANGO,
        "shadow" => &SHADOW,
        "snow" => &SNOW,
        _ => return None,
    };
    let size = SPRITE_SIZE as usize;
    Some(CatSprites {
        walk: decode_strip(sheets.walk, size),
        idle: decode_strip(sheets.idle, size),
        sit: decode_strip(sheets.sit, size),
        sleep: decode_strip(sheets.sleep, size),
        react: decode_strip(sheets.react, size),
    })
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
    use crate::cats::catalog;
    use proptest::prelude::*;

    #[test]
    fn every_cat_has_four_full_frames_per_animation() {
        for cat in catalog() {
            let sprites = load_sprites(cat.id).expect("catalog cat has sprites");
            for animation in [
                &sprites.walk,
                &sprites.idle,
                &sprites.sit,
                &sprites.sleep,
                &sprites.react,
            ] {
                assert_eq!(animation.len(), 4, "{}", cat.id);
                for frame in animation {
                    assert_eq!(frame.len(), (SPRITE_SIZE * SPRITE_SIZE) as usize);
                }
            }
        }
    }

    #[test]
    fn frames_returns_the_animation_of_the_activity() {
        let sprites = load_sprites("shadow").unwrap();
        assert_eq!(sprites.frames(Activity::Walk), &sprites.walk[..]);
        assert_eq!(sprites.frames(Activity::Idle), &sprites.idle[..]);
        assert_eq!(sprites.frames(Activity::Sit), &sprites.sit[..]);
        assert_eq!(sprites.frames(Activity::Sleep), &sprites.sleep[..]);
    }

    #[test]
    fn unknown_cats_have_no_sprites() {
        assert!(load_sprites("").is_none());
        assert!(load_sprites("no-such-cat").is_none());
    }

    #[test]
    fn frames_have_both_transparent_and_solid_pixels() {
        let frame = &load_sprites("mango").unwrap().walk[0];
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
        let _ = decode_strip(MANGO.walk, 32);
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
