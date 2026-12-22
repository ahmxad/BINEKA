//! Sprite assets.
//!
//! The PNG files are embedded into the executable with `include_bytes!`,
//! so the program needs no external files at run time.

use crate::config::SPRITE_SIZE;
use crate::sim::Activity;

/// The sprite sheets of one cat, as embedded PNG files.
struct Sheets {
    /// `None` for a cat that never walks.
    walk: Option<&'static [u8]>,
    idle: &'static [u8],
    sit: &'static [u8],
    sleep: &'static [u8],
    react: &'static [u8],
    /// `None` for a cat that never plays.
    play: Option<&'static [u8]>,
    /// `None` for a cat that never stretches.
    stretch: Option<&'static [u8]>,
}

macro_rules! sheets {
    ($id:literal, $walk:expr, $play:expr, $stretch:expr) => {
        Sheets {
            walk: $walk,
            idle: include_bytes!(concat!("../assets/cats/", $id, "_idle.png")),
            sit: include_bytes!(concat!("../assets/cats/", $id, "_sit.png")),
            sleep: include_bytes!(concat!("../assets/cats/", $id, "_sleep.png")),
            react: include_bytes!(concat!("../assets/cats/", $id, "_react.png")),
            play: $play,
            stretch: $stretch,
        }
    };
}

static MANGO: Sheets = sheets!("mango", None, None, None);
static SHADOW: Sheets = sheets!(
    "shadow",
    None,
    Some(include_bytes!("../assets/cats/shadow_play.png")),
    Some(include_bytes!("../assets/cats/shadow_stretch.png"))
);
static SNOW: Sheets = sheets!(
    "snow",
    None,
    Some(include_bytes!("../assets/cats/snow_play.png")),
    Some(include_bytes!("../assets/cats/snow_stretch.png"))
);

/// One sprite frame: `SPRITE_SIZE * SPRITE_SIZE` pixels in premultiplied
/// `0xAARRGGBB` format, stored row by row.
pub type Frame = Vec<u32>;

/// The decoded animations of one cat.
#[derive(Debug, Clone)]
pub struct CatSprites {
    /// Frames of the walk cycle. Empty for a cat that never walks.
    pub walk: Vec<Frame>,
    /// Frames of standing still.
    pub idle: Vec<Frame>,
    /// Frames of sitting.
    pub sit: Vec<Frame>,
    /// Frames of sleeping.
    pub sleep: Vec<Frame>,
    /// Frames of the reaction played when the cat is clicked. For a cat that
    /// can be picked up these are the frames of a [`Carry`](crate::sim::Carry).
    pub react: Vec<Frame>,
    /// Frames of batting with a paw. Empty for a cat that never plays.
    pub play: Vec<Frame>,
    /// Frames of one stretch. Empty for a cat that never stretches.
    pub stretch: Vec<Frame>,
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
            Activity::Play => &self.play,
            Activity::Stretch => &self.stretch,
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
/// assert!(!sprites.idle.is_empty() && !sprites.react.is_empty());
/// assert!(sprites.idle.iter().all(|frame| frame.len() == side * side));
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
    let optional = |sheet: Option<&[u8]>| sheet.map_or_else(Vec::new, |s| decode_strip(s, size));
    Some(CatSprites {
        walk: optional(sheets.walk),
        idle: decode_strip(sheets.idle, size),
        sit: decode_strip(sheets.sit, size),
        sleep: decode_strip(sheets.sleep, size),
        react: decode_strip(sheets.react, size),
        play: optional(sheets.play),
        stretch: optional(sheets.stretch),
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
    use crate::cats::{catalog, Reaction};
    use crate::config::STRETCH_FRAMES;
    use crate::sim::Carry;
    use proptest::prelude::*;

    #[test]
    fn every_cat_has_full_frames_for_every_animation() {
        for cat in catalog() {
            let sprites = load_sprites(cat.id).expect("catalog cat has sprites");
            for activity in Activity::ALL {
                let frames = sprites.frames(activity).len();
                if cat.personality.weight(activity) > 0 {
                    assert!(frames >= 4, "{} {activity:?}", cat.id);
                } else {
                    assert_eq!(frames, 0, "{} {activity:?}", cat.id);
                }
            }
            assert!(sprites.react.len() >= 4, "{}", cat.id);
            for animation in Activity::ALL.map(|a| sprites.frames(a)) {
                for frame in animation {
                    assert_eq!(frame.len(), (SPRITE_SIZE * SPRITE_SIZE) as usize);
                }
            }
        }
    }

    #[test]
    fn cats_that_can_be_picked_up_have_a_full_carry_strip() {
        for cat in catalog() {
            if cat.reaction == Reaction::PickUp {
                let sprites = load_sprites(cat.id).unwrap();
                assert_eq!(sprites.react.len(), Carry::FRAMES, "{}", cat.id);
            }
        }
    }

    #[test]
    fn a_stretch_plays_exactly_once() {
        for cat in catalog() {
            if cat.personality.weight(Activity::Stretch) > 0 {
                let sprites = load_sprites(cat.id).unwrap();
                assert_eq!(sprites.stretch.len(), STRETCH_FRAMES, "{}", cat.id);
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
        let frame = &load_sprites("mango").unwrap().idle[0];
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
        let _ = decode_strip(MANGO.idle, 32);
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
