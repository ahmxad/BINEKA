//! Integration tests: embedded assets flowing through the renderer.

use desktop_cat::assets;
use desktop_cat::config::SPRITE_SIZE;
use desktop_cat::render::draw_frame;

const SIDE: usize = SPRITE_SIZE as usize;

#[test]
fn every_frame_has_opaque_pixels_and_a_transparent_background() {
    for (index, frame) in assets::walk_frames().iter().enumerate() {
        assert!(
            frame.iter().any(|pixel| pixel >> 24 == 0xFF),
            "frame {index} has no opaque pixel"
        );
        assert!(frame.contains(&0), "frame {index} has no transparent pixel");
    }
}

#[test]
fn sprite_sheet_is_premultiplied() {
    for frame in assets::walk_frames() {
        for pixel in frame {
            let alpha = pixel >> 24;
            let (r, g, b) = ((pixel >> 16) & 0xFF, (pixel >> 8) & 0xFF, pixel & 0xFF);
            assert!(r <= alpha && g <= alpha && b <= alpha);
        }
    }
}

#[test]
fn rendering_without_flip_reproduces_the_frame() {
    for frame in assets::walk_frames() {
        let mut buffer = vec![0u32; SIDE * SIDE];
        draw_frame(&mut buffer, SIDE, &frame, false);
        assert_eq!(buffer, frame);
    }
}

#[test]
fn rendering_with_flip_mirrors_every_row() {
    for frame in assets::walk_frames() {
        let mut buffer = vec![0u32; SIDE * SIDE];
        draw_frame(&mut buffer, SIDE, &frame, true);

        for y in 0..SIDE {
            for x in 0..SIDE {
                assert_eq!(buffer[y * SIDE + x], frame[y * SIDE + (SIDE - 1 - x)]);
            }
        }
    }
}
